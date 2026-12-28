//! Les codes texte à coller dans Discord pour donner une voix à quelqu'un : du JSON compressé,
//! puis écrit en lettres et en chiffres.
use super::Voix;
use crate::noeuds::Recette;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use serde::Serialize;
use std::io::{Read, Write};

const PREFIXE: &str = "RVX2-";
/// Codes des versions 0.1 et 0.2. Même emballage, seuls les réglages dedans sont différents.
const ANCIEN_PREFIXE: &str = "RVX1-";
/// Taille maximale d'une voix décompressée. Un petit code peut en cacher un énorme.
const TAILLE_MAX: u64 = 64 * 1024;

/// Ce qu'on donne aux autres : ni l'identifiant ni la catégorie, qui sont propres à chacun.
#[derive(Serialize)]
struct VoixDonnee<'a> {
    nom: &'a str,
    #[serde(rename = "desc")]
    description: &'a str,
    icone: &'a str,
    auteur: &'a str,
    #[serde(rename = "r")]
    recette: &'a Recette,
}

/// Le code d'une voix.
#[must_use]
pub fn vers_code(voix: &Voix) -> String {
    let json = serde_json::to_vec(&VoixDonnee {
        nom: &voix.nom,
        description: &voix.description,
        icone: &voix.icone,
        auteur: &voix.auteur,
        recette: &voix.recette,
    })
    .unwrap_or_default();
    emballer(PREFIXE, &json)
}

/// Écrire en mémoire ne peut pas échouer, d'où les erreurs ignorées.
fn emballer(prefixe: &str, json: &[u8]) -> String {
    let mut compresseur = DeflateEncoder::new(Vec::new(), Compression::best());
    let _ = compresseur.write_all(json);
    let compresse = compresseur.finish().unwrap_or_default();
    format!("{prefixe}{}", URL_SAFE_NO_PAD.encode(compresse))
}

/// La voix d'un code reçu, nettoyée et bornée, ou `None` si le code est faux ou incomplet.
#[must_use]
pub fn depuis_code(texte: &str) -> Option<Voix> {
    if texte.len() as u64 > 2 * TAILLE_MAX {
        return None;
    }
    // Discord ajoute des accents graves et des retours à la ligne autour d'un code.
    let code: String = texte
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '`')
        .collect();
    let corps = code
        .strip_prefix(PREFIXE)
        .or_else(|| code.strip_prefix(ANCIEN_PREFIXE))?;
    let compresse = URL_SAFE_NO_PAD.decode(corps).ok()?;
    let mut json = Vec::new();
    DeflateDecoder::new(compresse.as_slice())
        .take(TAILLE_MAX)
        .read_to_end(&mut json)
        .ok()?;
    serde_json::from_slice(&json).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{noeuds::MAX_NOEUDS, voix::MES_VOIX};
    use serde_json::json;

    fn code(json: &serde_json::Value) -> String {
        emballer(PREFIXE, &serde_json::to_vec(json).unwrap())
    }

    /// Un code donné par une version déjà sortie, gardé tel quel.
    const CODE_PARTAGE: &str = "RVX2-TZBNDoIwEIWvQmYNRAv4wymMcWdcjFgrCbRaKDEhXMaV9-BiTqn8dDPzZr55eWkLaGpuNKRwNBIb9QYfbrzKaHDoP7SquO9pNC9D9YmVV-v-W3klFrmQnOA8U1RTqLUqCtJSlaROf0XGLQjMJaRBFLL98BIWrTdsFxMM6bkFe6CEtm6N5a3dOoxJPqgLNtB1vqNckJG702QVJsm8vwZjjAHAAdgz0o6dPNl8k-WSlzieZBPnLrYLdy5wsr46Fx8ENRHVJ9V4kTQQWrkfWmS1wKXrfg";

    #[test]
    fn un_code_deja_partage_reste_lisible() {
        let voix = depuis_code(CODE_PARTAGE).unwrap();
        assert_eq!(voix.nom, "Troll");
        assert_eq!(voix.description, "Pâteuse, rauque, pas très maligne");
        assert_eq!((voix.auteur.as_str(), voix.recette.gain), ("Runavox", -3.3));
        assert_eq!(
            voix.recette.lignes(),
            [
                "ogre h=-6 e=1.4",
                "rauque f=0.55",
                "b-troll f=0.4 h=-2 a=0.92",
                "cinema f=0.75 c=0.4",
                "egal g=3 b=-2 p=4",
                "r-grogne f=0.4"
            ]
        );
    }

    #[test]
    fn un_code_abime_par_discord_se_lit_quand_meme() {
        let propre = code(&json!({ "nom": "Ogre", "r": { "n": [{ "m": "ogre" }] } }));
        let (debut, fin) = propre.split_at(20);
        let sale = format!("```\n{debut}\r\n {fin}\n```");
        assert_eq!(depuis_code(&sale), depuis_code(&propre));
        assert!(depuis_code(&propre).is_some());
    }

    #[test]
    fn un_ancien_code_garde_ses_effets_dans_l_ordre() {
        let json = json!({ "nom": "Démon", "desc": "", "icone": "devil-mask",
            "p": { "hauteur": -7, "saturation": 0.3, "reverb": 0.2, "ambiance": "Feu", "gain": -2,
                   "couches": [{ "hauteur": -12, "volume": 0.5 }] } });
        let code = emballer(ANCIEN_PREFIXE, &serde_json::to_vec(&json).unwrap());
        let voix = depuis_code(&code).unwrap();
        assert_eq!(
            voix.recette.lignes(),
            [
                "hauteur h=-7",
                "double f=0.5 h=-5 t=0 r=0",
                "sature f=0.3 t=9000",
                "salle f=0.2",
                "f-feu f=0.3"
            ]
        );
        assert_eq!(voix.recette.gain, -2.0);
    }

    #[test]
    fn un_code_faux_ou_incomplet_est_refuse() {
        let bon = code(&json!({ "nom": "Ogre", "r": { "n": [{ "m": "ogre" }] } }));
        for faux in [
            "",
            "RVX2-",
            "RVX2-AAAA",
            "RVX2-é",
            "RVX3-AAAA",
            &bon[..bon.len() / 2],
            &bon.replace("RVX2-", "RVX2-="),
            &bon.to_lowercase(),
        ] {
            assert_eq!(depuis_code(faux), None, "{faux}");
        }
    }

    #[test]
    fn un_octet_change_ne_fait_jamais_planter() {
        let bon =
            code(&json!({ "nom": "Ogre", "r": { "n": [{ "m": "ogre", "v": { "h": "3" } }] } }));
        for place in PREFIXE.len()..bon.len() {
            for lettre in ["A", "_", "9"] {
                let mut abime = bon.clone();
                abime.replace_range(place..=place, lettre);
                if let Some(voix) = depuis_code(&abime) {
                    assert!(voix.recette.gain.abs() <= 24.0);
                }
            }
        }
    }

    #[test]
    fn une_bombe_de_compression_est_arretee() {
        let mut json = br#"{"nom":""#.to_vec();
        json.resize(50_000_000, b'a');
        json.extend(br#"","r":{"n":[{"m":"ogre"}]}}"#);
        let bombe = emballer(PREFIXE, &json);
        assert!(bombe.len() < 100_000, "{} caractères", bombe.len());
        assert_eq!(depuis_code(&bombe), None);
        assert_eq!(
            depuis_code(&format!("RVX2-{}", "A".repeat(10_000_000))),
            None
        );
    }

    #[test]
    fn un_code_piege_est_ramene_dans_ses_bornes() {
        let effets = vec![
            json!({ "m": "ogre", "vol": 1e30, "mix": -1e30, "v": { "h": "1e30", "t": "NaN" } });
            500
        ];
        let voix = depuis_code(&code(&json!({
            "id": "narrateur",
            "nom": "Tr\u{202e}oll\n\0".repeat(50),
            "icone": "../../secret",
            "cat": "Sorciers",
            "r": { "gain": -1e30, "n": effets },
        })))
        .unwrap();
        assert_eq!(voix.recette.noeuds.len(), MAX_NOEUDS);
        assert_eq!(voix.recette.gain, -24.0);
        let ogre = voix.recette.noeuds[0];
        assert_eq!(
            (ogre.volume, ogre.dosage, ogre.valeurs[0]),
            (24.0, 0.0, 24.0)
        );
        assert!(voix.nom.starts_with("TrollTroll") && voix.nom.chars().count() <= 32);
        assert_eq!(voix.icone, "magic-swirl");
        assert_eq!(voix.categorie, MES_VOIX);
    }
}
