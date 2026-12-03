use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

const DATA: &str = include_str!("i18n.json");
const ENGINE_JS: &str = include_str!("i18n.js");

struct Data {
    langs: Vec<(String, String)>,
    keys: Vec<String>,
    pats: Vec<String>,
    index: HashMap<String, usize>,
    t: HashMap<String, (Vec<String>, Vec<String>)>,
}

static DB: OnceLock<Data> = OnceLock::new();
static CUR: RwLock<String> = RwLock::new(String::new());

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
        .unwrap_or_default()
}

fn db() -> &'static Data {
    DB.get_or_init(|| {
        let v: Value = serde_json::from_str(DATA).unwrap_or(Value::Null);
        let langs = v["langs"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|l| {
                        (
                            l[0].as_str().unwrap_or("").to_string(),
                            l[1].as_str().unwrap_or("").to_string(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_else(|| vec![("fr".to_string(), "Français".to_string())]);
        let keys = strings(&v["keys"]);
        let pats = strings(&v["pats"]);
        let index = keys.iter().enumerate().map(|(i, k)| (k.clone(), i)).collect();
        let mut t = HashMap::new();
        if let Some(o) = v["t"].as_object() {
            for (code, l) in o {
                t.insert(code.clone(), (strings(&l["k"]), strings(&l["p"])));
            }
        }
        Data {
            langs,
            keys,
            pats,
            index,
            t,
        }
    })
}

pub fn supported(code: &str) -> bool {
    db().langs.iter().any(|(c, _)| c == code)
}

pub fn system() -> String {
    let id = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
    let code = match id {
        0x01 => "ar",
        0x04 => "zh",
        0x07 => "de",
        0x09 => "en",
        0x0a => "es",
        0x0c => "fr",
        0x10 => "it",
        0x11 => "ja",
        0x16 => "pt",
        0x19 => "ru",
        _ => "en",
    };
    code.to_string()
}

pub fn resolve(pref: &str) -> String {
    if !pref.is_empty() && supported(pref) {
        pref.to_string()
    } else {
        system()
    }
}

pub fn set(code: &str) {
    if let Ok(mut c) = CUR.write() {
        *c = code.to_string();
    }
}

pub fn current() -> String {
    let c = CUR.read().map(|c| c.clone()).unwrap_or_default();
    if c.is_empty() {
        system()
    } else {
        c
    }
}

pub fn tr(s: &str) -> String {
    let d = db();
    let lang = current();
    match (d.index.get(s), d.t.get(&lang)) {
        (Some(&i), Some((k, _))) => match k.get(i) {
            Some(v) if !v.is_empty() => v.clone(),
            _ => s.to_string(),
        },
        _ => s.to_string(),
    }
}

fn text(s: &str) -> Value {
    Value::String(s.to_string())
}

pub fn langs() -> Value {
    Value::Array(
        db().langs
            .iter()
            .map(|(c, n)| Value::Array(vec![text(c), text(n)]))
            .collect(),
    )
}

pub fn store_hl() -> String {
    match current().as_str() {
        "zh" => "zh-CN".to_string(),
        "pt" => "pt-BR".to_string(),
        c => c.to_string(),
    }
}

pub fn script() -> String {
    let d = db();
    let lang = current();
    let cjk = lang == "zh" || lang == "ja";
    let mut pack = Map::new();
    pack.insert("lang".into(), text(&lang));
    pack.insert("rtl".into(), Value::Bool(lang == "ar"));
    pack.insert("dot".into(), text(if cjk { "。" } else { "." }));
    pack.insert("sp".into(), text(if cjk { "" } else { " " }));
    if let Some((k, p)) = d.t.get(&lang) {
        let mut dict = Map::new();
        for (i, key) in d.keys.iter().enumerate() {
            if let Some(v) = k.get(i).filter(|v| !v.is_empty()) {
                dict.insert(key.clone(), text(v));
            }
        }
        let pats: Vec<Value> = d
            .pats
            .iter()
            .enumerate()
            .filter_map(|(i, re)| {
                p.get(i)
                    .filter(|v| !v.is_empty())
                    .map(|v| Value::Array(vec![text(re), text(v)]))
            })
            .collect();
        pack.insert("d".into(), Value::Object(dict));
        pack.insert("p".into(), Value::Array(pats));
    }
    let pack = Value::Object(pack).to_string().replace("</", "<\\/");
    ENGINE_JS.replace("__PACK__", &pack)
}

pub fn content_words() -> String {
    let mut m = Map::new();
    m.insert("locked".into(), text(&tr("Coffre verrouillé : l'ouvrir")));
    m.insert("noid".into(), text(&tr("(sans identifiant)")));
    m.insert("strong".into(), text(&tr("Utiliser un mot de passe fort")));
    m.insert("ident".into(), text(&tr("Identité jetable")));
    m.insert(
        "identsub".into(),
        text(&tr("Remplir avec un mail jetable, un nom et un mot de passe inventés")),
    );
    m.insert("clipt".into(), text(&tr("Copie bloquée par what")));
    m.insert(
        "clipbody".into(),
        text(&tr("Ce site a voulu copier une commande. Ne colle jamais une commande dans Windows + R ou un terminal parce qu'un site te le demande.")),
    );
    m.insert(
        "clipfake".into(),
        text(&tr("Faux captcha : ce site veut te faire coller une commande dans Windows pour installer un virus. Ferme la page.")),
    );
    m.insert("clipforce".into(), text(&tr("Copier quand même")));
    m.insert("clipok".into(), text(&tr("Compris")));
    m.insert("formt".into(), text(&tr("Formulaire non chiffré")));
    m.insert(
        "formbody".into(),
        text(&tr(
            "Ce que tu envoies à {0} part en clair : quelqu'un sur le même réseau peut le lire.",
        )),
    );
    m.insert("formsend".into(), text(&tr("Envoyer quand même")));
    m.insert("formno".into(), text(&tr("Annuler")));
    Value::Object(m).to_string()
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}
