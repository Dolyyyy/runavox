//! Repères posés sur la voix, un par période, calés les uns sur les autres.
use super::{
    anneau::Anneau,
    hauteur::{PERIODE_MAX, PERIODE_MIN, Voisement},
};
use std::collections::VecDeque;

/// Écart entre deux repères quand la voix n'a pas de hauteur : 5 ms.
const PERIODE_SOURDE: f32 = 240.0;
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

    /// Repère le plus proche d'une position.
    pub fn proche(&self, position: f64) -> Marque {
        let mut k = self.0.len() - 1;
        while k > 0
            && (self.0[k - 1].position - position).abs() <= (self.0[k].position - position).abs()
        {
            k -= 1;
        }
        self.0[k]
    }

    /// Pose les repères jusqu'à `maintenant`, en gardant de quoi lire toute la dernière période.
    pub fn avancer(&mut self, son: &Anneau, maintenant: u64, voisement: Voisement) {
        let (periode, voisee) = match voisement {
            Voisement::Voise(periode) => (periode, true),
            Voisement::Sourd => (PERIODE_SOURDE, false),
        };
        while let Some(&derniere) = self.0.back() {
            let visee = derniere.position + periode as f64;
            if visee + 1.25 * periode as f64 + 4.0 > maintenant as f64 {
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

/// Positions essayées autour de celle qu'on vise, une sur deux.
fn essais(jeu: i64) -> impl Iterator<Item = i64> {
    (-jeu..=jeu).step_by(2)
}

/// Endroit où la voix ressemble le plus à la période d'avant.
fn caler_sur(son: &Anneau, precedente: f64, visee: f64, periode: f32) -> f64 {
    let jeu = (periode * 0.18) as i64;
    let demi = (periode * 0.5) as i64;
    let (base, precedente) = (visee.round() as i64, precedente.round() as i64);
    let score = |d: i64| {
        let (mut produit, mut energie_avant, mut energie) = (0.0f32, 1e-9f32, 1e-9f32);
        for k in (-demi..=demi).step_by(3) {
            let (x, y) = (son.a_ou_zero(precedente + k), son.a_ou_zero(base + d + k));
            produit += x * y;
            energie_avant += x * x;
            energie += y * y;
        }
        produit / (energie_avant * energie).sqrt() - 0.1 * (d as f32 / jeu.max(1) as f32).abs()
    };
    (base + meilleur(essais(jeu), score)) as f64
}

/// Début d'une voyelle : on se cale sur le plus fort de la première période.
fn plus_fort(son: &Anneau, visee: f64, periode: f32) -> f64 {
    let base = visee.round() as i64;
    let score = |d: i64| {
        (-8..=8)
            .map(|k| son.a_ou_zero(base + d + k).abs())
            .sum::<f32>()
    };
    (base + meilleur(essais((periode * 0.5) as i64), score)) as f64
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
