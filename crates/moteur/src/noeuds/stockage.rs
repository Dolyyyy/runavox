//! La forme écrite d'une chaîne dans `reglages.json` et dans les codes de partage. Les noms
//! courts sont ceux des versions déjà sorties : les changer rendrait illisibles les voix de tous.
use super::{MAX_NOEUDS, Noeud, Recette, borner_volume, modele};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, ops::Not};

#[derive(Serialize, Deserialize)]
pub(super) struct RecetteEcrite {
    #[serde(default, rename = "n")]
    noeuds: Vec<NoeudEcrit>,
    #[serde(default, skip_serializing_if = "est_zero")]
    gain: f32,
}

/// Seulement ce qui change par rapport à la pastille d'origine.
#[derive(Serialize, Deserialize)]
struct NoeudEcrit {
    #[serde(rename = "m")]
    modele: String,
    #[serde(default, rename = "off", skip_serializing_if = "Not::not")]
    coupe: bool,
    #[serde(default, rename = "mix", skip_serializing_if = "Option::is_none")]
    dosage: Option<f32>,
    #[serde(default, rename = "vol", skip_serializing_if = "est_zero")]
    volume: f32,
    #[serde(default, rename = "v", skip_serializing_if = "BTreeMap::is_empty")]
    valeurs: BTreeMap<String, String>,
}

fn est_zero(valeur: &f32) -> bool {
    *valeur == 0.0
}

impl From<RecetteEcrite> for Recette {
    /// Tout est ramené dans des bornes sûres : un code reçu peut contenir n'importe quoi. Un effet
    /// ou un réglage inconnu est ignoré, il vient sans doute d'une version plus récente.
    fn from(ecrite: RecetteEcrite) -> Self {
        Self {
            noeuds: ecrite
                .noeuds
                .into_iter()
                .filter_map(NoeudEcrit::lire)
                .take(MAX_NOEUDS)
                .collect(),
            gain: borner_volume(ecrite.gain),
        }
    }
}

impl From<Recette> for RecetteEcrite {
    fn from(recette: Recette) -> Self {
        Self {
            noeuds: recette.noeuds.iter().map(NoeudEcrit::de).collect(),
            gain: recette.gain,
        }
    }
}

impl NoeudEcrit {
    fn lire(self) -> Option<Noeud> {
        let modele = modele(&self.modele)?;
        let mut noeud = Noeud::de(modele);
        noeud.actif = !self.coupe;
        noeud.volume = borner_volume(self.volume);
        if let Some(dosage) = self.dosage.filter(|dosage| dosage.is_finite()) {
            noeud.dosage = dosage.clamp(0.0, 1.0);
        }
        for (cle, texte) in self.valeurs {
            if let Some((place, reglage)) = modele.genre.reglage(&cle)
                && let Some(valeur) = reglage.lire(&texte)
            {
                noeud.valeurs[place] = valeur;
            }
        }
        Some(noeud)
    }

    fn de(noeud: &Noeud) -> Self {
        Self {
            modele: noeud.modele.id.into(),
            coupe: !noeud.actif,
            dosage: (noeud.dosage != noeud.modele.dosage).then_some(noeud.dosage),
            volume: noeud.volume,
            valeurs: noeud
                .reglages_changes()
                .map(|(reglage, valeur)| (reglage.cle.into(), reglage.coder(valeur)))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noeuds::{MODELES, VOLUME_MAX, ecrite};
    use serde_json::json;

    fn lire(json: serde_json::Value) -> Recette {
        serde_json::from_value(json).unwrap()
    }

    /// Le format des versions déjà sorties, écrit en dur : ce test casse si on le change.
    #[test]
    fn le_format_ne_bouge_pas() {
        let mut recette =
            ecrite("geant h=-6.5 | b-loup s=Bête mix=0.5 | f-magie coupe vol=-3").unwrap();
        recette.gain = 1.5;
        let attendu = json!({
            "n": [
                { "m": "geant", "v": { "h": "-6.5" } },
                { "m": "b-loup", "mix": 0.5, "v": { "s": "Bête" } },
                { "m": "f-magie", "off": true, "vol": -3.0 },
            ],
            "gain": 1.5,
        });
        assert_eq!(serde_json::to_value(&recette).unwrap(), attendu);
        assert_eq!(lire(attendu), recette);
        assert_eq!(
            serde_json::to_string(&ecrite("cachot").unwrap()).unwrap(),
            r#"{"n":[{"m":"cachot"}]}"#
        );
    }

    #[test]
    fn chaque_pastille_garde_toute_sa_precision() {
        for modele in MODELES.iter() {
            let mut noeud = Noeud::de(modele);
            noeud.dosage = 1.0 / 3.0;
            noeud.volume = -1.0 / 7.0;
            for (place, reglage) in modele.genre.reglages().iter().enumerate() {
                noeud.valeurs[place] = reglage.valeur(0.123_456_79);
            }
            let recette = Recette {
                noeuds: vec![noeud],
                gain: 0.1,
            };
            let json = serde_json::to_string(&recette).unwrap();
            assert_eq!(
                serde_json::from_str::<Recette>(&json).unwrap(),
                recette,
                "{json}"
            );
        }
    }

    #[test]
    fn des_valeurs_folles_sont_ramenees_dans_leurs_bornes() {
        let recette = lire(json!({
            "gain": 1e30,
            "n": [{ "m": "geant", "mix": -5, "vol": 1e300,
                    "v": { "h": "-1e30", "t": "NaN", "e": "inf", "zzz": "1" } }],
        }));
        let geant = recette.noeuds[0];
        assert_eq!(recette.gain, VOLUME_MAX.0);
        assert_eq!((geant.dosage, geant.volume), (0.0, 0.0));
        assert_eq!(geant.valeurs[0], -24.0);
        assert_eq!(
            geant.valeurs[1..],
            geant.modele.valeurs[1..],
            "ce qui n'est pas un nombre est ignoré"
        );
    }

    #[test]
    fn dix_mille_effets_deviennent_seize() {
        let noeuds = vec![json!({ "m": "cathedrale" }); 10_000];
        assert_eq!(lire(json!({ "n": noeuds })).noeuds.len(), MAX_NOEUDS);
    }

    #[test]
    fn un_effet_inconnu_ne_fait_pas_perdre_les_autres() {
        let recette = lire(json!({ "n": [{ "m": "effet-du-futur" }, { "m": "cachot" }] }));
        assert_eq!(recette.lignes(), ["cachot"]);
    }
}
