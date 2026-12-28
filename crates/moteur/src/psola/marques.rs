//! Repères posés sur la voix, un par période, calés les uns sur les autres.
use super::{
    anneau::Anneau,
    grain::Source,
    hauteur::{Detecteur, PERIODE_MAX, PERIODE_MIN, Voisement},
};
use crate::psola::sommet_parabole;
use std::collections::VecDeque;

/// Écart entre deux repères quand la voix n'a pas de hauteur : 5 ms.
pub(super) const PERIODE_SOURDE: f32 = 240.0;
const MAX_MARQUES: usize = 160;
/// Part du chemin faite à chaque période pour revenir sur le battement de la gorge.
const RAPPEL: f64 = 0.3;
/// Ressemblance des aigus d'une période à l'autre : du souffle en dessous, de la voix au-dessus.
const AIGUS_CHANTANTS: (f32, f32) = (0.3, 0.7);

/// Repère d'une période.
#[derive(Clone, Copy, Debug)]
pub(super) struct Marque {
    pub position: f64,
    pub periode: f32,
    pub voisee: bool,
    /// Chemin fait en tout par les repères pour rester sur les battements de la gorge, en
    /// échantillons. Il ne doit pas s'entendre dans la note.
    pub glissement: f64,
    /// Part des aigus qui ont une note, de 0 à 1.
    pub chantant: f32,
}

pub(super) struct Marques(VecDeque<Marque>);

impl Marques {
    pub fn new() -> Self {
        let mut marques = VecDeque::with_capacity(MAX_MARQUES + 1);
        marques.push_back(Marque {
            position: 0.0,
            periode: PERIODE_SOURDE,
            voisee: false,
            glissement: 0.0,
            chantant: 0.0,
        });
        Self(marques)
    }

    /// Repère le plus proche d'une position, et son voisin de l'autre côté avec sa part, de 0 à une
    /// demie, quand les deux appartiennent à la même voyelle.
    pub fn autour(&self, position: f64) -> (Marque, Option<(Marque, f32)>) {
        let distance = |k: usize| (self.0[k].position - position).abs();
        let mut k = self.0.len() - 1;
        while k > 0 && distance(k - 1) <= distance(k) {
            k -= 1;
        }
        let mut proche = self.0[k];
        // Le grain suivant tombera sur le repère suivant : c'est l'écart jusqu'à lui qui compte. Avec
        // l'écart d'avant, deux grains voisins se croiseraient à côté dès que la note bouge.
        if let Some(suivante) = self.0.get(k + 1).filter(|s| s.voisee && proche.voisee) {
            proche.periode = suivante.periode;
        }
        let voisin = if proche.position > position {
            k.checked_sub(1)
        } else {
            Some(k + 1)
        };
        let voisin = voisin
            .and_then(|k| self.0.get(k))
            .filter(|v| v.voisee && proche.voisee)
            .map(|v| {
                let ecart = (v.position - proche.position).abs().max(1.0);
                let part = ((proche.position - position).abs() / ecart).min(0.5) as f32;
                // Au carré : on ne mélange franchement qu'au milieu, pour garder l'air de la voix,
                // que deux périodes n'ont pas en commun.
                (*v, 2.0 * part * part)
            });
        (proche, voisin)
    }

    /// Pose les repères dont la synthèse aura besoin pour des grains centrés jusqu'à `besoin`. Pas
    /// plus loin : plus on attend, plus la mesure de la hauteur a vu ce qui suit, et moins elle se
    /// trompe aux débuts et aux fins de voyelles.
    pub fn avancer(
        &mut self,
        &Source { voix: son, aigus }: &Source,
        recus: u64,
        besoin: f64,
        detecteur: &Detecteur,
    ) {
        while let Some(&derniere) = self.0.back() {
            let instant = derniere.position + derniere.periode as f64;
            let (periode, voisee) = match detecteur.voisement_a(instant) {
                Voisement::Voise(periode) => (periode, true),
                Voisement::Sourd => (PERIODE_SOURDE, false),
            };
            // Il faut pouvoir lire toute la période autour du repère, qui se décale un peu en se
            // calant.
            let lisible = recus as f64 - 1.25 * periode as f64 - 4.0;
            let limite = lisible.min(besoin + 1.2 * periode as f64);
            let visee = derniere.position + periode as f64;
            if visee > limite {
                break;
            }
            let mut marque = Marque {
                position: visee,
                periode,
                voisee,
                glissement: derniere.glissement,
                chantant: 0.0,
            };
            if voisee && derniere.voisee {
                let position = caler_sur(son, derniere.position, visee, periode);
                let ecart = (position - derniere.position) as f32;
                marque.periode = ecart.clamp(PERIODE_MIN * 0.8, PERIODE_MAX * 1.2);
                let glissement = RAPPEL * vers_le_battement(son, position, marque.periode);
                marque.position = position + glissement;
                marque.glissement += glissement;
                let chantant = part_chantante(aigus, position, marque.periode);
                marque.chantant = 0.5 * (derniere.chantant + chantant);
            } else if voisee {
                // Deux fois : le premier regard peut tomber à cheval sur deux battements.
                for _ in 0..2 {
                    marque.position += vers_le_battement(son, marque.position, periode);
                }
            }
            self.0.push_back(marque);
            if self.0.len() > MAX_MARQUES {
                self.0.pop_front();
            }
        }
    }
}

/// Ressemblance entre deux périodes, de -1 à 1, sur un échantillon sur trois.
fn ressemblance(son: &Anneau, a: i64, b: i64, demi: i64) -> f32 {
    let (mut produit, mut energie_a, mut energie_b) = (0.0f32, 1e-9f32, 1e-9f32);
    for k in (-demi..=demi).step_by(3) {
        let (x, y) = (son.a_ou_zero(a + k), son.a_ou_zero(b + k));
        produit += x * y;
        energie_a += x * x;
        energie_b += y * y;
    }
    produit / (energie_a * energie_b).sqrt()
}

/// Endroit où la voix ressemble le plus à la période d'avant, plus fin que l'échantillon : un
/// repère qui tremble d'un échantillon s'entend comme un grain sur les voyelles tenues.
fn caler_sur(son: &Anneau, precedente: f64, visee: f64, periode: f32) -> f64 {
    let jeu = (periode * 0.18).max(4.0) as i64;
    let demi = (periode * 0.5) as i64;
    let (base, avant) = (visee.round() as i64, precedente.round() as i64);
    let score =
        |d: i64| ressemblance(son, avant, base + d, demi) - 0.1 * (d as f32 / jeu as f32).abs();
    let gros = meilleur((-jeu..=jeu).step_by(2), score);
    let fin = meilleur(gros - 1..=gros + 1, score);
    let sommet = sommet_parabole([score(fin - 1), score(fin), score(fin + 1)]);
    // Ce que l'arrondi du repère d'avant avait laissé de côté.
    let reste = precedente - avant as f64;
    (base + fin) as f64 + sommet as f64 + reste
}

/// Chemin d'un endroit de la voix au battement de la gorge le plus proche, là où la période a le plus
/// d'énergie. Une période découpée entre deux battements en contiendrait deux moitiés : reposées
/// plus loin l'une de l'autre, elles font entendre l'ancienne note sous la nouvelle.
fn vers_le_battement(son: &Anneau, position: f64, periode: f32) -> f64 {
    let demi = (periode * 0.5) as i64;
    let base = position.round() as i64;
    // Sur un cercle d'une période, le centre de gravité de l'énergie donne la place du battement.
    let (pas_sinus, pas_cosinus) = (std::f32::consts::TAU / periode).sin_cos();
    let (mut sinus, mut cosinus) = (std::f32::consts::TAU * -demi as f32 / periode).sin_cos();
    let (mut est, mut nord, mut total) = (0.0f32, 0.0f32, 1e-12f32);
    let mut avant = son.a_ou_zero(base - demi - 1);
    for k in -demi..=demi {
        let x = son.a_ou_zero(base + k);
        // La différence de deux échantillons : le battement est vif, le reste de la période est lent.
        let energie = (x - avant) * (x - avant);
        avant = x;
        est += energie * cosinus;
        nord += energie * sinus;
        total += energie;
        (sinus, cosinus) = (
            sinus * pas_cosinus + cosinus * pas_sinus,
            cosinus * pas_cosinus - sinus * pas_sinus,
        );
    }
    // Une note presque pure n'a pas de battement : rien à chercher.
    let nettete = ((est.hypot(nord) / total - 0.05) * 6.0).clamp(0.0, 1.0);
    f64::from(nord.atan2(est) / std::f32::consts::TAU * periode * nettete)
}

/// Part des aigus qui se répètent d'une période à l'autre : ceux-là sont de la voix, pas du souffle.
fn part_chantante(aigus: &Anneau, position: f64, periode: f32) -> f32 {
    let demi = (periode * 0.5) as i64;
    let ici = position.round() as i64;
    let avant = (position - f64::from(periode)).round() as i64;
    let ressemblance = (-2..=2)
        .map(|d| ressemblance(aigus, avant + d, ici, demi))
        .fold(0.0, f32::max);
    let (souffle, voix) = AIGUS_CHANTANTS;
    ((ressemblance - souffle) / (voix - souffle)).clamp(0.0, 1.0)
}

/// Premier essai au meilleur score.
fn meilleur(essais: impl Iterator<Item = i64>, score: impl Fn(i64) -> f32) -> i64 {
    essais
        .fold((0, f32::MIN), |mieux, d| {
            let s = score(d);
            if s > mieux.1 { (d, s) } else { mieux }
        })
        .0
}
