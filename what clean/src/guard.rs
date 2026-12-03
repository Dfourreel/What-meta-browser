use std::cell::RefCell;
use std::collections::HashSet;

pub struct Brand {
    pub label: &'static str,
    pub sites: &'static [&'static str],
    pub fuzzy: bool,
}

macro_rules! b {
    ($l:expr, $f:expr, [$($s:expr),*]) => {
        Brand { label: $l, sites: &[$($s),*], fuzzy: $f }
    };
}

pub const BRANDS: &[Brand] = &[
    b!(
        "paypal",
        true,
        [
            "paypal.com",
            "paypal.me",
            "paypalobjects.com",
            "paypal-community.com",
            "paypal.fr"
        ]
    ),
    b!(
        "google",
        true,
        [
            "google.com",
            "google.fr",
            "gmail.com",
            "googleapis.com",
            "gstatic.com",
            "youtube.com",
            "goo.gl",
            "googleusercontent.com",
            "withgoogle.com",
            "google.co.uk",
            "google.de",
            "google.es",
            "google.it",
            "google.be",
            "google.ca",
            "google.ch",
            "googleadservices.com",
            "googlesyndication.com",
            "googletagmanager.com",
            "google-analytics.com",
            "googlevideo.com",
            "googleblog.com",
            "doubleclick.net",
            "googlesource.com",
            "google.com.au",
            "google.co.jp",
            "google.com.br",
            "googledrive.com",
            "googlemail.com"
        ]
    ),
    b!("gmail", false, ["gmail.com", "google.com"]),
    b!("youtube", true, ["youtube.com", "youtu.be", "google.com", "ytimg.com"]),
    b!(
        "microsoft",
        true,
        [
            "microsoft.com",
            "microsoftonline.com",
            "live.com",
            "office.com",
            "outlook.com",
            "windows.com",
            "xbox.com",
            "azure.com",
            "bing.com",
            "msn.com",
            "skype.com",
            "sharepoint.com",
            "onedrive.com",
            "office365.com",
            "microsoft365.com",
            "msauth.net",
            "msftauth.net"
        ]
    ),
    b!("microsoftonline", true, ["microsoftonline.com", "microsoft.com"]),
    b!("office365", true, ["office365.com", "office.com", "microsoft.com"]),
    b!(
        "outlook",
        true,
        ["outlook.com", "live.com", "office.com", "microsoft.com"]
    ),
    b!("onedrive", true, ["onedrive.com", "live.com", "microsoft.com"]),
    b!("sharepoint", true, ["sharepoint.com", "microsoft.com"]),
    b!(
        "hotmail",
        true,
        ["hotmail.com", "hotmail.fr", "live.com", "outlook.com", "microsoft.com"]
    ),
    b!(
        "apple",
        false,
        ["apple.com", "icloud.com", "apple.news", "mzstatic.com"]
    ),
    b!("icloud", false, ["icloud.com", "apple.com"]),
    b!("appleid", true, ["apple.com", "icloud.com"]),
    b!(
        "amazon",
        true,
        [
            "amazon.com",
            "amazon.fr",
            "amazon.de",
            "amazon.co.uk",
            "amazon.es",
            "amazon.it",
            "amazon.ca",
            "amazon.be",
            "amazon.nl",
            "amazonaws.com",
            "media-amazon.com",
            "amazon.jobs",
            "primevideo.com",
            "aws.amazon.com",
            "amzn.to",
            "amazon.co.jp"
        ]
    ),
    b!(
        "discord",
        true,
        [
            "discord.com",
            "discord.gg",
            "discordapp.com",
            "discord.gift",
            "discord.new",
            "discordapp.net",
            "discord.media",
            "discordstatus.com",
            "discord.dev",
            "dis.gd"
        ]
    ),
    b!("discordapp", true, ["discordapp.com", "discord.com"]),
    b!(
        "steampowered",
        true,
        [
            "steampowered.com",
            "steamcommunity.com",
            "steamstatic.com",
            "valvesoftware.com"
        ]
    ),
    b!("steamcommunity", true, ["steamcommunity.com", "steampowered.com"]),
    b!(
        "steam",
        false,
        [
            "steampowered.com",
            "steamcommunity.com",
            "steamgames.com",
            "steamstatic.com",
            "steamdeck.com"
        ]
    ),
    b!("roblox", true, ["roblox.com", "rbxcdn.com", "roblox.qq.com"]),
    b!("epicgames", true, ["epicgames.com", "unrealengine.com", "fortnite.com"]),
    b!("fortnite", true, ["fortnite.com", "epicgames.com"]),
    b!("ea", false, ["ea.com", "origin.com", "easports.com"]),
    b!("rockstargames", true, ["rockstargames.com", "gta.com"]),
    b!(
        "minecraft",
        true,
        ["minecraft.net", "mojang.com", "xbox.com", "microsoft.com"]
    ),
    b!("mojang", true, ["mojang.com", "minecraft.net"]),
    b!(
        "riotgames",
        true,
        ["riotgames.com", "leagueoflegends.com", "playvalorant.com"]
    ),
    b!("valorant", true, ["playvalorant.com", "riotgames.com"]),
    b!("blizzard", true, ["blizzard.com", "battle.net"]),
    b!("battlenet", true, ["battle.net", "blizzard.com"]),
    b!("ubisoft", true, ["ubisoft.com", "ubi.com"]),
    b!(
        "playstation",
        true,
        ["playstation.com", "sony.com", "sonyentertainmentnetwork.com"]
    ),
    b!("xbox", false, ["xbox.com", "microsoft.com", "live.com"]),
    b!(
        "nintendo",
        true,
        ["nintendo.com", "nintendo.fr", "nintendo.co.jp", "nintendo.net"]
    ),
    b!("twitch", false, ["twitch.tv", "twitchcdn.net", "ttvnw.net"]),
    b!(
        "netflix",
        true,
        ["netflix.com", "nflxext.com", "nflximg.net", "netflix.net"]
    ),
    b!("disneyplus", true, ["disneyplus.com", "disney.com"]),
    b!("crunchyroll", true, ["crunchyroll.com"]),
    b!(
        "spotify",
        true,
        ["spotify.com", "spotifycdn.com", "scdn.co", "spotify.link"]
    ),
    b!("deezer", false, ["deezer.com"]),
    b!(
        "instagram",
        true,
        ["instagram.com", "cdninstagram.com", "facebook.com", "ig.me"]
    ),
    b!(
        "facebook",
        true,
        [
            "facebook.com",
            "fb.com",
            "fbcdn.net",
            "messenger.com",
            "fb.me",
            "meta.com"
        ]
    ),
    b!("messenger", false, ["messenger.com", "facebook.com"]),
    b!(
        "whatsapp",
        true,
        ["whatsapp.com", "whatsapp.net", "wa.me", "facebook.com"]
    ),
    b!("twitter", true, ["twitter.com", "x.com", "t.co", "twimg.com"]),
    b!("tiktok", true, ["tiktok.com", "tiktokcdn.com", "tiktokv.com"]),
    b!("snapchat", true, ["snapchat.com", "snap.com", "sc-cdn.net"]),
    b!(
        "telegram",
        true,
        ["telegram.org", "t.me", "telegram.me", "telegra.ph", "telesco.pe"]
    ),
    b!("linkedin", true, ["linkedin.com", "licdn.com", "lnkd.in"]),
    b!(
        "github",
        true,
        ["github.com", "githubusercontent.com", "github.io", "githubassets.com"]
    ),
    b!("dropbox", true, ["dropbox.com", "dropboxusercontent.com", "db.tt"]),
    b!("docusign", true, ["docusign.com", "docusign.net"]),
    b!("wetransfer", true, ["wetransfer.com", "we.tl"]),
    b!("yahoo", false, ["yahoo.com", "yahoo.fr", "yimg.com"]),
    b!("binance", false, ["binance.com", "binance.us", "bnbstatic.com"]),
    b!("coinbase", true, ["coinbase.com", "cbhq.net"]),
    b!("metamask", true, ["metamask.io"]),
    b!("blockchain", false, ["blockchain.com"]),
    b!("kraken", false, ["kraken.com"]),
    b!("ledger", false, ["ledger.com"]),
    b!("trezor", false, ["trezor.io"]),
    b!("phantom", false, ["phantom.app", "phantom.com"]),
    b!("opensea", true, ["opensea.io"]),
    b!("uniswap", true, ["uniswap.org"]),
    b!("revolut", true, ["revolut.com", "revolut.me"]),
    b!(
        "ebay",
        false,
        ["ebay.com", "ebay.fr", "ebay.de", "ebay.co.uk", "ebaystatic.com"]
    ),
    b!("leboncoin", true, ["leboncoin.fr"]),
    b!("vinted", false, ["vinted.fr", "vinted.com", "vinted.net"]),
    b!("aliexpress", true, ["aliexpress.com", "aliexpress.us", "alicdn.com"]),
    b!("cdiscount", false, ["cdiscount.com"]),
    b!("laposte", true, ["laposte.fr", "laposte.net", "labanquepostale.fr"]),
    b!("labanquepostale", true, ["labanquepostale.fr", "laposte.fr"]),
    b!("colissimo", true, ["colissimo.fr", "laposte.fr"]),
    b!("chronopost", true, ["chronopost.fr", "chronopost.com"]),
    b!("mondialrelay", true, ["mondialrelay.fr", "mondialrelay.com"]),
    b!("dhl", false, ["dhl.com", "dhl.fr", "dhl.de"]),
    b!("fedex", false, ["fedex.com"]),
    b!("ameli", false, ["ameli.fr"]),
    b!("impots", true, ["impots.gouv.fr"]),
    b!("franceconnect", true, ["franceconnect.gouv.fr"]),
    b!("antai", false, ["antai.gouv.fr"]),
    b!("caf", false, ["caf.fr"]),
    b!(
        "creditagricole",
        true,
        ["credit-agricole.fr", "credit-agricole.com", "ca-paris.fr"]
    ),
    b!(
        "societegenerale",
        true,
        ["societegenerale.fr", "societegenerale.com", "sg.fr"]
    ),
    b!(
        "bnpparibas",
        true,
        [
            "bnpparibas.fr",
            "bnpparibas.com",
            "bnpparibas.net",
            "mabanque.bnpparibas"
        ]
    ),
    b!("caisseepargne", true, ["caisse-epargne.fr"]),
    b!("creditmutuel", true, ["creditmutuel.fr", "creditmutuel.com"]),
    b!(
        "boursorama",
        true,
        ["boursorama.com", "boursobank.com", "boursorama-banque.com"]
    ),
    b!("boursobank", true, ["boursobank.com", "boursorama.com"]),
    b!("hellobank", true, ["hellobank.fr"]),
    b!(
        "orange",
        false,
        ["orange.fr", "orange.com", "orange-business.com", "sosh.fr"]
    ),
    b!("bouyguestelecom", true, ["bouyguestelecom.fr", "bouyguestelecom.com"]),
    b!("free", false, ["free.fr"]),
    b!("sfr", false, ["sfr.fr"]),
    b!("lcl", true, ["lcl.fr", "lcl.com"]),
    b!("lydia", false, ["lydia-app.com"]),
    b!("sncfconnect", true, ["sncf-connect.com", "sncf.com"]),
    b!("adobe", false, ["adobe.com", "adobelogin.com", "typekit.net"]),
    b!("whatbrowser", true, ["whatbrowser.app"]),
];

const NEAR: &[&str] = &[
    "paypay", "discogs", "finance", "switch", "gitlab", "goggle", "goggles", "minted", "tresor", "googly",
];

const SUS_TLD: &[&str] = &[
    "xyz", "top", "click", "live", "online", "site", "shop", "info", "icu", "buzz", "cyou", "rest", "monster", "cfd",
    "sbs", "quest", "zip", "mov", "support", "help", "gift", "gifts", "promo", "win", "bond", "lol", "fun", "store",
    "space", "website", "tk", "ml", "ga", "cf", "gq", "pw", "ru", "su", "cn", "ws", "cc", "vip", "work", "loan",
    "best",
];

const WORDS: &[&str] = &[
    "login",
    "log-in",
    "signin",
    "sign-in",
    "logon",
    "secure",
    "security",
    "verify",
    "verification",
    "verif",
    "account",
    "accounts",
    "support",
    "help",
    "update",
    "unlock",
    "recover",
    "recovery",
    "auth",
    "wallet",
    "gift",
    "gifts",
    "nitro",
    "free",
    "promo",
    "bonus",
    "airdrop",
    "claim",
    "reward",
    "rewards",
    "giveaway",
    "billing",
    "payment",
    "invoice",
    "refund",
    "confirm",
    "alert",
    "service",
    "services",
    "connexion",
    "compte",
    "securite",
    "assistance",
    "remboursement",
    "colis",
    "livraison",
    "suivi",
    "amende",
    "id",
    "online",
    "web",
    "app",
    "portal",
    "client",
    "clients",
    "customer",
    "member",
    "members",
    "access",
    "official",
    "center",
    "centre",
    "team",
    "safety",
    "appeal",
    "trade",
    "event",
    "check",
    "validation",
    "valider",
    "dossier",
    "carte",
    "card",
    "paiement",
    "paiements",
    "securise",
    "facture",
    "annulation",
    "bloque",
    "suspendu",
    "suspension",
    "urgent",
    "identification",
    "authentification",
    "maj",
    "download",
    "telecharger",
    "telechargement",
    "install",
    "setup",
    "crack",
    "activation",
    "activate",
    "reactivate",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub block: bool,
    pub why: &'static str,
    pub like: String,
    pub mine: bool,
}

#[derive(Default)]
pub struct Guard {
    pub on: bool,
    pub list: HashSet<u64>,
    pub mine: Vec<String>,
    pub allow: HashSet<String>,
}

thread_local! {
    pub static GUARD: RefCell<Guard> = RefCell::new(Guard::default());
}

pub fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn adapt(mut delta: u32, num: u32, first: bool) -> u32 {
    delta /= if first { 700 } else { 2 };
    delta += delta / num;
    let mut k = 0;
    while delta > 455 {
        delta /= 35;
        k += 36;
    }
    k + (36 * delta) / (delta + 38)
}

pub fn puny(input: &str) -> Option<String> {
    let (base, ext) = match input.rfind('-') {
        Some(i) => (&input[..i], &input[i + 1..]),
        None => ("", input),
    };
    if !base.is_ascii() || !ext.is_ascii() {
        return None;
    }
    let mut out: Vec<char> = base.chars().collect();
    let (mut n, mut i, mut bias) = (128u32, 0u32, 72u32);
    let b = ext.as_bytes();
    let mut pos = 0;
    while pos < b.len() {
        let old = i;
        let mut w = 1u32;
        let mut k = 36u32;
        loop {
            let c = *b.get(pos)?;
            pos += 1;
            let d = match c {
                b'a'..=b'z' => c - b'a',
                b'A'..=b'Z' => c - b'A',
                b'0'..=b'9' => c - b'0' + 26,
                _ => return None,
            } as u32;
            i = i.checked_add(d.checked_mul(w)?)?;
            let t = if k <= bias {
                1
            } else if k >= bias + 26 {
                26
            } else {
                k - bias
            };
            if d < t {
                break;
            }
            w = w.checked_mul(36 - t)?;
            k += 36;
        }
        let len = out.len() as u32 + 1;
        bias = adapt(i - old, len, old == 0);
        n = n.checked_add(i / len)?;
        i %= len;
        out.insert(i as usize, char::from_u32(n)?);
        i += 1;
    }
    Some(out.into_iter().collect())
}

pub fn unicode_host(host: &str) -> String {
    host.split('.')
        .map(|l| l.strip_prefix("xn--").and_then(puny).unwrap_or_else(|| l.to_string()))
        .collect::<Vec<_>>()
        .join(".")
}

fn fold(c: char) -> Option<char> {
    let s = match c {
        'a'..='z' | '0'..='9' | '-' => return Some(c),
        'A'..='Z' => return Some(c.to_ascii_lowercase()),
        'а' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'α' | 'ɑ' | 'ạ' | 'ả' | 'ａ' => {
            'a'
        }
        'Ь' | 'ь' | 'ƅ' | 'ḃ' | 'ｂ' => 'b',
        'с' | 'ç' | 'ć' | 'č' | 'ĉ' | 'ċ' | 'ϲ' | 'ｃ' => 'c',
        'ԁ' | 'ď' | 'đ' | 'ɗ' | 'ḍ' | 'ｄ' => 'd',
        'е' | 'ё' | 'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' | 'ė' | 'ε' | 'ẹ' | 'ｅ' => 'e',
        'ƒ' | 'ｆ' => 'f',
        'ɡ' | 'ğ' | 'ģ' | 'ĝ' | 'ġ' | 'ｇ' => 'g',
        'һ' | 'ĥ' | 'ħ' | 'հ' | 'ｈ' => 'h',
        'і' | 'ї' | 'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' | 'ι' | 'ɩ' | 'ị' | 'ｉ' => 'i',
        'ј' | 'ȷ' | 'ĵ' | 'ｊ' => 'j',
        'κ' | 'ķ' | 'к' | 'ｋ' => 'k',
        'ӏ' | 'ł' | 'ĺ' | 'ľ' | 'ļ' | 'ŀ' | 'ǀ' | 'ｌ' => 'l',
        'ｍ' => 'm',
        'ñ' | 'ń' | 'ň' | 'ņ' | 'ո' | 'ｎ' => 'n',
        'о' | 'ο' | 'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' | 'օ' | 'ọ' | 'ơ' | 'ｏ' => 'o',
        'р' | 'ρ' | 'ｐ' => 'p',
        'ԛ' | 'ｑ' => 'q',
        'ř' | 'ŕ' | 'ｒ' => 'r',
        'ѕ' | 'ś' | 'š' | 'ş' | 'ŝ' | 'ș' | 'ｓ' => 's',
        'ť' | 'ţ' | 'ț' | 'ｔ' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' | 'υ' | 'ս' | 'ư' | 'ụ' | 'ｕ' => 'u',
        'ν' | 'ѵ' | 'ｖ' => 'v',
        'ԝ' | 'ŵ' | 'ｗ' => 'w',
        'х' | 'χ' | 'ｘ' => 'x',
        'у' | 'ý' | 'ÿ' | 'ŷ' | 'ү' | 'ｙ' => 'y',
        'ź' | 'ż' | 'ž' | 'ｚ' => 'z',
        _ => return None,
    };
    Some(s)
}

fn script(c: char) -> u8 {
    match c as u32 {
        0x30..=0x39 | 0x2d => 0,
        0x61..=0x7a | 0x41..=0x5a | 0xc0..=0x24f | 0x1e00..=0x1eff => 1,
        0x370..=0x3ff => 2,
        0x400..=0x52f => 3,
        0x530..=0x58f => 4,
        0xff00..=0xffef => 5,
        _ => 9,
    }
}

pub fn skeleton(label: &str) -> String {
    let mut s: String = label.chars().filter_map(fold).filter(|c| *c != '-').collect();
    for (a, b) in [("rn", "m"), ("vv", "w"), ("cl", "d")] {
        s = s.replace(a, b);
    }
    s.chars()
        .map(|c| match c {
            '0' => 'o',
            '1' | 'i' => 'l',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '7' => 't',
            '8' => 'b',
            '9' => 'g',
            c => c,
        })
        .collect()
}

pub fn dist(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[n][m]
}

fn official(site: &str, brand: &Brand) -> bool {
    brand.sites.contains(&site)
}

fn owned_by_any(site: &str) -> bool {
    BRANDS.iter().any(|b| official(site, b))
}

fn tokens(s: &str) -> Vec<&str> {
    s.split(['-', '.', '_']).filter(|t| !t.is_empty()).collect()
}

fn has_word(s: &str) -> bool {
    tokens(s).iter().any(|t| WORDS.contains(t)) || WORDS.iter().any(|w| w.len() >= 5 && s.contains(w))
}

fn near(label: &str, target: &str, fuzzy: bool) -> bool {
    if label == target || NEAR.contains(&label) {
        return false;
    }
    let flat: String = label.chars().filter(|c| *c != '-').collect();
    if flat == target {
        return target.len() >= 6;
    }
    let sk = skeleton(label);
    if sk == skeleton(target) && sk.len() >= 4 {
        return true;
    }
    if !fuzzy || !flat.is_ascii() {
        return false;
    }
    let d = dist(&flat, target);
    let n = target.len();
    (d == 1 && n >= 6 && (flat.len() >= n || n >= 8)) || (d == 2 && n >= 10)
}

fn embeds(label: &str, target: &str) -> bool {
    if tokens(label).contains(&target) {
        return true;
    }
    if target.len() < 6 {
        return false;
    }
    let flat: String = label.chars().filter(|c| *c != '-').collect();
    flat != target && (flat.starts_with(target) || flat.ends_with(target))
}

pub fn is_ip(host: &str) -> bool {
    host.starts_with('[') || (host.split('.').count() == 4 && host.split('.').all(|p| p.parse::<u8>().is_ok()))
}

pub fn verdict(url: &str, host: &str, site: &str, g: &Guard) -> Option<Verdict> {
    if !g.on || host.is_empty() || host == "localhost" || host.ends_with(".localhost") {
        return None;
    }
    let mk = |block: bool, why: &'static str, like: &str, mine: bool| {
        Some(Verdict {
            block,
            why,
            like: like.to_string(),
            mine,
        })
    };
    let lower = url.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://")) {
        let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
        if let Some((user, _)) = auth.rsplit_once('@') {
            let user = user.split(':').next().unwrap_or("");
            let fake = user.contains('.') && !user.contains(' ');
            return mk(fake, "userinfo", &decode_user(user), false);
        }
    }
    if g.allow.contains(site) || g.allow.contains(host) {
        return None;
    }
    if is_ip(host) {
        return None;
    }
    let mut cur = host;
    loop {
        if g.list.contains(&fnv(cur)) {
            return mk(true, "list", "", false);
        }
        if cur == site {
            break;
        }
        match cur.split_once('.') {
            Some((_, r)) if r.len() >= site.len() => cur = r,
            _ => break,
        }
    }
    if g.mine.iter().any(|m| m == site) || owned_by_any(site) {
        return None;
    }
    let uhost = unicode_host(host);
    let usite = unicode_host(site);
    let label = usite.split('.').next().unwrap_or("");
    let tld = site.rsplit('.').next().unwrap_or("");
    let sus = SUS_TLD.contains(&tld);
    let sub = uhost.strip_suffix(&usite).unwrap_or("").trim_end_matches('.');
    let idn = host.split('.').any(|l| l.starts_with("xn--"));

    let mine: Vec<(String, String)> = g
        .mine
        .iter()
        .filter_map(|m| {
            let l = m.split('.').next()?;
            (l.len() >= 5 && l.is_ascii()).then(|| (l.replace('-', ""), m.clone()))
        })
        .collect();

    for b in BRANDS {
        for s in b.sites {
            if sub.contains(&format!("{s}.")) || sub == *s {
                return mk(true, "brand", s, false);
            }
        }
    }
    for (_l, m) in &mine {
        if sub.contains(&format!("{m}.")) || sub == m {
            return mk(true, "brand", m, true);
        }
    }

    if idn {
        let sk = skeleton(label);
        for b in BRANDS {
            if sk == skeleton(b.label) {
                return mk(true, "homograph", b.sites[0], false);
            }
        }
        for (l, m) in &mine {
            if sk == skeleton(l) {
                return mk(true, "homograph", m, true);
            }
        }
        for l in uhost.split('.') {
            let mut seen = [false; 10];
            for c in l.chars() {
                seen[script(c) as usize] = true;
            }
            let latin = seen[1];
            let other = seen[2] || seen[3] || seen[4] || seen[5];
            if latin && other {
                return mk(false, "mixed", "", false);
            }
        }
    }

    for b in BRANDS {
        if near(label, b.label, b.fuzzy) || near_token(label, sub, b.label, b.fuzzy) {
            return mk(true, "lookalike", b.sites[0], false);
        }
    }
    for (l, m) in &mine {
        if near(label, l, true) || near_token(label, sub, l, true) {
            return mk(true, "lookalike", m, true);
        }
    }

    for b in BRANDS {
        if label == b.label && sus {
            return mk(true, "lookalike", b.sites[0], false);
        }
        if b.label.len() < 4 {
            continue;
        }
        if combo(label, sub, b.label, sus) {
            return mk(true, "brand", b.sites[0], false);
        }
    }
    for (l, m) in &mine {
        if combo(label, sub, l, sus) {
            return mk(true, "brand", m, true);
        }
    }
    if roblox_scam(site, sub, sus) {
        return mk(true, "scam", "roblox.com", false);
    }
    if gta_scam(site, sub, sus) {
        return mk(true, "scam", "rockstargames.com", false);
    }
    None
}

const ROBUX_WORDS: &[&str] = &[
    "robux",
    "generator",
    "generat",
    "exploit",
    "executor",
    "cheat",
    "hack",
    "middleman",
    "redeem",
    "unlimited",
];

fn roblox_scam(site: &str, sub: &str, sus: bool) -> bool {
    let full = format!("{sub}.{site}").to_ascii_lowercase();
    if !(full.contains("robux") || full.contains("roblox")) {
        return false;
    }
    sus || has_word(site) || has_word(sub) || ROBUX_WORDS.iter().any(|w| full.contains(w))
}

const GTA_WORDS: &[&str] = &[
    "generator", "generat", "money", "cash", "mod", "menu", "modmenu", "cheat", "hack", "unlock", "unlimited",
    "shark",
];

fn gta_scam(site: &str, sub: &str, sus: bool) -> bool {
    let full = format!("{sub}.{site}").to_ascii_lowercase();
    if !(full.contains("gta") || full.contains("rockstar")) {
        return false;
    }
    sus || has_word(site) || has_word(sub) || GTA_WORDS.iter().any(|w| full.contains(w))
}

fn rest_word(label: &str, target: &str) -> bool {
    let flat: String = label.chars().filter(|c| *c != '-').collect();
    let rem = flat.replacen(target, "", 1);
    !rem.is_empty()
        && (WORDS.contains(&rem.as_str())
            || WORDS
                .iter()
                .any(|w| w.len() >= 3 && (rem.starts_with(w) || rem.ends_with(w)) && rem.len() <= w.len() + 3))
}

fn combo(label: &str, sub: &str, target: &str, sus: bool) -> bool {
    let in_label = embeds(label, target);
    let in_sub = !sub.is_empty() && tokens(sub).iter().any(|t| *t == target || embeds(t, target));
    if !(in_label || in_sub) {
        return false;
    }
    let flat: String = label.chars().filter(|c| *c != '-').collect();
    let short = flat.len() <= target.len() + 4;
    (sus && (in_sub || short)) || has_word(label) || has_word(sub) || (in_label && rest_word(label, target))
}

fn near_token(label: &str, sub: &str, target: &str, fuzzy: bool) -> bool {
    let tl = tokens(label);
    if tl.len() < 2 && sub.is_empty() {
        return false;
    }
    tl.iter()
        .chain(tokens(sub).iter())
        .any(|t| t.len() >= 4 && *t != target && near(t, target, fuzzy))
}

fn decode_user(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

const EXE: &[&str] = &[
    "exe",
    "scr",
    "com",
    "pif",
    "bat",
    "cmd",
    "vbs",
    "vbe",
    "js",
    "jse",
    "wsf",
    "wsh",
    "hta",
    "lnk",
    "msi",
    "msix",
    "ps1",
    "jar",
    "cpl",
    "reg",
    "appx",
    "appxbundle",
    "msp",
    "application",
    "gadget",
    "inf",
    "url",
];

const DOCS: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "rtf", "odt", "csv", "jpg", "jpeg", "png", "gif",
    "webp", "mp3", "mp4", "mov", "avi", "mkv", "wav", "zip", "rar", "7z", "html", "htm", "jpeg", "heic",
];

pub fn file_risk(name: &str) -> Option<&'static str> {
    if name
        .chars()
        .any(|c| matches!(c as u32, 0x202a..=0x202e | 0x2066..=0x2069 | 0x200e | 0x200f | 0x061c))
    {
        return Some("bidi");
    }
    let lower = name.to_lowercase();
    let parts: Vec<&str> = lower.split('.').map(|p| p.trim()).collect();
    if parts.len() < 3 {
        if lower.contains("    ") && parts.len() == 2 && EXE.contains(&parts[1]) {
            return Some("spaces");
        }
        return None;
    }
    let last = parts[parts.len() - 1];
    let inner = parts[parts.len() - 2];
    if EXE.contains(&last) && DOCS.contains(&inner) {
        return Some("double");
    }
    None
}

pub fn exe(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower
        .rsplit('.')
        .next()
        .map(|e| EXE.contains(&e.trim()))
        .unwrap_or(false)
}

pub fn parse_list(text: &str) -> HashSet<u64> {
    let mut out = HashSet::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with('!') {
            continue;
        }
        let mut d = l.split_whitespace().last().unwrap_or("");
        if let Some(x) = d.strip_prefix("||") {
            d = x.trim_end_matches('^');
        }
        let d = d.trim_start_matches("*.").trim_end_matches('.').to_ascii_lowercase();
        if d.len() < 4 || !d.contains('.') || d == "localhost" || is_ip(&d) {
            continue;
        }
        if !d.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'.') {
            continue;
        }
        if BRANDS.iter().any(|b| b.sites.contains(&d.as_str())) {
            continue;
        }
        out.insert(fnv(&d));
    }
    out
}

pub fn same_owner(a: &str, b: &str) -> bool {
    BRANDS.iter().any(|x| x.sites.contains(&a) && x.sites.contains(&b))
}
