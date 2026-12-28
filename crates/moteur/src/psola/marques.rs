//! Repères posés sur la voix, un par période, calés les uns sur les autres.
use super::{
    anneau::Anneau,
    hauteur::{Detecteur, PERIODE_MAX, PERIODE_MIN, Voisement},
};
use crate::psola::sommet_parabole;
use std::collections::VecDeque;

/// Écart entre deux repères quand la voix n'a pas de hauteur : 5 ms.
pub(super) const PERIODE_SOURDE: f32 = 240.0;
const MAX_MARQUES: usize = 160;

/// Repère d'une période.
#[derive(Clone, Copy, Debug)]
pub(super) struct Marque {
    pub position: f64,
    pub periode: f32,
    pub voisee: bool,
}

pub(super) struct Marques(VecDeque<Marque>);

impl Marques {
    pub fn new() -> Self {
        let mut marques = VecDeque::with_capacity(MAX_MARQUES + 1);
        marques.push_back(Marque {
            position: 0.0,
            periode: PERIODE_SOURDE,
            voisee: false,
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
        let proche = self.0[k];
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
    pub fn avancer(&mut self, son: &Anneau, recus: u64, besoin: f64, detecteur: &Detecteur) {
        while let Some(&derniere) = self.0.back() {
            let instant = derniere.position + derniere.periode as f64;
            let (periode, voisee) = match detecteur.voisement_a(instant) {
                Voisement::Voise(periode) => (periode, true),
                Voisement::Sourd => (PERIODE_SOURDE, false),
            };
            // Il faut pouvoir lire toute la période autour du repère, qui se décale un peu en se
            // calant.
            let lisible = recus as f64 - 1.25 * periode as f64 - 4.0;
            let limite = lisible.min(besoin + 0.7 * periode as f64);
            let visee = derniere.position + periode as f64;
            if visee > limite {
                break;
            }
            let position = match (voisee, derniere.voisee) {
                (true, true) => caler_sur(son, derniere.position, visee, periode),
                (true, false) => plus_fort(son, visee, periode),
                (false, _) => visee,
            };
            let ecart = if voisee && derniere.voisee {
                (position - derniere.position) as f32
            } else {
                periode
            };
            self.0.push_back(Marque {
                position,
                periode: ecart.clamp(PERIODE_MIN * 0.8, PERIODE_MAX * 1.2),
                voisee,
            });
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

/// Début d'une voyelle : on se cale sur le plus fort de la première période.
fn plus_fort(son: &Anneau, visee: f64, periode: f32) -> f64 {
    let base = visee.round() as i64;
    let jeu = (periode * 0.5) as i64;
    let score = |d: i64| {
        (-8..=8)
            .map(|k| son.a_ou_zero(base + d + k).abs())
            .sum::<f32>()
    };
    (base + meilleur((-jeu..=jeu).step_by(2), score)) as f64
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
