pub struct Parsed {
    pub items: Vec<(String, String, String)>,
    pub skipped: usize,
}

const URL_KEYS: [&str; 14] = [
    "url",
    "login_uri",
    "login url",
    "website",
    "web site",
    "site web",
    "url de connexion",
    "uri",
    "origin",
    "hostname",
    "domain",
    "site",
    "adresse",
    "address",
];
const USER_KEYS: [&str; 13] = [
    "username",
    "login_username",
    "user name",
    "login name",
    "nom d'utilisateur",
    "identifiant",
    "login",
    "email",
    "e-mail",
    "utilisateur",
    "user",
    "mail",
    "account",
];
const PASS_KEYS: [&str; 9] = [
    "password",
    "login_password",
    "mot de passe",
    "motdepasse",
    "pass",
    "mdp",
    "pwd",
    "passwd",
    "passe",
];

pub fn parse(text: &str, site_of: &dyn Fn(&str) -> String) -> Parsed {
    let text = text.trim_start_matches('\u{feff}');
    let mut out = Parsed {
        items: Vec::new(),
        skipped: 0,
    };
    if !csv_with_header(text, site_of, &mut out) {
        plain_text(text, site_of, &mut out);
    }
    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();
    for it in out.items.into_iter().rev() {
        if seen.insert((it.0.clone(), it.1.clone())) {
            items.push(it);
        }
    }
    items.reverse();
    out.items = items;
    out
}

fn norm_key(k: &str) -> String {
    k.trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .trim()
        .to_lowercase()
        .replace('_', " ")
}

fn is_key(k: &str, keys: &[&str]) -> bool {
    let k = norm_key(k);
    keys.iter().any(|x| k == x.replace('_', " "))
}

fn csv_records(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.trim().is_empty() {
            field.clear();
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut field));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            if row.iter().any(|f| !f.trim().is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            field.push(c);
        }
    }
    row.push(field);
    if row.iter().any(|f| !f.trim().is_empty()) {
        rows.push(row);
    }
    rows
}

fn csv_with_header(text: &str, site_of: &dyn Fn(&str) -> String, out: &mut Parsed) -> bool {
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let sep = [',', ';', '\t']
        .into_iter()
        .max_by_key(|s| first.matches(*s).count())
        .unwrap_or(',');
    let rows = csv_records(text, sep);
    let Some(head) = rows.first() else {
        return false;
    };
    let cols = |keys: &[&str]| -> Vec<usize> {
        let mut v = Vec::new();
        for k in keys {
            for (i, h) in head.iter().enumerate() {
                if is_key(h, &[k]) && !v.contains(&i) {
                    v.push(i);
                }
            }
        }
        v
    };
    let pass_cols = cols(&PASS_KEYS);
    let mut url_cols = cols(&URL_KEYS);
    let user_cols = cols(&USER_KEYS);
    url_cols.extend(
        head.iter()
            .enumerate()
            .filter(|(_, h)| matches!(norm_key(h).as_str(), "title" | "name" | "titre" | "nom"))
            .map(|(i, _)| i),
    );
    if pass_cols.is_empty() || url_cols.is_empty() {
        return false;
    }
    for r in rows.iter().skip(1) {
        let first = |cols: &[usize], ok: &dyn Fn(&str) -> bool| -> String {
            cols.iter()
                .filter_map(|i| r.get(*i))
                .map(|s| s.trim().to_string())
                .find(|s| !s.is_empty() && ok(s))
                .unwrap_or_default()
        };
        let site = url_cols
            .iter()
            .filter_map(|i| r.get(*i))
            .map(|s| site_of(s.trim()))
            .find(|s| !s.is_empty())
            .unwrap_or_default();
        let pass = pass_cols
            .iter()
            .filter_map(|i| r.get(*i))
            .find(|s| !s.is_empty())
            .cloned()
            .unwrap_or_default();
        if site.is_empty() || pass.is_empty() {
            out.skipped += 1;
            continue;
        }
        out.items.push((site, first(&user_cols, &|_| true), pass));
    }
    true
}

fn looks_like_site(s: &str) -> bool {
    let s = s.trim();
    if s.starts_with("http://") || s.starts_with("https://") {
        return true;
    }
    if s.contains('@') || s.contains(' ') || s.len() < 4 {
        return false;
    }
    let host = s.split(['/', ':']).next().unwrap_or("");
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() >= 2
        && parts.iter().all(|p| !p.is_empty())
        && parts
            .last()
            .map(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()))
            .unwrap_or(false)
}

fn from_fields(f: &[String], sep: &str, site_of: &dyn Fn(&str) -> String) -> Option<(String, String, String)> {
    let f: Vec<&str> = f.iter().map(|s| s.trim()).collect();
    if f.len() < 2 {
        return None;
    }
    let (site, user, pass) = if looks_like_site(f[0]) {
        match f.len() {
            2 => (f[0], "", f[1].to_string()),
            _ => (f[0], f[1], f[2..].join(sep)),
        }
    } else if looks_like_site(f[f.len() - 1]) {
        let n = f.len() - 1;
        match n {
            1 => (f[n], "", f[0].to_string()),
            _ => (f[n], f[0], f[1..n].join(sep)),
        }
    } else {
        return None;
    };
    let site = site_of(site);
    let pass = pass.trim().to_string();
    (!site.is_empty() && !pass.is_empty()).then(|| (site, user.to_string(), pass))
}

fn colon_line(line: &str, site_of: &dyn Fn(&str) -> String) -> Option<(String, String, String)> {
    let (scheme, rest) = match line.find("://") {
        Some(i) => (&line[..i + 3], &line[i + 3..]),
        None => ("", line),
    };
    let mut parts: Vec<&str> = rest.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let mut host = parts.remove(0).to_string();
    if parts.len() >= 3
        && parts[0]
            .split('/')
            .next()
            .map(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            .unwrap_or(false)
    {
        host.push(':');
        host.push_str(parts.remove(0));
    }
    let user = parts.remove(0).to_string();
    let pass = parts.join(":");
    if !looks_like_site(&format!("{scheme}{host}")) {
        return None;
    }
    let site = site_of(&format!("{scheme}{host}"));
    (!site.is_empty() && !pass.is_empty()).then_some((site, user, pass))
}

fn plain_text(text: &str, site_of: &dyn Fn(&str) -> String, out: &mut Parsed) {
    let mut block: (String, String, String) = Default::default();
    let mut in_block = false;
    let flush = |b: &mut (String, String, String), out: &mut Parsed| {
        if !b.0.is_empty() || !b.2.is_empty() {
            let site = site_of(&b.0);
            if site.is_empty() || b.2.is_empty() {
                out.skipped += 1;
            } else {
                out.items.push((site, b.1.trim().to_string(), b.2.clone()));
            }
        }
        *b = Default::default();
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with("//")
            || line.chars().all(|c| "-=_*".contains(c))
        {
            if in_block {
                flush(&mut block, out);
                in_block = false;
            }
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            if is_key(k, &URL_KEYS) || is_key(k, &USER_KEYS) || is_key(k, &PASS_KEYS) {
                if is_key(k, &URL_KEYS) {
                    if in_block && !block.0.is_empty() {
                        flush(&mut block, out);
                    }
                    block.0 = v.to_string();
                } else if is_key(k, &USER_KEYS) {
                    block.1 = v.to_string();
                } else {
                    block.2 = v.to_string();
                }
                in_block = true;
                continue;
            }
        }
        if in_block {
            flush(&mut block, out);
            in_block = false;
        }
        let mut found = None;
        for sep in ['\t', ';', '|', ','] {
            let f: Vec<String> = line.split(sep).map(|s| s.to_string()).collect();
            if f.len() >= 3 || (f.len() == 2 && sep != ',') {
                found = from_fields(&f, &sep.to_string(), site_of);
                if found.is_some() {
                    break;
                }
            }
        }
        if found.is_none() {
            let f: Vec<String> = line.split_whitespace().map(|s| s.to_string()).collect();
            if f.len() == 3 {
                found = from_fields(&f, " ", site_of);
            }
        }
        if found.is_none() {
            found = colon_line(line, site_of);
        }
        match found {
            Some(it) => out.items.push(it),
            None => out.skipped += 1,
        }
    }
    if in_block {
        flush(&mut block, out);
    }
}
