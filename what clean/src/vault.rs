use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    Key, XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    ffi::c_void,
    fs,
    path::PathBuf,
    sync::atomic::{compiler_fence, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const MAGIC1: &[u8; 8] = b"WHATVLT1";
const MAGIC2: &[u8; 8] = b"WHATVLT2";
const M_COST: u32 = 131_072;
const T_COST: u32 = 4;
const P_COST: u32 = 1;
const FLAG_PC: u8 = 1;

#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub id: u64,
    pub site: String,
    pub user: String,
    pub pass: String,
}

#[derive(Clone, Copy)]
struct Kdf {
    m: u32,
    t: u32,
    p: u32,
}

pub struct Vault {
    path: PathBuf,
    key: Option<[u8; 32]>,
    salt: [u8; 16],
    kdf: Kdf,
    bound: bool,
    pepper: Option<Vec<u8>>,
    pub entries: Vec<Entry>,
    pub last_use: Instant,
    index: HashSet<String>,
    fails: u32,
    wait_until: Option<Instant>,
}

struct Header {
    kdf: Kdf,
    flags: u8,
    salt: [u8; 16],
    nonce: [u8; 24],
    sealed: Vec<u8>,
    body: usize,
    v2: bool,
}

pub fn wipe_bytes(b: &mut [u8]) {
    for x in b.iter_mut() {
        unsafe { std::ptr::write_volatile(x, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn wipe(s: &mut String) {
    unsafe { wipe_bytes(s.as_bytes_mut()) };
    s.clear();
}

fn site_hash(salt: &[u8], site: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt);
    h.update(site.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn user_hash(salt: &[u8], site: &str, user: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt);
    h.update(b"u\0");
    h.update(site.as_bytes());
    h.update(b"\0");
    h.update(user.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(PartialEq, Clone, Copy)]
pub enum Login {
    New,
    Changed,
    Known,
}

fn derive(pass: &str, salt: &[u8], kdf: Kdf, pepper: Option<&[u8]>) -> Result<[u8; 32], String> {
    let params = Params::new(kdf.m, kdf.t, kdf.p, Some(32)).map_err(|e| e.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(pass.as_bytes(), salt, &mut key)
        .map_err(|e| e.to_string())?;
    if let Some(p) = pepper {
        let mut h = Sha256::new();
        h.update(b"what-coffre-pc\0");
        h.update(key);
        h.update(p);
        let out = h.finalize();
        wipe_bytes(&mut key);
        key.copy_from_slice(&out);
    }
    Ok(key)
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn parse(data: &[u8]) -> Option<Header> {
    if data.len() >= 48 + 16 && &data[..8] == MAGIC1 {
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&data[8..24]);
        let mut nonce = [0u8; 24];
        nonce.copy_from_slice(&data[24..48]);
        return Some(Header {
            kdf: Kdf { m: 65536, t: 3, p: 1 },
            flags: 0,
            salt,
            nonce,
            sealed: Vec::new(),
            body: 48,
            v2: false,
        });
    }
    if data.len() < 8 + 1 + 12 + 16 + 24 + 4 + 16 || &data[..8] != MAGIC2 {
        return None;
    }
    let flags = data[8];
    let kdf = Kdf {
        m: le32(&data[9..13]),
        t: le32(&data[13..17]),
        p: le32(&data[17..21]),
    };
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&data[21..37]);
    let mut nonce = [0u8; 24];
    nonce.copy_from_slice(&data[37..61]);
    let n = le32(&data[61..65]) as usize;
    let end = 65usize.checked_add(n)?;
    if end > data.len() || n > 4096 {
        return None;
    }
    Some(Header {
        kdf,
        flags,
        salt,
        nonce,
        sealed: data[65..end].to_vec(),
        body: end,
        v2: true,
    })
}

impl Vault {
    pub fn new(path: PathBuf) -> Vault {
        let mut salt = [0u8; 16];
        let mut bound = false;
        if let Some(h) = fs::read(&path).ok().as_deref().and_then(parse) {
            salt = h.salt;
            bound = h.flags & FLAG_PC != 0;
        }
        let index = fs::read_to_string(path.with_extension("idx"))
            .ok()
            .and_then(|s| serde_json::from_str::<HashSet<String>>(&s).ok())
            .unwrap_or_default();
        Vault {
            path,
            key: None,
            salt,
            kdf: Kdf {
                m: M_COST,
                t: T_COST,
                p: P_COST,
            },
            bound,
            pepper: None,
            entries: Vec::new(),
            last_use: Instant::now(),
            index,
            fails: 0,
            wait_until: None,
        }
    }

    pub fn knows_site(&self, site: &str) -> bool {
        if self.unlocked() {
            self.entries.iter().any(|e| e.site == site)
        } else {
            self.index.contains(&site_hash(&self.salt, site))
        }
    }

    pub fn login_status(&self, site: &str, user: &str, pass: &str) -> Login {
        if self.unlocked() {
            match self.entries.iter().find(|e| e.site == site && e.user == user) {
                Some(e) if e.pass == pass => Login::Known,
                Some(_) => Login::Changed,
                None => Login::New,
            }
        } else if self.index.contains(&user_hash(&self.salt, site, user)) {
            Login::Known
        } else {
            Login::New
        }
    }

    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    pub fn unlocked(&self) -> bool {
        self.key.is_some()
    }

    pub fn bound(&self) -> bool {
        self.bound
    }

    pub fn touch(&mut self) {
        self.last_use = Instant::now();
    }

    pub fn wait_secs(&self) -> u64 {
        self.wait_until
            .map(|t| t.saturating_duration_since(Instant::now()).as_secs())
            .filter(|s| *s > 0)
            .unwrap_or(0)
    }

    fn throttle(&self) -> Result<(), String> {
        match self.wait_secs() {
            0 => Ok(()),
            n => Err(format!("Trop d'essais. Réessaie dans {n} s.")),
        }
    }

    fn failed(&mut self) {
        self.fails += 1;
        if self.fails >= 3 {
            let secs = (5u64 << (self.fails - 3).min(6)).min(300);
            self.wait_until = Some(Instant::now() + Duration::from_secs(secs));
        }
    }

    fn check_new(pass: &str) -> Result<(), String> {
        if pass.chars().count() < 8 {
            return Err("Mot de passe maître trop court (8 caractères minimum).".into());
        }
        Ok(())
    }

    pub fn create(&mut self, pass: &str) -> Result<(), String> {
        if self.exists() {
            return Err("Un coffre existe déjà.".into());
        }
        Self::check_new(pass)?;
        OsRng.fill_bytes(&mut self.salt);
        self.kdf = Kdf {
            m: M_COST,
            t: T_COST,
            p: P_COST,
        };
        self.bound = false;
        self.pepper = None;
        self.key = Some(derive(pass, &self.salt, self.kdf, None)?);
        self.entries.clear();
        self.touch();
        self.save()
    }

    fn open(&self, pass: &str) -> Result<([u8; 32], Header, Option<Vec<u8>>, Vec<Entry>), String> {
        let data = fs::read(&self.path).map_err(|_| "Coffre introuvable.".to_string())?;
        let h = parse(&data).ok_or_else(|| "Fichier du coffre abîmé.".to_string())?;
        let pepper = if h.flags & FLAG_PC != 0 {
            Some(
                unprotect(&h.sealed)
                    .ok_or_else(|| "Ce coffre est lié à un autre PC ou un autre compte Windows.".to_string())?,
            )
        } else {
            None
        };
        let mut key = derive(pass, &h.salt, h.kdf, pepper.as_deref())?;
        let cipher = XChaCha20Poly1305::new(Key::from_slice(&key));
        let nonce = XNonce::from_slice(&h.nonce);
        let r = if h.v2 {
            cipher.decrypt(
                nonce,
                Payload {
                    msg: &data[h.body..],
                    aad: &data[..h.body],
                },
            )
        } else {
            cipher.decrypt(nonce, &data[h.body..])
        };
        let mut plain = match r {
            Ok(p) => p,
            Err(_) => {
                wipe_bytes(&mut key);
                return Err("Mauvais mot de passe.".into());
            }
        };
        let entries = serde_json::from_slice::<Vec<Entry>>(&plain);
        wipe_bytes(&mut plain);
        match entries {
            Ok(e) => Ok((key, h, pepper, e)),
            Err(_) => {
                wipe_bytes(&mut key);
                Err("Coffre illisible.".into())
            }
        }
    }

    pub fn unlock(&mut self, pass: &str) -> Result<(), String> {
        self.throttle()?;
        let (key, h, pepper, entries) = match self.open(pass) {
            Ok(x) => x,
            Err(e) => {
                if e == "Mauvais mot de passe." {
                    self.failed();
                }
                return Err(e);
            }
        };
        self.fails = 0;
        self.wait_until = None;
        self.salt = h.salt;
        self.bound = h.flags & FLAG_PC != 0;
        self.pepper = pepper;
        self.entries = entries;
        let strong = h.v2 && h.kdf.m >= M_COST && h.kdf.t >= T_COST;
        if strong {
            self.kdf = h.kdf;
            self.key = Some(key);
        } else {
            let mut old = key;
            wipe_bytes(&mut old);
            self.kdf = Kdf {
                m: M_COST,
                t: T_COST,
                p: P_COST,
            };
            OsRng.fill_bytes(&mut self.salt);
            self.key = Some(derive(pass, &self.salt, self.kdf, self.pepper.as_deref())?);
            let _ = self.save();
        }
        self.touch();
        self.write_index();
        Ok(())
    }

    pub fn change_pass(&mut self, old: &str, new: &str) -> Result<(), String> {
        if !self.unlocked() {
            return Err("Coffre verrouillé.".into());
        }
        self.throttle()?;
        Self::check_new(new)?;
        match self.open(old) {
            Ok((mut k, ..)) => wipe_bytes(&mut k),
            Err(e) if e == "Mauvais mot de passe." => {
                self.failed();
                return Err("Ancien mot de passe faux.".into());
            }
            Err(e) => return Err(e),
        }
        OsRng.fill_bytes(&mut self.salt);
        self.kdf = Kdf {
            m: M_COST,
            t: T_COST,
            p: P_COST,
        };
        let key = derive(new, &self.salt, self.kdf, self.pepper.as_deref())?;
        if let Some(k) = self.key.as_mut() {
            wipe_bytes(k);
        }
        self.key = Some(key);
        self.touch();
        self.save()
    }

    pub fn set_bound(&mut self, pass: &str, on: bool) -> Result<(), String> {
        if !self.unlocked() {
            return Err("Coffre verrouillé.".into());
        }
        self.throttle()?;
        match self.open(pass) {
            Ok((mut k, ..)) => wipe_bytes(&mut k),
            Err(e) => {
                if e == "Mauvais mot de passe." {
                    self.failed();
                }
                return Err(e);
            }
        }
        let pepper = if on {
            let mut p = vec![0u8; 32];
            OsRng.fill_bytes(&mut p);
            if protect(&p).is_none() {
                return Err("Windows refuse de protéger le coffre.".into());
            }
            Some(p)
        } else {
            None
        };
        OsRng.fill_bytes(&mut self.salt);
        self.kdf = Kdf {
            m: M_COST,
            t: T_COST,
            p: P_COST,
        };
        let key = derive(pass, &self.salt, self.kdf, pepper.as_deref())?;
        if let Some(k) = self.key.as_mut() {
            wipe_bytes(k);
        }
        if let Some(p) = self.pepper.as_mut() {
            wipe_bytes(p);
        }
        self.pepper = pepper;
        self.bound = on;
        self.key = Some(key);
        self.touch();
        self.save()
    }

    pub fn lock(&mut self) {
        if let Some(k) = self.key.as_mut() {
            wipe_bytes(k);
        }
        self.key = None;
        if let Some(p) = self.pepper.as_mut() {
            wipe_bytes(p);
        }
        self.pepper = None;
        for e in self.entries.iter_mut() {
            wipe(&mut e.pass);
            wipe(&mut e.user);
        }
        self.entries.clear();
    }

    fn save(&mut self) -> Result<(), String> {
        let key = self.key.ok_or("Coffre verrouillé.")?;
        let mut plain = serde_json::to_vec(&self.entries).map_err(|e| e.to_string())?;
        let mut nonce = [0u8; 24];
        OsRng.fill_bytes(&mut nonce);
        let sealed = match (&self.pepper, self.bound) {
            (Some(p), true) => protect(p).ok_or("Windows refuse de protéger le coffre.")?,
            _ => Vec::new(),
        };
        let mut out = Vec::with_capacity(96 + sealed.len() + plain.len());
        out.extend_from_slice(MAGIC2);
        out.push(if self.bound { FLAG_PC } else { 0 });
        out.extend_from_slice(&self.kdf.m.to_le_bytes());
        out.extend_from_slice(&self.kdf.t.to_le_bytes());
        out.extend_from_slice(&self.kdf.p.to_le_bytes());
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&(sealed.len() as u32).to_le_bytes());
        out.extend_from_slice(&sealed);
        let cipher = XChaCha20Poly1305::new(Key::from_slice(&key));
        let ct = cipher.encrypt(XNonce::from_slice(&nonce), Payload { msg: &plain, aad: &out });
        wipe_bytes(&mut plain);
        let ct = ct.map_err(|_| "Chiffrement impossible.".to_string())?;
        out.extend_from_slice(&ct);
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, &out).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        self.write_index();
        Ok(())
    }

    fn write_index(&mut self) {
        let index: HashSet<String> = self
            .entries
            .iter()
            .flat_map(|e| [site_hash(&self.salt, &e.site), user_hash(&self.salt, &e.site, &e.user)])
            .collect();
        if index != self.index {
            self.index = index;
            if let Ok(s) = serde_json::to_string(&self.index) {
                let _ = fs::write(self.path.with_extension("idx"), s);
            }
        }
    }

    fn upsert(&mut self, site: &str, user: &str, pass: &str) -> u8 {
        let site = site.trim().to_ascii_lowercase();
        let user = user.trim();
        if site.is_empty() || pass.is_empty() {
            return 0;
        }
        if let Some(e) = self.entries.iter_mut().find(|e| e.site == site && e.user == user) {
            if e.pass == pass {
                return 0;
            }
            wipe(&mut e.pass);
            e.pass = pass.to_string();
            return 2;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros() as u64)
            .unwrap_or(0);
        let id = now.max(self.entries.iter().map(|e| e.id).max().unwrap_or(0) + 1);
        self.entries.push(Entry {
            id,
            site,
            user: user.to_string(),
            pass: pass.to_string(),
        });
        1
    }

    pub fn add(&mut self, site: &str, user: &str, pass: &str) -> Result<(), String> {
        if !self.unlocked() {
            return Err("Coffre verrouillé.".into());
        }
        if site.trim().is_empty() || pass.is_empty() {
            return Err("Il faut au moins le site et le mot de passe.".into());
        }
        self.upsert(site, user, pass);
        self.touch();
        self.save()
    }

    pub fn add_many(&mut self, items: &[(String, String, String)]) -> Result<(usize, usize), String> {
        if !self.unlocked() {
            return Err("Coffre verrouillé.".into());
        }
        let (mut added, mut updated) = (0, 0);
        for (site, user, pass) in items {
            match self.upsert(site, user, pass) {
                1 => added += 1,
                2 => updated += 1,
                _ => {}
            }
        }
        self.touch();
        if added + updated > 0 {
            self.save()?;
        }
        Ok((added, updated))
    }

    pub fn remove(&mut self, id: u64) -> Result<(), String> {
        if !self.unlocked() {
            return Err("Coffre verrouillé.".into());
        }
        if let Some(e) = self.entries.iter_mut().find(|e| e.id == id) {
            wipe(&mut e.pass);
        }
        self.entries.retain(|e| e.id != id);
        self.touch();
        self.save()
    }

    pub fn get(&self, id: u64) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

impl Drop for Vault {
    fn drop(&mut self) {
        self.lock();
    }
}

#[repr(C)]
struct Blob {
    len: u32,
    data: *mut u8,
}

const CRYPTPROTECT_UI_FORBIDDEN: u32 = 1;

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        input: *const Blob,
        descr: *const u16,
        entropy: *const Blob,
        reserved: *mut c_void,
        prompt: *mut c_void,
        flags: u32,
        out: *mut Blob,
    ) -> i32;
    fn CryptUnprotectData(
        input: *const Blob,
        descr: *mut *mut u16,
        entropy: *const Blob,
        reserved: *mut c_void,
        prompt: *mut c_void,
        flags: u32,
        out: *mut Blob,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(mem: *mut c_void) -> *mut c_void;
}

const ENTROPY: &[u8] = b"what-coffre-dpapi";

fn dpapi(input: &[u8], seal: bool) -> Option<Vec<u8>> {
    let inb = Blob {
        len: input.len() as u32,
        data: input.as_ptr() as *mut u8,
    };
    let ent = Blob {
        len: ENTROPY.len() as u32,
        data: ENTROPY.as_ptr() as *mut u8,
    };
    let mut out = Blob {
        len: 0,
        data: std::ptr::null_mut(),
    };
    let ok = unsafe {
        if seal {
            CryptProtectData(
                &inb,
                std::ptr::null(),
                &ent,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &inb,
                std::ptr::null_mut(),
                &ent,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        }
    };
    if ok == 0 || out.data.is_null() {
        return None;
    }
    let v = unsafe { std::slice::from_raw_parts(out.data, out.len as usize) }.to_vec();
    unsafe {
        wipe_bytes(std::slice::from_raw_parts_mut(out.data, out.len as usize));
        LocalFree(out.data as *mut c_void);
    }
    Some(v)
}

fn protect(p: &[u8]) -> Option<Vec<u8>> {
    dpapi(p, true)
}

fn unprotect(p: &[u8]) -> Option<Vec<u8>> {
    dpapi(p, false)
}
