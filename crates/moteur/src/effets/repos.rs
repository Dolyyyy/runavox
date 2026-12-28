//! Respirations et grognements placés tout seuls quand on se tait.
use super::{Effet, boucle::Boucle, hasard::Hasard, suiveur::Suiveur};
use crate::{
    genres::{Moment, reglages},
    sons,
    unites::{FREQUENCE, Part},
};

/// Volume au-dessus duquel on est en train de parler.
const PAROLE: f32 = 0.012;
/// Silence avant que la bête ose se manifester, en secondes.
const SILENCE_AVANT: f32 = 0.4;
/// Après un aussi long silence, la phrase d'avant ne compte plus.
const SILENCE_OUBLI: f32 = 4.0;
/// Parole nécessaire pour mériter une réponse de la bête.
const PAROLE_MIN: f32 = 0.5;
const PAS: f32 = 1.0 / FREQUENCE;
/// Baisse par échantillon quand on reprend la parole : la bête s'efface en 80 ms.
const EFFACEMENT: f32 = 0.9988;

pub(super) struct Repos {
    reglages: reglages::Repos,
    cri: Boucle,
    volume: Suiveur,
    /// Volume habituel de la voix : la bête se règle dessus.
    volume_parole: f32,
    /// Secondes de parole et de silence qui viennent de passer.
    parole: f32,
    silence: f32,
    /// Cri en cours : durée totale, et ce qu'il en reste.
    duree: f32,
    reste: f32,
    /// Descend vers 0 quand la parole coupe le cri.
    presence: f32,
    attente: f32,
    hasard: Hasard,
}

impl Effet for Repos {
    type Reglages = reglages::Repos;

    fn new(reglages: &reglages::Repos) -> Self {
        Self {
            reglages: *reglages,
            cri: Boucle::new(sons::matiere(reglages.bete.enregistrement())),
            volume: Suiveur::new(0.01, 0.0004),
            volume_parole: 0.05,
            parole: 0.0,
            silence: 9.0,
            duree: 1.0,
            reste: 0.0,
            presence: 1.0,
            attente: 0.6,
            hasard: Hasard::new(0x0BAD_5EED),
        }
    }

    fn regler(&mut self, reglages: &reglages::Repos) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        if self.cri.est_vide() {
            return;
        }
        let vitesse = 2f64.powf(self.reglages.hauteur.0 as f64 / 12.0);
        for x in bloc {
            self.ecouter(*x);
            if self.reste <= 0.0 && self.silence > SILENCE_AVANT {
                self.attendre();
            }
            if self.reste > 0.0 {
                *x += self.crier(vitesse);
            }
        }
    }
}

impl Repos {
    /// Note si on parle ou si on se tait.
    fn ecouter(&mut self, x: f32) {
        let volume = self.volume.suivre(x);
        if volume > PAROLE {
            self.parole += PAS;
            self.silence = 0.0;
            self.volume_parole += 0.00002 * (volume - self.volume_parole);
        } else {
            self.silence += PAS;
            if self.silence > SILENCE_OUBLI {
                self.parole = 0.0;
            }
        }
    }

    /// Attend son tour, puis commence un cri s'il y a lieu.
    fn attendre(&mut self) {
        self.attente -= PAS;
        if self.attente > 0.0 {
            return;
        }
        let tout_le_temps = self.reglages.moment == Moment::ToutLeTemps;
        if self.parole > PAROLE_MIN || tout_le_temps {
            self.duree = self.reglages.duree.0 * (0.7 + 0.6 * self.hasard.part());
            self.reste = self.duree;
            self.presence = 1.0;
            self.cri.aller_a(Part(self.hasard.part()));
        }
        self.parole = 0.0;
        self.attente = if tout_le_temps {
            0.5 + 2.5 * self.hasard.part()
        } else {
            0.05
        };
    }

    fn crier(&mut self, vitesse: f64) -> f32 {
        self.reste -= PAS;
        // Dès qu'on reprend la parole, la bête se tait : un cri par-dessus un mot sonne faux.
        if self.silence < 0.05 {
            self.presence *= EFFACEMENT;
            if self.presence < 1e-3 {
                self.reste = 0.0;
            }
        }
        let avancee = 1.0 - (self.reste / self.duree).clamp(0.0, 1.0);
        let enveloppe = (avancee * 7.0).min(1.0) * (1.0 - avancee).powf(0.7);
        self.cri.tic(vitesse)
            * enveloppe
            * self.presence
            * self.reglages.volume.0
            * (self.volume_parole * 6.0).clamp(0.12, 0.8)
    }
}
