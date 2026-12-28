//! Une voix dans un fichier : `voix/` (livrées) et `communaute/` (proposées par les joueurs).
use super::{Categorie, DESCRIPTION_MAX, NOM_MAX, Voix, icone_existe, ligne, nettoyer, slug};
use crate::{
    noeuds::{ErreurChaine, VOLUME_MAX, VOLUME_MIN, ecrite, ecrite_stricte},
    unites::Decibels,
};
use serde::{Deserialize, Serialize};

/// Le catalogue est téléchargé : on n'en lit jamais plus que cela.
const CATALOGUE_MAX: usize = 2000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fiche {
    /// Seulement dans le catalogue ; ailleurs, c'est le nom du fichier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub nom: String,
    pub categorie: Categorie,
    pub description: String,
    pub icone: String,
    pub auteur: String,
    /// Correction de volume, mesurée par `runavox-outils --niveaux`.
    #[serde(default)]
    pub volume: Decibels,
    /// Une ligne par effet, voir [`ecrite`].
    pub effets: Vec<String>,
}

impl Fiche {
    /// Lit un fichier de voix.
    ///
    /// # Errors
    /// Quand le fichier n'est pas du JSON, qu'il manque un champ ou qu'il y en a un de trop.
    pub fn lire(json: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(json).map_err(|erreur| format!("fiche illisible : {erreur}"))
    }

    /// La fiche telle qu'elle s'écrit dans un fichier.
    ///
    /// # Errors
    /// En théorie seulement : une fiche ne contient que du texte et des nombres.
    pub fn ecrire(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map(|json| json + "\n")
            .map_err(|erreur| format!("fiche impossible à écrire : {erreur}"))
    }

    /// # Errors
    /// Quand la chaîne d'effets est fausse.
    pub fn vers_voix(&self, id: &str) -> Result<Voix, ErreurChaine> {
        let mut recette = ecrite(&self.effets.join(" | "))?;
        recette.gain = self.volume.borner(VOLUME_MIN, VOLUME_MAX).0;
        let mut voix = nettoyer(Voix {
            id: id.into(),
            nom: self.nom.clone(),
            description: self.description.clone(),
            icone: self.icone.clone(),
            auteur: self.auteur.clone(),
            recette,
            ..Voix::default()
        });
        voix.categorie = self.categorie;
        Ok(voix)
    }

    #[must_use]
    pub fn de(voix: &Voix, categorie: Categorie) -> Self {
        Self {
            id: String::new(),
            nom: voix.nom.clone(),
            categorie,
            description: voix.description.clone(),
            icone: voix.icone.clone(),
            auteur: voix.auteur.clone(),
            volume: Decibels(voix.recette.gain).arrondi(),
            effets: voix.recette.lignes(),
        }
    }

    /// Tout ce qu'il faut corriger avant de publier cette fiche. Vide si elle est bonne.
    #[must_use]
    pub fn defauts(&self) -> Vec<String> {
        let mut defauts = Vec::new();
        if !self.id.is_empty() {
            defauts.push("« id » est à enlever : c'est le nom du fichier qui compte".into());
        }
        for (champ, texte) in [("nom", &self.nom), ("auteur", &self.auteur)] {
            if texte.trim().is_empty() {
                defauts.push(format!("« {champ} » est vide"));
            }
        }
        for (champ, texte, max) in [
            ("nom", &self.nom, NOM_MAX),
            ("auteur", &self.auteur, NOM_MAX),
            ("description", &self.description, DESCRIPTION_MAX),
        ] {
            if ligne(texte, max) != *texte {
                defauts.push(format!(
                    "« {champ} » doit tenir sur une ligne de {max} caractères au plus, sans \
                     espace au bord ni caractère invisible"
                ));
            }
        }
        if !icone_existe(&self.icone) {
            defauts.push(format!(
                "icône inconnue : « {} » (voir assets/icones)",
                self.icone
            ));
        }
        if self.volume.borner(VOLUME_MIN, VOLUME_MAX) != self.volume {
            defauts.push(format!(
                "le volume doit être entre {} et {} dB",
                VOLUME_MIN.0, VOLUME_MAX.0
            ));
        }
        match ecrite_stricte(&self.effets.join(" | ")) {
            Err(erreur) => defauts.push(erreur.to_string()),
            Ok(recette) if recette.noeuds.is_empty() => {
                defauts.push("cette voix n'a aucun effet".into());
            }
            Ok(recette) if recette.noeuds.len() != self.effets.len() => {
                defauts.push("il faut une ligne par effet, sans ligne vide ni « | »".into());
            }
            Ok(_) => {}
        }
        defauts
    }
}

include!(concat!(env!("OUT_DIR"), "/fiches.rs"));

/// Les voix livrées, rangées par catégorie puis par nom.
///
/// # Panics
/// Si une fiche livrée est fausse, ce qu'un test interdit de publier.
#[must_use]
pub fn livrees() -> Vec<Voix> {
    let mut voix: Vec<Voix> = FICHES
        .iter()
        .map(|(id, json)| {
            Fiche::lire(json.as_bytes())
                .and_then(|fiche| fiche.vers_voix(id).map_err(|e| e.to_string()))
                .unwrap_or_else(|erreur| panic!("voix/{id}.json : {erreur}"))
        })
        .collect();
    voix.sort_by(|a, b| (a.categorie, &a.nom).cmp(&(b.categorie, &b.nom)));
    voix
}

/// Lit le catalogue de la communauté. Une voix illisible est ignorée, les autres restent.
#[must_use]
pub fn catalogue(json: &[u8]) -> Vec<Voix> {
    let entrees: Vec<serde_json::Value> = serde_json::from_slice(json).unwrap_or_default();
    entrees
        .into_iter()
        .take(CATALOGUE_MAX)
        .filter_map(voix_du_catalogue)
        .collect()
}

fn voix_du_catalogue(entree: serde_json::Value) -> Option<Voix> {
    let fiche: Fiche = serde_json::from_value(entree).ok()?;
    let id = slug(&fiche.id);
    if id.is_empty() {
        return None;
    }
    // Le préfixe évite de confondre une voix proposée avec une voix livrée du même nom.
    let mut voix = fiche.vers_voix(&format!("c-{id}")).ok()?;
    voix.categorie = Categorie::Communaute;
    Some(voix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voix::{depuis_code, vers_code};
    use serde_json::json;

    fn fiche(id: &str) -> serde_json::Value {
        json!({ "id": id, "nom": "Ogre", "categorie": "Créatures", "description": "Il a faim",
                "icone": "ogre", "auteur": "quelquun", "volume": -2.5, "effets": ["geant h=-6"] })
    }

    #[test]
    fn chaque_voix_livree_est_bonne_a_publier() {
        assert!(FICHES.len() >= 50, "{} voix", FICHES.len());
        for (id, json) in FICHES {
            let fiche = Fiche::lire(json.as_bytes()).unwrap_or_else(|e| panic!("{id} : {e}"));
            assert_eq!(fiche.defauts(), [""; 0], "{id}");
            assert_eq!(slug(id), *id);
        }
    }

    #[test]
    fn chaque_voix_livree_fait_l_aller_retour() {
        for (id, json) in FICHES {
            let fiche = Fiche::lire(json.as_bytes()).unwrap();
            assert_eq!(fiche.ecrire().unwrap(), *json, "{id} : fichier");

            let voix = fiche.vers_voix(id).unwrap();
            let refaite = Fiche::de(&voix, fiche.categorie);
            assert_eq!(refaite.vers_voix(id).unwrap(), voix, "{id} : fiche");

            let recue = depuis_code(&vers_code(&voix)).unwrap();
            assert_eq!(
                (&recue.nom, &recue.icone, &recue.recette),
                (&voix.nom, &voix.icone, &voix.recette),
                "{id} : code"
            );

            let gardee: Voix =
                serde_json::from_str(&serde_json::to_string(&voix).unwrap()).unwrap();
            assert_eq!(gardee.recette, voix.recette, "{id} : réglages");
            assert_eq!(gardee.id, voix.id);
        }
    }

    #[test]
    fn les_voix_livrees_sont_rangees_et_uniques() {
        let voix = livrees();
        assert!(voix.is_sorted_by_key(|v| v.categorie));
        for (rang, v) in voix.iter().enumerate() {
            assert!(
                voix[..rang].iter().all(|autre| autre.nom != v.nom),
                "{} en double",
                v.nom
            );
        }
        for categorie in Categorie::DES_FICHES {
            assert!(voix.iter().any(|v| v.categorie == categorie), "{categorie}");
        }
    }

    #[test]
    fn une_voix_cassee_n_emporte_pas_le_catalogue() {
        let mut inconnu = fiche("inconnu");
        inconnu["effets"] = json!(["effet-du-futur"]);
        let mut volume = fiche("volume");
        volume["volume"] = json!("fort");
        let mut trop_longue = fiche("trop-longue");
        trop_longue["effets"] = json!(vec!["cathedrale"; 10_000]);
        let catalogue = json!([
            fiche("ogre"),
            inconnu,
            volume,
            trop_longue,
            null,
            "texte",
            fiche("../.."),
            fiche("troll")
        ]);
        let voix = super::catalogue(&serde_json::to_vec(&catalogue).unwrap());
        let ids: Vec<&str> = voix.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(ids, ["c-ogre", "c-troll"]);
        assert_eq!(voix[0].categorie, Categorie::Communaute);
        assert_eq!(voix[0].recette.gain, -2.5);
    }

    #[test]
    fn un_catalogue_illisible_est_vide() {
        for json in ["", "{}", "[", "null", "pas du json"] {
            assert!(super::catalogue(json.as_bytes()).is_empty(), "{json}");
        }
    }

    #[test]
    fn les_defauts_d_une_fiche_sont_tous_dits() {
        let bonne: Fiche = serde_json::from_value(fiche("")).unwrap();
        assert_eq!(bonne.defauts(), [""; 0]);
        let mauvaise = Fiche {
            id: "ogre".into(),
            nom: "Ogre\nméchant".into(),
            description: "x".repeat(DESCRIPTION_MAX + 1),
            icone: "../secret".into(),
            auteur: String::new(),
            volume: Decibels(99.0),
            effets: vec!["geant h=-99".into()],
            ..bonne.clone()
        };
        assert_eq!(mauvaise.defauts().len(), 7, "{:?}", mauvaise.defauts());
        for effets in [vec![], vec!["geant | cachot".to_owned()]] {
            let fiche = Fiche {
                effets,
                ..bonne.clone()
            };
            assert_eq!(fiche.defauts().len(), 1);
        }
    }

    #[test]
    fn un_champ_oublie_ou_invente_est_refuse() {
        let mut json = fiche("");
        json["couleur"] = json!("rouge");
        assert!(Fiche::lire(json.to_string().as_bytes()).is_err());
        assert!(Fiche::lire(br#"{ "nom": "Ogre" }"#).is_err());
    }
}
