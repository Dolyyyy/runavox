//! Repose les périodes de la voix, plus serrées pour l'aigu, plus espacées pour le grave.
use super::{
    FE, RETARD,
    anneau::Anneau,
    gamme::accrocher,
    habitude::REFERENCE,
    marques::{Marque, Marques},
    reglages::{Couche, Gorge},
};
use crate::{
    effets::hasard::Hasard,
    unites::{DemiTons, Hertz},
};
use std::f32::consts::{PI, TAU};

/// Au-delà de ce retard, en échantillons, on saute au présent au lieu de rattraper.
const TROP_TARD: f64 = 4000.0;
/// Demi-largeur maximale d'un grain : il doit tenir dans le retard de la gorge.
const DEMI_GRAIN_MAX: f32 = RETARD as f32 * 0.52;
/// Grains du murmure : courts, posés au hasard autour de cet écart, en échantillons.
const DEMI_GRAIN_SOUFFLE: f32 = 150.0;
const ECART_SOUFFLE: f32 = 60.0;
/// Une voix plus aiguë vient aussi d'un corps plus petit : part de la hauteur donnée à la taille
/// quand on adapte le personnage à la personne.
const TAILLE_PAR_DEMI_TON: f32 = 0.27;

/// Tout ce que les voix lisent sans y toucher.
pub(super) struct Contexte<'a> {
    pub son: &'a Anneau,
    pub marques: &'a Marques,
    pub gorge: &'a Gorge,
    /// Hauteur habituelle de la personne, en hertz.
    pub habitude: f32,
    /// Secondes depuis le début.
    pub temps: f32,
    /// Où en est le tremblement, en tours.
    pub phase_vibrato: f32,
}

impl Contexte<'_> {
    /// Demi-tons à ajouter pour que le personnage ne dépende pas de la personne.
    fn adaptation(&self) -> f32 {
        12.0 * (REFERENCE / self.habitude).log2() * self.gorge.adaptation.0
    }

    /// Étirement du spectre : au-dessus de 1, un corps plus petit.
    fn etirement(&self, couche: &Couche) -> f32 {
        let taille = self.gorge.taille.0 + self.adaptation() * TAILLE_PAR_DEMI_TON;
        DemiTons(taille + couche.taille.0).ratio()
    }

    fn vibrato(&self) -> f32 {
        if self.gorge.vibrato.0 > 0.0 {
            DemiTons(self.gorge.vibrato.0 * (self.phase_vibrato * TAU).sin()).ratio()
        } else {
            1.0
        }
    }
}

/// Une période prête à être posée.
struct Grain {
    centre: f64,
    demi: f32,
    gain: f32,
    /// Distance jusqu'au grain suivant.
    pas: f32,
}

/// Une voix qui avance sur la sortie, période après période.
#[derive(Clone, Copy)]
pub(super) struct Tete {
    /// 0 pour la voix principale, puis une par couche.
    rang: usize,
    prochain: f64,
    /// Voix rauque : une période sur deux est plus faible.
    periode_faible: bool,
    note_chantee: Hertz,
}

impl Tete {
    pub fn new(rang: usize) -> Self {
        Self {
            rang,
            prochain: 0.0,
            periode_faible: false,
            note_chantee: Hertz(0.0),
        }
    }

    /// Pose tous les grains jusqu'à `fin`.
    pub fn avancer(
        &mut self,
        contexte: &Contexte,
        couche: &Couche,
        fin: f64,
        hasard: &mut Hasard,
        sortie: &mut Anneau,
    ) {
        let etirement = contexte.etirement(couche);
        let retard = (couche.retard.0 * 0.001 * FE) as i64;
        if self.prochain + TROP_TARD < fin {
            self.prochain = fin;
        }
        while self.prochain <= fin {
            let marque = contexte.marques.proche(self.prochain);
            let mut grain = self.grain(contexte, couche, marque, etirement, hasard);
            grain.gain *= couche.volume.0;
            poser(
                &grain,
                marque.position,
                etirement,
                retard,
                contexte.son,
                sortie,
            );
            self.prochain += grain.pas as f64;
        }
    }

    fn grain(
        &mut self,
        contexte: &Contexte,
        couche: &Couche,
        marque: Marque,
        etirement: f32,
        hasard: &mut Hasard,
    ) -> Grain {
        let gorge = contexte.gorge;
        let mut grain = Grain {
            centre: self.prochain,
            demi: marque.periode,
            gain: 1.0,
            pas: marque.periode,
        };
        if marque.voisee {
            let frequence = self.frequence(contexte, couche, marque.periode);
            grain.pas = (FE / (frequence * contexte.vibrato())).clamp(40.0, 2400.0);
            grain.demi = (marque.periode / etirement).min(DEMI_GRAIN_MAX);
            // Des grains plus serrés s'ajoutent davantage : on garde le même volume.
            grain.gain = (grain.pas / grain.demi).sqrt().clamp(0.45, 1.5);
        }
        // Voix soufflée : mêmes grains, mais posés au hasard et de signe aléatoire.
        let soufflee = gorge.souffle.0 > 0.0 && hasard.part() < gorge.souffle.0;
        if !marque.voisee {
            return grain;
        }
        if soufflee {
            grain.demi = grain.demi.min(DEMI_GRAIN_SOUFFLE);
            grain.pas = ECART_SOUFFLE * (0.4 + 1.2 * hasard.part());
            grain.gain = if hasard.part() < 0.5 { -0.55 } else { 0.55 };
        } else if gorge.rauque.0 > 0.0 {
            self.racler(&mut grain, gorge.rauque.0, hasard);
        }
        grain
    }

    /// Voix rauque : une période sur deux plus faible, et des repères qui tremblent.
    fn racler(&mut self, grain: &mut Grain, force: f32, hasard: &mut Hasard) {
        self.periode_faible = !self.periode_faible;
        if self.periode_faible {
            grain.gain *= 1.0 - 0.75 * force;
        }
        grain.centre += ((hasard.part() - 0.5) * 0.14 * force * grain.pas) as f64;
        grain.gain *= 1.0 + 0.25 * force;
    }

    /// Fréquence voulue pour cette période de la voix, sans le tremblement.
    fn frequence(&mut self, contexte: &Contexte, couche: &Couche, periode: f32) -> f32 {
        let gorge = contexte.gorge;
        let naturelle = FE / periode;
        let elan = (naturelle / contexte.habitude)
            .powf(gorge.expression.0 - 1.0)
            .clamp(0.4, 2.5);
        let mut frequence =
            naturelle * elan * DemiTons(gorge.hauteur.0 + contexte.adaptation()).ratio();
        if gorge.monotone.0 > 0.0 {
            frequence *= (gorge.note.0 / frequence).powf(gorge.monotone.0);
        }
        if gorge.chant.0 > 0.0 {
            let juste = accrocher(Hertz(frequence), gorge.gamme, gorge.ton).0;
            let note = &mut self.note_chantee.0;
            *note = if (*note - juste).abs() > juste * 0.4 {
                juste
            } else {
                *note + 0.35 * (juste - *note)
            };
            frequence *= (*note / frequence).powf(gorge.chant.0);
        }
        frequence *= couche.hauteur.ratio();
        if couche.flou.0 > 0.0 {
            let rang = self.rang as f32;
            let tours = contexte.temps * (0.31 + 0.13 * rang) + rang * 0.37;
            frequence *= DemiTons(couche.flou.0 * (tours * TAU).sin()).ratio();
        }
        frequence
    }
}

/// Ajoute à la sortie une période fenêtrée, lue autour de son repère.
fn poser(
    grain: &Grain,
    repere: f64,
    etirement: f32,
    retard: i64,
    son: &Anneau,
    sortie: &mut Anneau,
) {
    let debut = (grain.centre - grain.demi as f64).ceil() as i64;
    let fin = (grain.centre + grain.demi as f64).floor() as i64;
    for instant in debut..=fin {
        let Ok(place) = usize::try_from(instant + retard) else {
            continue;
        };
        let distance = (instant as f64 - grain.centre) as f32;
        let fenetre = 0.5 + 0.5 * (PI * distance / grain.demi).cos();
        let valeur = son.entre(repere + (distance * etirement) as f64);
        sortie.ajouter(place, valeur * fenetre * grain.gain);
    }
}
