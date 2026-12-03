use serde_json::Value;
use std::collections::HashSet;
use std::io::Read;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const API: &str = "https://whatbrowser.app/api/mail";
pub const POLL: Duration = Duration::from_secs(4);

const WORDS: [&str; 18] = [
    "code",
    "otp",
    "pin",
    "vérif",
    "verif",
    "confirm",
    "sécurit",
    "securit",
    "security",
    "2fa",
    "login",
    "connexion",
    "signin",
    "sign in",
    "sign-in",
    "sign_in",
    "password",
    "mot de passe",
];

#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    Wait(u64),
    Full,
    Expired,
    Missing,
    Net(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: String,
    pub from: String,
    pub name: String,
    pub subject: String,
    pub at: u64,
    pub preview: String,
    pub size: u64,
    pub parts: u64,
    pub code: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub kind: String,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: String,
    pub from: String,
    pub name: String,
    pub subject: String,
    pub at: u64,
    pub parts: Vec<Part>,
    pub code: Option<String>,
}

pub struct Created {
    pub address: String,
    pub left: u64,
    pub token: String,
}

pub struct Inbox {
    pub left: u64,
    pub items: Vec<Item>,
}

#[derive(Default)]
pub struct State {
    pub token: Option<String>,
    pub address: String,
    pub until: Option<Instant>,
    pub items: Vec<Item>,
    pub read: HashSet<String>,
    pub known: HashSet<String>,
    pub open: Option<String>,
    pub msg: Option<Message>,
    pub msg_err: bool,
    pub images: bool,
    pub busy: bool,
    pub polling: bool,
    pub next: Option<Instant>,
    pub err: Option<Fail>,
    pub wait_until: Option<Instant>,
    pub view: u32,
    pub note: Option<(Item, Instant)>,
}

impl State {
    pub fn clear(&mut self) {
        let view = self.view;
        let wait_until = self.wait_until;
        *self = State::default();
        self.view = view + 1;
        self.wait_until = wait_until;
    }

    pub fn unread(&self) -> usize {
        self.items.iter().filter(|i| !self.read.contains(&i.id)).count()
    }

    pub fn left_ms(&self) -> u64 {
        self.until
            .map(|u| u.saturating_duration_since(Instant::now()).as_millis() as u64)
            .unwrap_or(0)
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(15))
        .user_agent(&format!("what/{}", env!("CARGO_PKG_VERSION")))
        .build()
}

fn text_of(r: ureq::Response, limit: u64) -> String {
    let mut s = String::new();
    let _ = r.into_reader().take(limit).read_to_string(&mut s);
    s
}

fn json_of(r: ureq::Response) -> Value {
    serde_json::from_str(&text_of(r, 2_000_000)).unwrap_or(Value::Null)
}

fn fail(e: ureq::Error) -> Fail {
    match e {
        ureq::Error::Status(429, r) => Fail::Wait(json_of(r)["attente"].as_u64().unwrap_or(60).max(1)),
        ureq::Error::Status(503, _) => Fail::Full,
        ureq::Error::Status(404, r) => {
            if json_of(r)["erreur"].as_str() == Some("introuvable") {
                Fail::Missing
            } else {
                Fail::Expired
            }
        }
        ureq::Error::Status(code, _) => Fail::Net(format!("HTTP {code}")),
        ureq::Error::Transport(t) => Fail::Net(t.to_string()),
    }
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

fn safe_id(id: &str) -> Option<&str> {
    (!id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .then_some(id)
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

fn server_now(v: &Value) -> Option<u64> {
    let expire = v["expire"].as_u64()?;
    let left = v["restant"].as_u64()?;
    expire.checked_sub(left * 1000)
}

fn local_time(recu: u64, server: Option<u64>) -> u64 {
    match server {
        Some(now) => now_ms().saturating_sub(now.saturating_sub(recu)),
        None => recu,
    }
}

fn item(m: &Value, server: Option<u64>) -> Item {
    let subject = s(m, "sujet");
    let preview = s(m, "apercu");
    Item {
        id: s(m, "id"),
        from: s(m, "de"),
        name: s(m, "de_nom"),
        code: find_code(&subject, &preview),
        subject,
        at: local_time(m["recu"].as_u64().unwrap_or(0), server),
        preview,
        size: m["taille"].as_u64().unwrap_or(0),
        parts: m["pieces"].as_u64().unwrap_or(0),
    }
}

pub fn create() -> Result<Created, Fail> {
    let r = agent().post(&format!("{API}/adresse")).send_bytes(&[]).map_err(fail)?;
    let v = json_of(r);
    let address = s(&v, "adresse");
    let token = s(&v, "jeton");
    if address.is_empty() || token.is_empty() {
        return Err(Fail::Net("Réponse inattendue du serveur".into()));
    }
    Ok(Created {
        address,
        left: v["restant"].as_u64().unwrap_or(300),
        token,
    })
}

pub fn inbox(token: &str) -> Result<Inbox, Fail> {
    let r = agent()
        .get(&format!("{API}/boite"))
        .set("Authorization", &bearer(token))
        .call()
        .map_err(fail)?;
    let v = json_of(r);
    let server = server_now(&v);
    let items = v["mails"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|m| item(m, server))
                .filter(|i| safe_id(&i.id).is_some())
                .collect()
        })
        .unwrap_or_default();
    Ok(Inbox {
        left: v["restant"].as_u64().unwrap_or(0),
        items,
    })
}

pub fn message(token: &str, id: &str) -> Result<Message, Fail> {
    let id = safe_id(id).ok_or(Fail::Missing)?;
    let r = agent()
        .get(&format!("{API}/message/{id}"))
        .set("Authorization", &bearer(token))
        .call()
        .map_err(fail)?;
    let v = json_of(r);
    let subject = s(&v, "sujet");
    let text: String = v["texte"].as_str().unwrap_or("").chars().take(5000).collect();
    let parts = v["pieces"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|p| Part {
                    name: s(p, "nom"),
                    kind: s(p, "type"),
                    size: p["taille"].as_u64().unwrap_or(0),
                })
                .collect()
        })
        .unwrap_or_default();
    let at = v["date"].as_u64().or(v["recu"].as_u64()).unwrap_or(0);
    Ok(Message {
        id: id.to_string(),
        from: s(&v, "de"),
        name: s(&v, "de_nom"),
        code: find_code(&subject, &text),
        subject,
        at,
        parts,
    })
}

pub fn render(token: &str, id: &str, images: bool) -> Result<String, Fail> {
    let id = safe_id(id).ok_or(Fail::Missing)?;
    let tok: String = url::form_urlencoded::byte_serialize(token.as_bytes()).collect();
    let r = agent()
        .get(&format!(
            "{API}/rendu/{id}?jeton={tok}&images={}",
            if images { 1 } else { 0 }
        ))
        .call()
        .map_err(fail)?;
    Ok(text_of(r, 3_000_000))
}

pub fn delete(token: &str) {
    let _ = agent()
        .delete(&format!("{API}/adresse"))
        .set("Authorization", &bearer(token))
        .call();
}

pub fn csp(images: bool) -> String {
    format!(
        "default-src 'none'; img-src data:{}; style-src 'unsafe-inline'; font-src data:; base-uri 'none'; form-action 'none'; frame-ancestors 'self'; sandbox allow-popups allow-popups-to-escape-sandbox",
        if images { " https:" } else { "" }
    )
}

pub fn find_code(subject: &str, text: &str) -> Option<String> {
    scan_code(subject).or_else(|| {
        let t: String = text.chars().take(5000).collect();
        scan_code(&t)
    })
}

fn scan_code(s: &str) -> Option<String> {
    let c: Vec<char> = s.chars().collect();
    let low: Vec<char> = c.iter().map(|ch| ch.to_lowercase().next().unwrap_or(*ch)).collect();
    let n = c.len();
    let word = |i: usize| c[i].is_ascii_alphanumeric();
    let mut i = 0;
    while i < n {
        if !c[i].is_ascii_digit() || (i > 0 && word(i - 1)) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && c[j].is_ascii_digit() {
            j += 1;
        }
        let len = j - i;
        let mut found: Option<(usize, String)> = None;
        if (4..=8).contains(&len) && (j == n || !word(j)) {
            found = Some((j, c[i..j].iter().collect()));
        } else if len == 3
            && j + 4 <= n
            && (c[j] == ' ' || c[j] == '-')
            && c[j + 1..j + 4].iter().all(|x| x.is_ascii_digit())
            && (j + 4 == n || !word(j + 4))
        {
            let mut d: String = c[i..j].iter().collect();
            d.extend(c[j + 1..j + 4].iter());
            found = Some((j + 4, d));
        }
        if let Some((end, digits)) = found {
            let year = end - i == 4
                && digits
                    .parse::<u32>()
                    .map(|y| (1900..=2099).contains(&y))
                    .unwrap_or(false);
            if !year {
                let win: String = low[i.saturating_sub(80)..(end + 80).min(n)].iter().collect();
                if WORDS.iter().any(|w| win.contains(w)) {
                    return Some(digits);
                }
            }
        }
        i = j.max(i + 1);
    }
    None
}
