//! Réglages des versions 0.1 et 0.2, quand l'ordre des effets était fixe. Ne sert plus qu'à
//! relire les voix enregistrées et les codes de ce temps-là : les noms des champs sont ceux des
//! fichiers, ils ne changent plus.
use crate::noeuds::{MAX_NOEUDS, Noeud, Recette, modele};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Ambiance {
    #[default]
    Aucune,
    Vent,
    Feu,
    Pluie,
    Grotte,
    Magie,
    Radio,
    Outretombe,
}

/// Une voix ajoutée par-dessus la principale (démon, chœur...).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Couche {
    pub hauteur: f32,
    pub timbre: f32,
    pub volume: f32,
    pub retard_ms: f32,
}

impl Default for Couche {
    fn default() -> Self {
        Self {
            hauteur: 0.0,
            timbre: 0.0,
            volume: 0.5,
            retard_ms: 0.0,
        }
    }
}

/// Nombre de voix superposées dans ces versions.
const MAX_COUCHES: usize = 4;

/// Tous les réglages d'une voix. Un effet à zéro était éteint.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// Demi-tons.
    pub hauteur: f32,
    /// Demi-tons.
    pub timbre: f32,
    pub monotone: f32,
    /// Hertz.
    pub note: f32,
    /// Demi-tons.
    pub vibrato: f32,
    pub vibrato_hz: f32,
    pub souffle: f32,
    pub rauque: f32,
    pub couches: Vec<Couche>,
    /// Modulation en anneau.
    pub anneau: f32,
    pub anneau_hz: f32,
    pub saturation: f32,
    pub ecrasement: f32,
    /// Hertz.
    pub coupe_bas: f32,
    /// Hertz.
    pub coupe_haut: f32,
    /// Décibels, comme `mediums`, `aigus` et `gain`.
    pub graves: f32,
    pub mediums: f32,
    pub aigus: f32,
    pub choeur: f32,
    pub tremolo: f32,
    pub tremolo_hz: f32,
    pub echo: f32,
    pub echo_ms: f32,
    pub echo_retour: f32,
    pub reverb: f32,
    pub reverb_taille: f32,
    pub ambiance: Ambiance,
    pub ambiance_volume: f32,
    pub gain: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            hauteur: 0.0,
            timbre: 0.0,
            monotone: 0.0,
            note: 110.0,
            vibrato: 0.0,
            vibrato_hz: 5.0,
            souffle: 0.0,
            rauque: 0.0,
            couches: vec![],
            anneau: 0.0,
            anneau_hz: 60.0,
            saturation: 0.0,
            ecrasement: 0.0,
            coupe_bas: 20.0,
            coupe_haut: 20000.0,
            graves: 0.0,
            mediums: 0.0,
            aigus: 0.0,
            choeur: 0.0,
            tremolo: 0.0,
            tremolo_hz: 5.0,
            echo: 0.0,
            echo_ms: 250.0,
            echo_retour: 0.35,
            reverb: 0.0,
            reverb_taille: 0.5,
            ambiance: Ambiance::Aucune,
            ambiance_volume: 0.3,
            gain: 0.0,
        }
    }
}

fn borner(valeur: &mut f32, min: f32, max: f32, defaut: f32) {
    *valeur = if valeur.is_finite() {
        valeur.clamp(min, max)
    } else {
        defaut
    }
}

impl Params {
    /// Ramène tout dans des bornes sûres : un code partagé peut contenir n'importe quoi.
    #[must_use]
    pub fn assainir(mut self) -> Self {
        borner(&mut self.hauteur, -24.0, 24.0, 0.0);
        borner(&mut self.timbre, -12.0, 12.0, 0.0);
        borner(&mut self.monotone, 0.0, 1.0, 0.0);
        borner(&mut self.note, 50.0, 500.0, 110.0);
        borner(&mut self.vibrato, 0.0, 4.0, 0.0);
        borner(&mut self.vibrato_hz, 0.1, 14.0, 5.0);
        borner(&mut self.souffle, 0.0, 1.0, 0.0);
        borner(&mut self.rauque, 0.0, 1.0, 0.0);
        self.couches.truncate(MAX_COUCHES);
        for couche in &mut self.couches {
            borner(&mut couche.hauteur, -24.0, 24.0, 0.0);
            borner(&mut couche.timbre, -12.0, 12.0, 0.0);
            borner(&mut couche.volume, 0.0, 1.0, 0.5);
            borner(&mut couche.retard_ms, 0.0, 150.0, 0.0);
        }
        borner(&mut self.anneau, 0.0, 1.0, 0.0);
        borner(&mut self.anneau_hz, 5.0, 1500.0, 60.0);
        borner(&mut self.saturation, 0.0, 1.0, 0.0);
        borner(&mut self.ecrasement, 0.0, 1.0, 0.0);
        borner(&mut self.coupe_bas, 20.0, 2000.0, 20.0);
        borner(&mut self.coupe_haut, 300.0, 20000.0, 20000.0);
        for tonalite in [&mut self.graves, &mut self.mediums, &mut self.aigus] {
            borner(tonalite, -18.0, 18.0, 0.0);
        }
        borner(&mut self.choeur, 0.0, 1.0, 0.0);
        borner(&mut self.tremolo, 0.0, 1.0, 0.0);
        borner(&mut self.tremolo_hz, 0.1, 40.0, 5.0);
        borner(&mut self.echo, 0.0, 1.0, 0.0);
        borner(&mut self.echo_ms, 20.0, 1000.0, 250.0);
        borner(&mut self.echo_retour, 0.0, 0.85, 0.35);
        borner(&mut self.reverb, 0.0, 1.0, 0.0);
        borner(&mut self.reverb_taille, 0.0, 1.0, 0.5);
        borner(&mut self.ambiance_volume, 0.0, 1.0, 0.3);
        borner(&mut self.gain, -24.0, 24.0, 0.0);
        self
    }
}

impl Ambiance {
    /// La pastille qui joue la même ambiance aujourd'hui.
    fn pastille(self) -> Option<&'static str> {
        match self {
            Self::Aucune => None,
            Self::Vent => Some("f-vent"),
            Self::Feu => Some("f-feu"),
            Self::Pluie => Some("f-pluie"),
            Self::Grotte => Some("f-grotte"),
            Self::Magie => Some("f-magie"),
            Self::Radio => Some("f-radio"),
            Self::Outretombe => Some("f-tombe"),
        }
    }
}

impl Recette {
    /// Reprend une voix faite avec les versions 0.1 et 0.2, dont l'ordre des effets était fixe.
    #[must_use]
    pub fn ancienne(params: &Params) -> Self {
        let p = params.clone().assainir();
        let mut noeuds = effets_de_gorge(&p);
        noeuds.extend(effets_du_son(&p));
        noeuds.truncate(MAX_NOEUDS);
        Self {
            noeuds,
            gain: p.gain,
        }
    }
}

fn effets_de_gorge(p: &Params) -> Vec<Noeud> {
    let mut noeuds: Vec<Noeud> = [
        (p.hauteur != 0.0 || p.timbre != 0.0)
            .then(|| noeud("hauteur", &[("h", p.hauteur), ("t", p.timbre)])),
        (p.vibrato > 0.0).then(|| noeud("tremble", &[("f", p.vibrato), ("v", p.vibrato_hz)])),
        (p.rauque > 0.0).then(|| noeud("rauque", &[("f", p.rauque)])),
        (p.souffle > 0.0).then(|| noeud("souffle", &[("f", p.souffle)])),
        (p.monotone > 0.0).then(|| noeud("note", &[("f", p.monotone), ("n", p.note)])),
    ]
    .into_iter()
    .flatten()
    .collect();
    // Une couche se réglait par rapport au micro, un double se règle par rapport à la voix.
    noeuds.extend(p.couches.iter().map(|couche| {
        noeud(
            "double",
            &[
                ("f", couche.volume),
                ("h", couche.hauteur - p.hauteur),
                ("t", couche.timbre - p.timbre),
                ("r", couche.retard_ms),
            ],
        )
    }));
    noeuds
}

fn effets_du_son(p: &Params) -> impl Iterator<Item = Noeud> {
    [
        (p.anneau > 0.0).then(|| noeud("metal", &[("f", p.anneau), ("n", p.anneau_hz)])),
        (p.saturation > 0.0).then(|| noeud("sature", &[("f", p.saturation), ("t", 9000.0)])),
        (p.ecrasement > 0.0).then(|| noeud("abime", &[("f", p.ecrasement)])),
        (p.coupe_bas > 21.0 || p.coupe_haut < 19000.0)
            .then(|| noeud("filtre", &[("h", p.coupe_haut), ("b", p.coupe_bas)])),
        (p.graves != 0.0 || p.mediums != 0.0 || p.aigus != 0.0)
            .then(|| noeud("egal", &[("g", p.graves), ("m", p.mediums), ("a", p.aigus)])),
        (p.choeur > 0.0).then(|| noeud("choeur", &[("f", p.choeur)])),
        (p.tremolo > 0.0).then(|| noeud("battement", &[("f", p.tremolo), ("v", p.tremolo_hz)])),
        (p.echo > 0.0).then(|| {
            noeud(
                "echo",
                &[("f", p.echo), ("d", p.echo_ms), ("r", p.echo_retour)],
            )
        }),
        (p.reverb > 0.0).then(|| noeud("salle", &[("f", p.reverb), ("t", p.reverb_taille)])),
        p.ambiance
            .pastille()
            .map(|pastille| noeud(pastille, &[("f", p.ambiance_volume)])),
    ]
    .into_iter()
    .flatten()
}

/// Les noms écrits ici sont vérifiés par un test qui allume tous les effets à la fois.
fn noeud(pastille: &str, valeurs: &[(&str, f32)]) -> Noeud {
    let mut noeud = Noeud::de(modele(pastille).expect("pastille connue"));
    for (cle, valeur) in valeurs {
        let (place, reglage) = noeud.modele.genre.reglage(cle).expect("réglage connu");
        noeud.valeurs[place] = valeur.clamp(reglage.min, reglage.max);
    }
    noeud
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(recette: &Recette) -> Vec<&str> {
        recette.noeuds.iter().map(|n| n.modele.id).collect()
    }

    fn tout_allume() -> Params {
        Params {
            hauteur: -5.0,
            timbre: -2.0,
            monotone: 0.5,
            vibrato: 1.0,
            souffle: 0.2,
            rauque: 0.3,
            anneau: 0.1,
            saturation: 0.4,
            ecrasement: 0.1,
            coupe_bas: 100.0,
            graves: 3.0,
            choeur: 0.5,
            tremolo: 0.2,
            echo: 0.3,
            reverb: 0.4,
            ambiance: Ambiance::Vent,
            gain: -3.0,
            ..Params::default()
        }
    }

    #[test]
    fn une_ancienne_voix_garde_l_ordre_de_ses_effets() {
        let recette = Recette::ancienne(&tout_allume());
        assert_eq!(
            ids(&recette),
            [
                "hauteur",
                "tremble",
                "rauque",
                "souffle",
                "note",
                "metal",
                "sature",
                "abime",
                "filtre",
                "egal",
                "choeur",
                "battement",
                "echo",
                "salle",
                "f-vent"
            ]
        );
        assert_eq!(recette.gain, -3.0);
        assert_eq!(recette.noeuds[0].valeurs[..2], [-5.0, -2.0]);
    }

    #[test]
    fn une_voix_neutre_n_a_aucun_effet() {
        assert_eq!(Recette::ancienne(&Params::default()), Recette::default());
    }

    #[test]
    fn les_couches_deviennent_des_doubles_relatifs_a_la_voix() {
        let couche = Couche {
            hauteur: -12.0,
            timbre: 1.0,
            volume: 0.8,
            retard_ms: 20.0,
        };
        let params = Params {
            hauteur: -5.0,
            couches: vec![couche; 50],
            ..Params::default()
        };
        let recette = Recette::ancienne(&params);
        assert_eq!(
            ids(&recette),
            ["hauteur", "double", "double", "double", "double"]
        );
        assert_eq!(recette.noeuds[1].valeurs[..4], [0.8, -7.0, 1.0, 20.0]);
    }

    #[test]
    fn chaque_ambiance_a_sa_pastille() {
        for (nom, pastille) in [
            ("Vent", "f-vent"),
            ("Feu", "f-feu"),
            ("Pluie", "f-pluie"),
            ("Grotte", "f-grotte"),
            ("Magie", "f-magie"),
            ("Radio", "f-radio"),
            ("Outretombe", "f-tombe"),
        ] {
            let params = serde_json::from_str(&format!(r#"{{"ambiance":"{nom}"}}"#)).unwrap();
            assert_eq!(ids(&Recette::ancienne(&params)), [pastille]);
        }
    }

    #[test]
    fn des_valeurs_folles_donnent_une_chaine_saine() {
        for folle in [f32::NAN, f32::INFINITY, -1e30, 1e30] {
            let params = Params {
                hauteur: folle,
                note: folle,
                echo_ms: folle,
                gain: folle,
                couches: vec![
                    Couche {
                        hauteur: folle,
                        timbre: folle,
                        volume: folle,
                        retard_ms: folle,
                    };
                    4
                ],
                ..tout_allume()
            };
            let recette = Recette::ancienne(&params);
            assert!(recette.noeuds.len() <= MAX_NOEUDS && recette.gain.abs() <= 24.0);
            for noeud in &recette.noeuds {
                for (reglage, valeur) in noeud.modele.genre.reglages().iter().zip(noeud.valeurs) {
                    assert!(reglage.accepte(valeur), "{noeud:?}");
                }
            }
        }
    }
}
