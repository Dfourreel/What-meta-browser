use rand::Rng;
use serde_json::{json, Value};

const FIRST_FR: &[&str] = &[
    "Lucas", "Hugo", "Louis", "Nathan", "Jules", "Arthur", "Adam", "Thomas", "Maxime", "Paul", "Enzo", "Noah", "Tom",
    "Léo", "Mathis", "Camille", "Emma", "Léa", "Chloé", "Manon", "Inès", "Jade", "Louise", "Sarah", "Lola", "Clara",
    "Zoé", "Lina", "Alice", "Julie", "Anaïs", "Romane", "Mathilde", "Océane", "Elsa", "Noé", "Gabriel", "Sacha",
];
const LAST_FR: &[&str] = &[
    "Martin", "Bernard", "Dubois", "Thomas", "Robert", "Richard", "Petit", "Durand", "Leroy", "Moreau", "Simon",
    "Laurent", "Lefebvre", "Michel", "Garcia", "David", "Bertrand", "Roux", "Vincent", "Fournier", "Morel", "Girard",
    "Andre", "Mercier", "Dupont", "Lambert", "Bonnet", "Francois", "Martinez", "Legrand", "Garnier", "Faure",
    "Rousseau", "Blanc", "Guerin", "Muller", "Henry", "Roussel", "Nicolas", "Perrin",
];
const FIRST_EN: &[&str] = &[
    "James", "Oliver", "Jack", "Harry", "Noah", "Leo", "Ethan", "Mason", "Lucas", "Liam", "Owen", "Ryan", "Dylan",
    "Emily", "Olivia", "Amelia", "Isla", "Ava", "Mia", "Grace", "Chloe", "Ella", "Lily", "Ruby", "Sophie", "Evie",
    "Hannah", "Lucy", "Megan", "Zoe", "Nora", "Alice",
];
const LAST_EN: &[&str] = &[
    "Smith", "Jones", "Taylor", "Brown", "Williams", "Wilson", "Johnson", "Davies", "Robinson", "Wright", "Thompson",
    "Evans", "Walker", "White", "Roberts", "Green", "Hall", "Wood", "Jackson", "Clarke", "Turner", "Hill", "Moore",
    "Cooper", "Ward", "Morris", "King", "Baker", "Harris", "Carter", "Parker", "Bennett",
];
const FIRST_ES: &[&str] = &[
    "Hugo",
    "Martín",
    "Lucas",
    "Mateo",
    "Pablo",
    "Daniel",
    "Alejandro",
    "Diego",
    "Adrián",
    "Álvaro",
    "Lucía",
    "Sofía",
    "Martina",
    "María",
    "Paula",
    "Julia",
    "Valeria",
    "Carla",
    "Sara",
    "Elena",
    "Irene",
    "Laura",
];
const LAST_ES: &[&str] = &[
    "García",
    "Rodríguez",
    "González",
    "Fernández",
    "López",
    "Martínez",
    "Sánchez",
    "Pérez",
    "Gómez",
    "Martín",
    "Jiménez",
    "Ruiz",
    "Hernández",
    "Díaz",
    "Moreno",
    "Álvarez",
    "Romero",
    "Navarro",
    "Torres",
    "Domínguez",
];
const FIRST_DE: &[&str] = &[
    "Ben", "Paul", "Leon", "Finn", "Elias", "Jonas", "Luis", "Noah", "Felix", "Lukas", "Emma", "Mia", "Hannah",
    "Sofia", "Lina", "Lea", "Marie", "Anna", "Lena", "Clara", "Laura", "Johanna",
];
const LAST_DE: &[&str] = &[
    "Müller",
    "Schmidt",
    "Schneider",
    "Fischer",
    "Weber",
    "Meyer",
    "Wagner",
    "Becker",
    "Schulz",
    "Hoffmann",
    "Koch",
    "Richter",
    "Klein",
    "Wolf",
    "Schröder",
    "Neumann",
    "Schwarz",
    "Braun",
    "Zimmermann",
    "Krüger",
];
const FIRST_IT: &[&str] = &[
    "Leonardo",
    "Francesco",
    "Alessandro",
    "Lorenzo",
    "Mattia",
    "Andrea",
    "Gabriele",
    "Tommaso",
    "Riccardo",
    "Edoardo",
    "Sofia",
    "Giulia",
    "Aurora",
    "Alice",
    "Ginevra",
    "Emma",
    "Giorgia",
    "Beatrice",
    "Chiara",
    "Anna",
];
const LAST_IT: &[&str] = &[
    "Rossi", "Russo", "Ferrari", "Esposito", "Bianchi", "Romano", "Colombo", "Ricci", "Marino", "Greco", "Bruno",
    "Gallo", "Conti", "De Luca", "Mancini", "Costa", "Giordano", "Rizzo", "Lombardi", "Moretti",
];
const FIRST_PT: &[&str] = &[
    "Miguel",
    "Arthur",
    "Gael",
    "Heitor",
    "Theo",
    "Davi",
    "Gabriel",
    "Bernardo",
    "Samuel",
    "João",
    "Helena",
    "Alice",
    "Laura",
    "Maria",
    "Valentina",
    "Heloísa",
    "Sofia",
    "Júlia",
    "Beatriz",
    "Mariana",
];
const LAST_PT: &[&str] = &[
    "Silva",
    "Santos",
    "Oliveira",
    "Souza",
    "Rodrigues",
    "Ferreira",
    "Alves",
    "Pereira",
    "Lima",
    "Gomes",
    "Costa",
    "Ribeiro",
    "Martins",
    "Carvalho",
    "Almeida",
    "Lopes",
    "Sousa",
    "Fernandes",
    "Vieira",
    "Barbosa",
];

const WORDS_A: &[&str] = &[
    "blue", "dark", "silent", "lucky", "swift", "frozen", "mellow", "wild", "lunar", "pixel", "neon", "crimson",
    "misty", "solar", "rapid", "quiet", "brave", "cosmic", "golden", "shadow", "polar", "velvet", "rusty", "amber",
];
const WORDS_B: &[&str] = &[
    "fox", "wolf", "otter", "raven", "tiger", "panda", "falcon", "lynx", "koala", "badger", "comet", "river", "cedar",
    "storm", "ember", "pine", "orbit", "maple", "nova", "harbor", "willow", "summit", "drift", "echo",
];

#[derive(Clone)]
pub struct Ident {
    pub first: String,
    pub last: String,
    pub user: String,
    pub pass: String,
    pub y: u32,
    pub m: u32,
    pub d: u32,
}

fn pick<'a>(r: &mut impl Rng, l: &[&'a str]) -> &'a str {
    l[r.gen_range(0..l.len())]
}

fn ascii(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            'a'..='z' | '0'..='9' => Some(c),
            'A'..='Z' => Some(c.to_ascii_lowercase()),
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'Á' | 'À' => Some('a'),
            'é' | 'è' | 'ê' | 'ë' | 'É' => Some('e'),
            'í' | 'ï' | 'î' => Some('i'),
            'ó' | 'ô' | 'ö' | 'õ' => Some('o'),
            'ú' | 'ü' | 'û' => Some('u'),
            'ç' => Some('c'),
            'ñ' => Some('n'),
            'ß' => Some('s'),
            _ => None,
        })
        .collect()
}

pub fn password(r: &mut impl Rng) -> String {
    let sets: [&[u8]; 4] = [
        b"abcdefghijkmnopqrstuvwxyz",
        b"ABCDEFGHJKLMNPQRSTUVWXYZ",
        b"23456789",
        b"-_.!?#@*",
    ];
    let all: Vec<u8> = sets.iter().flat_map(|s| s.iter().copied()).collect();
    let mut out: Vec<u8> = sets.iter().map(|s| s[r.gen_range(0..s.len())]).collect();
    while out.len() < 20 {
        out.push(all[r.gen_range(0..all.len())]);
    }
    for i in (1..out.len()).rev() {
        let j = r.gen_range(0..=i);
        out.swap(i, j);
    }
    String::from_utf8(out).unwrap_or_default()
}

pub fn make(lang: &str) -> Ident {
    let mut r = rand::thread_rng();
    let (firsts, lasts) = match lang {
        "fr" => (FIRST_FR, LAST_FR),
        "es" => (FIRST_ES, LAST_ES),
        "de" => (FIRST_DE, LAST_DE),
        "it" => (FIRST_IT, LAST_IT),
        "pt" => (FIRST_PT, LAST_PT),
        _ => (FIRST_EN, LAST_EN),
    };
    let first = pick(&mut r, firsts).to_string();
    let last = pick(&mut r, lasts).to_string();
    let user = if r.gen_bool(0.5) {
        format!(
            "{}{}{}",
            pick(&mut r, WORDS_A),
            pick(&mut r, WORDS_B),
            r.gen_range(10..1000)
        )
    } else {
        let sep = ["", ".", "_"][r.gen_range(0..3)];
        format!("{}{sep}{}{}", ascii(&first), ascii(&last), r.gen_range(10..100))
    };
    let y = r.gen_range(1986..=2003);
    let m = r.gen_range(1..=12);
    let d = r.gen_range(1..=28);
    Ident {
        first,
        last,
        user,
        pass: password(&mut r),
        y,
        m,
        d,
    }
}

impl Ident {
    pub fn json(&self, email: &str) -> Value {
        json!({
            "first": self.first,
            "last": self.last,
            "user": self.user,
            "pass": self.pass,
            "email": email,
            "y": self.y,
            "m": self.m,
            "d": self.d,
        })
    }
}
