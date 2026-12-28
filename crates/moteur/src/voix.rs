//! Les voix. Celles livrées avec l'appli sont des personnages types, réglés à la main : aucune
//! n'imite un acteur ou une actrice.
use crate::{ancien::Params, noeuds::Recette};
use serde::{Deserialize, Serialize};

mod categorie;
mod code;
mod fiche;
mod texte;

pub use categorie::{CATEGORIES, COMMUNAUTE, Categorie, MES_VOIX};
pub use code::{depuis_code, vers_code};
pub use fiche::{Fiche, catalogue, livrees};
pub use texte::{DESCRIPTION_MAX, NOM_MAX, ligne, slug};

const SANS_NOM: &str = "Sans nom";
const ICONE_PAR_DEFAUT: &str = "magic-swirl";

/// Une voix telle que l'appli s'en sert et la garde dans `reglages.json`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(from = "VoixLue")]
pub struct Voix {
    pub id: String,
    pub nom: String,
    #[serde(rename = "desc")]
    pub description: String,
    #[serde(rename = "cat")]
    pub categorie: Categorie,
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
            nom: SANS_NOM.into(),
            description: String::new(),
            categorie: Categorie::MesVoix,
            icone: ICONE_PAR_DEFAUT.into(),
            auteur: String::new(),
            recette: Recette::default(),
        }
    }
}

/// Ce qu'on accepte de lire, dans `reglages.json` comme dans un code. La catégorie n'en fait pas
/// partie : une voix qu'on garde ou qu'on reçoit va toujours dans « Mes voix ».
#[derive(Default, Deserialize)]
#[serde(default)]
struct VoixLue {
    id: String,
    nom: String,
    #[serde(rename = "desc")]
    description: String,
    icone: String,
    auteur: String,
    #[serde(rename = "r")]
    recette: Option<Recette>,
    /// Réglages des versions 0.1 et 0.2.
    #[serde(rename = "p")]
    ancienne: Option<Params>,
}

impl From<VoixLue> for Voix {
    fn from(lue: VoixLue) -> Self {
        let recette = lue
            .recette
            .or_else(|| lue.ancienne.as_ref().map(Recette::ancienne));
        nettoyer(Self {
            id: lue.id,
            nom: lue.nom,
            description: lue.description,
            categorie: Categorie::MesVoix,
            icone: lue.icone,
            auteur: lue.auteur,
            recette: recette.unwrap_or_default(),
        })
    }
}

/// Rend présentable une voix venue d'ailleurs, et la range dans « Mes voix ».
#[must_use]
pub fn nettoyer(voix: Voix) -> Voix {
    let nom = ligne(&voix.nom, NOM_MAX);
    Voix {
        nom: if nom.is_empty() { SANS_NOM.into() } else { nom },
        description: ligne(&voix.description, DESCRIPTION_MAX),
        auteur: ligne(&voix.auteur, NOM_MAX),
        icone: if icone_existe(&voix.icone) {
            voix.icone
        } else {
            ICONE_PAR_DEFAUT.into()
        },
        categorie: Categorie::MesVoix,
        ..voix
    }
}

include!(concat!(env!("OUT_DIR"), "/icones.rs"));

/// Vrai si l'icône est dans `assets/icones`.
#[must_use]
pub fn icone_existe(nom: &str) -> bool {
    ICONES.contains(&nom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Le format de `reglages.json`, écrit en dur : ce test casse si on le change.
    #[test]
    fn le_format_des_reglages_ne_bouge_pas() {
        let json = json!({ "id": "v1", "nom": "Ogre", "desc": "Il a faim", "cat": "Mes voix",
            "icone": "ogre", "auteur": "quelquun", "r": { "n": [{ "m": "ogre" }] } });
        let voix: Voix = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(&voix).unwrap(), json);
    }

    #[test]
    fn une_voix_de_la_version_0_2_se_relit() {
        let json = json!({ "id": "v1", "nom": "Grave", "cat": "Mes voix", "icone": "anvil",
            "p": { "hauteur": -4.0, "timbre": -1.5, "echo": 0.2 } });
        let voix: Voix = serde_json::from_value(json).unwrap();
        assert_eq!(
            voix.recette.lignes(),
            ["hauteur h=-4 t=-1.5", "echo f=0.2 d=250"]
        );
    }

    #[test]
    fn une_voix_vide_reste_utilisable() {
        let voix: Voix = serde_json::from_str("{}").unwrap();
        assert_eq!(voix, Voix::default());
        assert!(icone_existe(ICONE_PAR_DEFAUT));
    }
}
