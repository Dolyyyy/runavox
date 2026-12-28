//! Les voix livrées avec l'appli. Des personnages types, réglés à la main : aucune
//! n'imite un acteur ou une actrice.
use crate::{
    ancien::Params,
    noeuds::{MAX_NOEUDS, Recette, ecrite},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(from = "Lue")]
pub struct Voix {
    pub id: String,
    pub nom: String,
    #[serde(rename = "desc")]
    pub description: String,
    #[serde(rename = "cat")]
    pub categorie: String,
    pub icone: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub auteur: String,
    #[serde(rename = "r")]
    pub recette: Recette,
}
impl Default for Voix {
    fn default() -> Self {
        Self {
            id: String::new(),
            nom: "Sans nom".into(),
            description: String::new(),
            categorie: MES_VOIX.into(),
            icone: "magic-swirl".into(),
            auteur: String::new(),
            recette: Recette::default(),
        }
    }
}
/// Lit aussi les voix des versions 0.1 et 0.2 (`p`).
#[derive(Deserialize)]
struct Lue {
    #[serde(default)]
    id: String,
    #[serde(default)]
    nom: String,
    #[serde(default)]
    desc: String,
    #[serde(default)]
    icone: String,
    #[serde(default)]
    auteur: String,
    r: Option<Recette>,
    p: Option<Params>,
}
impl From<Lue> for Voix {
    fn from(l: Lue) -> Self {
        nettoyer(Voix {
            id: l.id,
            nom: l.nom,
            description: l.desc,
            categorie: MES_VOIX.into(),
            icone: l.icone,
            auteur: l.auteur,
            recette: l
                .r
                .or_else(|| l.p.map(|p| Recette::ancienne(&p)))
                .unwrap_or_default(),
        })
    }
}

pub const MES_VOIX: &str = "Mes voix";
pub const COMMUNAUTE: &str = "Communauté";
pub const CATEGORIES: [&str; 6] = [
    "Sorciers",
    "Créatures",
    "Esprits",
    "Narration",
    "Objets enchantés",
    "Classiques",
];

/// Une voix dans un fichier : `voix/` (livrées) et `communaute/` (proposées par les joueurs).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fiche {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub nom: String,
    pub categorie: String,
    pub description: String,
    pub icone: String,
    pub auteur: String,
    /// Correction de volume en dB, mesurée par `runavox --niveaux`.
    #[serde(default)]
    pub volume: f32,
    pub effets: Vec<String>,
}

impl Fiche {
    pub fn vers_voix(&self, id: &str) -> Result<Voix, String> {
        if self.effets.len() > MAX_NOEUDS {
            return Err(format!("{MAX_NOEUDS} effets au maximum"));
        }
        let mut r = ecrite(&self.effets.join(" | "))?;
        r.gain = borne_gain(self.volume);
        Ok(Voix {
            id: id.into(),
            categorie: self.categorie.clone(),
            recette: r,
            ..nettoyer(Voix {
                nom: self.nom.clone(),
                description: self.description.clone(),
                icone: self.icone.clone(),
                auteur: self.auteur.clone(),
                ..Default::default()
            })
        })
    }
    pub fn de(v: &Voix, categorie: &str) -> Self {
        Self {
            id: String::new(),
            nom: v.nom.clone(),
            categorie: categorie.into(),
            description: v.description.clone(),
            icone: v.icone.clone(),
            auteur: v.auteur.clone(),
            volume: (v.recette.gain * 10.0).round() / 10.0,
            effets: v.recette.lignes(),
        }
    }
}
fn borne_gain(g: f32) -> f32 {
    if g.is_finite() {
        g.clamp(-24.0, 24.0)
    } else {
        0.0
    }
}

mod fiches {
    include!(concat!(env!("OUT_DIR"), "/voix.rs"));
}

/// Les voix livrées, rangées par catégorie puis par nom.
pub fn livrees() -> Vec<Voix> {
    let mut v: Vec<Voix> = fiches::TOUTES
        .iter()
        .map(|(id, j)| {
            serde_json::from_str::<Fiche>(j)
                .map_err(|e| e.to_string())
                .and_then(|f| f.vers_voix(id))
                .unwrap_or_else(|e| panic!("voix/{id}.json : {e}"))
        })
        .collect();
    let rang = |c: &str| CATEGORIES.iter().position(|x| *x == c).unwrap_or(99);
    v.sort_by(|a, b| (rang(&a.categorie), &a.nom).cmp(&(rang(&b.categorie), &b.nom)));
    v
}

/// Lit le catalogue de la communauté. Une voix illisible est ignorée, les autres restent.
pub fn catalogue(j: &[u8]) -> Vec<Voix> {
    let l: Vec<serde_json::Value> = serde_json::from_slice(j).unwrap_or_default();
    l.into_iter()
        .take(2000)
        .filter_map(|x| {
            let f: Fiche = serde_json::from_value(x).ok()?;
            let id = slug(&f.id);
            if id.is_empty() {
                return None;
            }
            let mut v = f.vers_voix(&format!("c-{id}")).ok()?;
            v.categorie = COMMUNAUTE.into();
            Some(v)
        })
        .collect()
}
/// Nom simplifié, sûr comme nom de fichier.
pub fn slug(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() {
        let c = match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'û' | 'ù' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            o.push(c)
        } else if !o.ends_with('-') && !o.is_empty() {
            o.push('-')
        }
    }
    o.truncate(40);
    o.trim_end_matches('-').into()
}

const PREFIXE: &str = "RVX2-";
/// Code texte à coller dans Discord pour donner une voix à quelqu'un.
pub fn vers_code(v: &Voix) -> String {
    use base64::Engine;
    use std::io::Write;
    let j = serde_json::json!({ "nom": v.nom, "desc": v.description, "icone": v.icone, "auteur": v.auteur, "r": v.recette });
    let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    let _ = z.write_all(&serde_json::to_vec(&j).unwrap_or_default());
    format!(
        "{PREFIXE}{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(z.finish().unwrap_or_default())
    )
}
pub fn depuis_code(s: &str) -> Option<Voix> {
    use base64::Engine;
    use std::io::Read;
    let s: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '`')
        .collect();
    let brut = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(
            s.strip_prefix(PREFIXE)
                .or_else(|| s.strip_prefix("RVX1-"))?,
        )
        .ok()?;
    let mut j = Vec::new();
    flate2::read::DeflateDecoder::new(&brut[..])
        .take(65536)
        .read_to_end(&mut j)
        .ok()?;
    serde_json::from_slice(&j).ok()
}
pub fn nettoyer(mut v: Voix) -> Voix {
    v.nom = v.nom.chars().filter(|c| !c.is_control()).take(32).collect();
    if v.nom.trim().is_empty() {
        v.nom = "Sans nom".into()
    }
    v.auteur = v
        .auteur
        .chars()
        .filter(|c| !c.is_control())
        .take(32)
        .collect();
    v.description = v
        .description
        .chars()
        .filter(|c| !c.is_control())
        .take(90)
        .collect();
    if v.icone.is_empty() {
        v.icone = "magic-swirl".into()
    }
    v.categorie = MES_VOIX.into();
    v
}
