//! Détection de la hauteur de la voix : corrélation normalisée (méthode de McLeod) sur 30 ms.
use super::{FE, habitude::apprendre};
use std::collections::VecDeque;

/// Périodes extrêmes d'une voix, en échantillons : de 480 à 72 Hz.
pub(super) const PERIODE_MIN: f32 = FE / 480.0;
pub(super) const PERIODE_MAX: f32 = FE / 72.0;

/// On cherche la hauteur sur un échantillon sur quatre : elle n'a pas besoin des aigus.
const DECIMATION: usize = 4;
/// Morceau de voix comparé à lui-même : 30 ms à 12 kHz.
const FENETRE: usize = 360;
const RETARD_MIN: usize = PERIODE_MIN as usize / DECIMATION;
const RETARD_MAX: usize = PERIODE_MAX as usize / DECIMATION + 1;

/// Hauteur de la voix en ce moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Voisement {
    /// Consonne sourde, souffle ou silence.
    Sourd,
    /// Voyelle ou consonne sonore, avec sa période en échantillons.
    Voise(f32),
}

pub(super) struct Detecteur {
    decimee: VecDeque<f32>,
    cumul: f32,
    compte: usize,
    lissee: f32,
    voisement: Voisement,
}

impl Detecteur {
    pub fn new() -> Self {
        Self {
            decimee: VecDeque::from(vec![0.0; FENETRE * 2]),
            cumul: 0.0,
            compte: 0,
            lissee: 0.0,
            voisement: Voisement::Sourd,
        }
    }

    pub fn voisement(&self) -> Voisement {
        self.voisement
    }

    /// Range un échantillon, après un passe-bas vers 900 Hz : assez pour suivre la hauteur.
    pub fn ecouter(&mut self, x: f32) {
        self.lissee += 0.11 * (x - self.lissee);
        self.cumul += self.lissee;
        self.compte += 1;
        if self.compte == DECIMATION {
            self.decimee.pop_front();
            self.decimee.push_back(self.cumul / DECIMATION as f32);
            self.cumul = 0.0;
            self.compte = 0;
        }
    }

    /// Mesure la hauteur des 30 dernières millisecondes.
    pub fn mesurer(&mut self) {
        let etait_voisee = matches!(self.voisement, Voisement::Voise(_));
        self.voisement = match self.chercher(etait_voisee) {
            Some(periode) => {
                apprendre(FE / periode);
                Voisement::Voise(periode)
            }
            None => Voisement::Sourd,
        };
    }

    fn chercher(&mut self, etait_voisee: bool) -> Option<f32> {
        let son = &*self.decimee.make_contiguous();
        let recent = &son[son.len() - FENETRE..];
        let energie: f32 = recent.iter().map(|x| x * x).sum();
        if energie / (FENETRE as f32) < 1e-7 {
            return None;
        }
        let ressemblance = ressemblances(son, recent, energie);
        let est_un_pic = |r: usize| {
            ressemblance[r] > ressemblance[r - 1] && ressemblance[r] >= ressemblance[r + 1]
        };
        let pics = || (RETARD_MIN..=RETARD_MAX).filter(|&r| est_un_pic(r));
        let meilleure = pics().map(|r| ressemblance[r]).fold(0.0, f32::max);
        // Plus exigeant pour commencer une voyelle que pour la continuer : la décision ne papillonne pas.
        if meilleure < if etait_voisee { 0.45 } else { 0.6 } {
            return None;
        }
        // Le premier pic presque aussi bon que le meilleur : les suivants sont une octave plus bas.
        let retard = pics()
            .find(|&r| ressemblance[r] > 0.87 * meilleure)
            .unwrap_or(RETARD_MIN);
        let (a, m, z) = (
            ressemblance[retard - 1],
            ressemblance[retard],
            ressemblance[retard + 1],
        );
        let sommet = 0.5 * (a - z) / (a - 2.0 * m + z - 1e-9);
        let periode = (retard as f32 + sommet.clamp(-0.5, 0.5)) * DECIMATION as f32;
        Some(periode.clamp(PERIODE_MIN, PERIODE_MAX))
    }
}

/// Ressemblance, de -1 à 1, entre le son récent et lui-même un peu plus tôt, pour chaque retard.
fn ressemblances(son: &[f32], recent: &[f32], energie: f32) -> [f32; RETARD_MAX + 2] {
    let mut resultat = [0f32; RETARD_MAX + 2];
    let premier = son.len() - FENETRE - (RETARD_MIN - 1);
    let mut energie_avant: f32 = son[premier..premier + FENETRE].iter().map(|x| x * x).sum();
    for (retard, place) in resultat.iter_mut().enumerate().skip(RETARD_MIN - 1) {
        let debut = son.len() - FENETRE - retard;
        let avant = &son[debut..debut + FENETRE];
        let produit: f32 = avant.iter().zip(recent).map(|(x, y)| x * y).sum();
        *place = 2.0 * produit / (energie_avant + energie + 1e-9);
        if debut > 0 {
            energie_avant += son[debut - 1] * son[debut - 1]
                - son[debut + FENETRE - 1] * son[debut + FENETRE - 1];
        }
    }
    resultat
}
