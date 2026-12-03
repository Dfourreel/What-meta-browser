use serde_json::{json, Value};

const PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "yclid",
    "twclid",
    "ttclid",
    "igshid",
    "igsh",
    "mc_cid",
    "mc_eid",
    "_hsenc",
    "_hsmi",
    "__hssc",
    "__hstc",
    "__hsfp",
    "hsctatracking",
    "mkt_tok",
    "ref_src",
    "ref_url",
    "li_fat_id",
    "s_cid",
    "oly_anon_id",
    "oly_enc_id",
    "vero_id",
    "vero_conv",
    "rb_clickid",
    "wickedid",
    "xtor",
    "spm",
    "scm",
    "srsltid",
    "_ga",
    "_gl",
    "epik",
    "_branch_match_id",
    "_branch_referrer",
    "mibextid",
    "rdid",
    "sc_channel",
    "sc_campaign",
    "sc_country",
    "sc_geo",
    "sc_outcome",
];

const PREFIXES: &[&str] = &[
    "utm_",
    "pd_rd_",
    "pf_rd_",
    "pk_",
    "mtm_",
    "at_medium",
    "at_campaign",
    "__cft__",
];

const SITE_PARAMS: &[(&str, &[&str])] = &[
    ("youtube.com", &["si", "feature", "pp"]),
    ("youtu.be", &["si", "feature"]),
    ("spotify.com", &["si"]),
    ("x.com", &["s", "t"]),
    ("twitter.com", &["s", "t"]),
    (
        "tiktok.com",
        &[
            "_r",
            "_t",
            "is_from_webapp",
            "sender_device",
            "sender_web_id",
            "share_link_id",
        ],
    ),
    ("instagram.com", &["img_index"]),
    ("reddit.com", &["share_id", "rdt"]),
    (
        "linkedin.com",
        &["trk", "trackingid", "lipi", "refid", "midtoken", "midsig", "trkemail"],
    ),
    (
        "amazon.",
        &[
            "ref",
            "ref_",
            "content-id",
            "crid",
            "dib",
            "dib_tag",
            "sprefix",
            "qid",
            "sr",
            "psc",
        ],
    ),
    (
        "aliexpress.",
        &[
            "aff_platform",
            "aff_trace_key",
            "algo_expid",
            "algo_pvid",
            "btsid",
            "ws_ab_test",
        ],
    ),
];

pub struct Wrap {
    pub host: &'static str,
    pub path: &'static str,
    pub keys: &'static [&'static str],
    pub b64: bool,
}

pub const WRAPS: &[Wrap] = &[
    Wrap {
        host: "google.*",
        path: "/url",
        keys: &["q", "url"],
        b64: false,
    },
    Wrap {
        host: "youtube.com",
        path: "/redirect",
        keys: &["q"],
        b64: false,
    },
    Wrap {
        host: "l.facebook.com",
        path: "/l.php",
        keys: &["u"],
        b64: false,
    },
    Wrap {
        host: "lm.facebook.com",
        path: "/l.php",
        keys: &["u"],
        b64: false,
    },
    Wrap {
        host: "l.messenger.com",
        path: "/l.php",
        keys: &["u"],
        b64: false,
    },
    Wrap {
        host: "l.instagram.com",
        path: "/",
        keys: &["u"],
        b64: false,
    },
    Wrap {
        host: "out.reddit.com",
        path: "/",
        keys: &["url"],
        b64: false,
    },
    Wrap {
        host: "steamcommunity.com",
        path: "/linkfilter",
        keys: &["url", "u"],
        b64: false,
    },
    Wrap {
        host: "linkedin.com",
        path: "/redir/redirect",
        keys: &["url"],
        b64: false,
    },
    Wrap {
        host: "slack-redir.net",
        path: "/link",
        keys: &["url"],
        b64: false,
    },
    Wrap {
        host: "away.vk.com",
        path: "/away.php",
        keys: &["to"],
        b64: false,
    },
    Wrap {
        host: "vk.com",
        path: "/away.php",
        keys: &["to"],
        b64: false,
    },
    Wrap {
        host: "t.umblr.com",
        path: "/redirect",
        keys: &["z"],
        b64: false,
    },
    Wrap {
        host: "duckduckgo.com",
        path: "/l/",
        keys: &["uddg"],
        b64: false,
    },
    Wrap {
        host: "bing.com",
        path: "/ck/a",
        keys: &["u"],
        b64: true,
    },
];

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Nav,
    Copy,
}

struct Parts<'a> {
    head: &'a str,
    query: Option<&'a str>,
    frag: Option<&'a str>,
    host: String,
    path: &'a str,
}

fn split(u: &str) -> Option<Parts<'_>> {
    let lower = u.get(..8).unwrap_or(u).to_ascii_lowercase();
    let skip = if lower.starts_with("https://") {
        8
    } else if lower.starts_with("http://") {
        7
    } else {
        return None;
    };
    let (before_frag, frag) = match u.find('#') {
        Some(i) => (&u[..i], Some(&u[i + 1..])),
        None => (u, None),
    };
    let (head, query) = match before_frag.find('?') {
        Some(i) => (&before_frag[..i], Some(&before_frag[i + 1..])),
        None => (before_frag, None),
    };
    if head.len() < skip {
        return None;
    }
    let rest = &head[skip..];
    let (auth, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let auth = auth.rsplit('@').next().unwrap_or(auth);
    let host = if auth.starts_with('[') {
        auth.split(']').next().unwrap_or(auth).to_string() + "]"
    } else {
        auth.split(':').next().unwrap_or(auth).to_string()
    };
    Some(Parts {
        head,
        query,
        frag,
        host: host.trim_end_matches('.').to_ascii_lowercase(),
        path,
    })
}

pub fn host_of(u: &str) -> String {
    split(u).map(|p| p.host).unwrap_or_default()
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn decode(s: &str, plus: bool) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(if plus && b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn b64url(s: &str) -> Option<String> {
    let mut bits = 0u32;
    let mut n = 0;
    let mut out = Vec::new();
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        bits = (bits << 6) | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    String::from_utf8(out).ok()
}

fn host_is(host: &str, want: &str) -> bool {
    let h = host.strip_prefix("www.").unwrap_or(host);
    if let Some(brand) = want.strip_suffix(".*") {
        let Some(rest) = h.strip_prefix(brand).and_then(|r| r.strip_prefix('.')) else {
            return false;
        };
        let parts: Vec<&str> = rest.split('.').collect();
        return (1..=2).contains(&parts.len())
            && parts
                .iter()
                .all(|p| (2..=3).contains(&p.len()) && p.bytes().all(|c| c.is_ascii_lowercase()));
    }
    h == want || h.ends_with(&format!(".{want}"))
}

fn site_has(host: &str, key: &str) -> bool {
    let h = host.strip_prefix("www.").unwrap_or(host);
    if key.ends_with('.') {
        return h.starts_with(key) || h.contains(&format!(".{key}"));
    }
    h == key || h.ends_with(&format!(".{key}"))
}

fn tracker(host: &str, key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    if PARAMS.contains(&k.as_str()) || PREFIXES.iter().any(|p| k.starts_with(p)) {
        return true;
    }
    SITE_PARAMS
        .iter()
        .any(|(site, keys)| site_has(host, site) && keys.contains(&k.as_str()))
}

fn param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (decode(k, true).eq_ignore_ascii_case(key)).then_some(v)
    })
}

fn unwrap_once(u: &str) -> Option<String> {
    let p = split(u)?;
    let q = p.query?;
    for w in WRAPS {
        if !host_is(&p.host, w.host) {
            continue;
        }
        let path_ok = if w.path == "/" {
            true
        } else {
            p.path == w.path || p.path.starts_with(&format!("{}/", w.path.trim_end_matches('/')))
        };
        if !path_ok {
            continue;
        }
        for k in w.keys {
            let Some(raw) = param(q, k) else { continue };
            let mut v = decode(raw, true);
            if w.b64 {
                let Some(rest) = v.strip_prefix("a1") else { continue };
                let Some(d) = b64url(rest) else { continue };
                v = d;
            }
            let v = v.trim().to_string();
            if split(&v).is_some_and(|x| !x.host.is_empty()) && !v.contains(['\n', '\r', ' ']) {
                return Some(v);
            }
        }
    }
    None
}

fn amazon(p: &Parts) -> Option<String> {
    let h = p.host.strip_prefix("www.").unwrap_or(&p.host);
    if !(h.starts_with("amazon.") || h.contains(".amazon.")) {
        return None;
    }
    for marker in ["/dp/", "/gp/product/"] {
        if let Some(i) = p.path.find(marker) {
            let asin: String = p.path[i + marker.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if asin.len() == 10 {
                let scheme = if p.head.to_ascii_lowercase().starts_with("https") {
                    "https"
                } else {
                    "http"
                };
                let auth = &p.head[p.head.find("://").map(|i| i + 3).unwrap_or(0)..];
                let auth = auth.split('/').next().unwrap_or("");
                return Some(format!("{scheme}://{auth}/dp/{asin}"));
            }
        }
    }
    None
}

fn strip(u: &str, mode: Mode) -> String {
    let Some(p) = split(u) else {
        return u.to_string();
    };
    if mode == Mode::Copy {
        if let Some(a) = amazon(&p) {
            return a;
        }
    }
    let mut out = p.head.to_string();
    if let Some(q) = p.query {
        let bad = |piece: &&str| tracker(&p.host, &decode(piece.split('=').next().unwrap_or(""), true));
        if q.split('&').any(|x| bad(&x)) {
            let keep: Vec<&str> = q.split('&').filter(|x| !x.is_empty() && !bad(x)).collect();
            if !keep.is_empty() {
                out.push('?');
                out.push_str(&keep.join("&"));
            }
        } else {
            out.push('?');
            out.push_str(q);
        }
    }
    if let Some(f) = p.frag {
        let fl = f.to_ascii_lowercase();
        if !(fl.starts_with("utm_") || fl.starts_with("xtor")) {
            out.push('#');
            out.push_str(f);
        }
    }
    out
}

pub fn link(u: &str, mode: Mode) -> String {
    let mut cur = u.trim().to_string();
    for _ in 0..4 {
        match unwrap_once(&cur) {
            Some(n) if n != cur => cur = n,
            _ => break,
        }
    }
    strip(&cur, mode)
}

pub fn copy(u: &str) -> String {
    link(u, Mode::Copy)
}

pub fn nav(u: &str) -> Option<String> {
    if split(u).is_none() {
        return None;
    }
    let c = link(u, Mode::Nav);
    (c != u).then_some(c)
}

pub fn rules() -> Value {
    json!({
        "params": PARAMS,
        "prefixes": PREFIXES,
        "sites": SITE_PARAMS
            .iter()
            .map(|(s, k)| Value::Array(vec![json!(s), json!(k)]))
            .collect::<Vec<_>>(),
        "wraps": WRAPS
            .iter()
            .map(|w| Value::Array(vec![json!(w.host), json!(w.path), json!(w.keys), json!(w.b64)]))
            .collect::<Vec<_>>(),
    })
}
