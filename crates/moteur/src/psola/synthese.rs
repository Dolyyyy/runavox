//! Repose les périodes de la voix, plus serrées pour l'aigu, plus espacées pour le grave.
use super::{
    FE, RETARD,
    anneau::Anneau,
    gamme::accrocher,
    grain::{Grain, Lecture},
    habitude::REFERENCE,
    marques::{Marque, Marques},
    reglages::{Couche, Gorge},
};
use crate::{
    effets::hasard::{Derive, Hasard},
    unites::{DemiTons, Hertz},
};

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
/// Changements de direction par seconde de la justesse et du retard d'une voix ajoutée.
const HESITATIONS: f32 = 1.3;
/// Le retard d'une voix ajoutée flotte d'autant : fixe, il creuse toujours les mêmes fréquences et
/// sonne métallique. En part du retard, et au plus en millisecondes.
const FLOTTEMENT: (f32, f32) = (0.25, 5.0);

/// Tout ce que les voix lisent sans y toucher.
pub(super) struct Contexte<'a> {
    pub son: &'a Anneau,
    pub marques: &'a Marques,
    pub gorge: &'a Gorge,
    /// Hauteur habituelle de la personne, en hertz.
    pub habitude: f32,
    /// Facteur du tremblement en ce moment.
    pub vibrato: f32,
    /// Secondes depuis le dernier passage.
    pub duree: f32,
}

impl Contexte<'_> {
    /// Demi-tons à ajouter pour que le personnage ne dépende pas de la personne.
    fn adaptation(&self) -> f32 {
        12.0 * (REFERENCE / self.habitude).log2() * self.gorge.adaptation.0
    }

    /// Demi-tons ajoutés en tout à la voix de la personne.
    pub fn montee(&self) -> DemiTons {
        DemiTons(self.gorge.hauteur.0 + self.adaptation())
    }

    /// Étirement du spectre : au-dessus de 1, un corps plus petit.
    fn etirement(&self, couche: &Couche) -> f32 {
        let taille = self.gorge.taille.0 + self.adaptation() * TAILLE_PAR_DEMI_TON;
        DemiTons(taille + couche.taille.0).ratio()
    }
}

/// Une voix qui avance sur la sortie, période après période.
#[derive(Clone, Copy)]
pub(super) struct Tete {
    prochain: f64,
    /// Descente du dernier grain posé.
    descente: f32,
    /// Voix rauque : une période sur deux est plus faible.
    periode_faible: bool,
    note_chantee: Hertz,
    justesse: Derive,
    flottement: Derive,
}

impl Tete {
    pub fn new(rang: usize) -> Self {
        let graine = 0x51F1_5EED ^ (rang as u32 * 0x0100_0193);
        Self {
            prochain: 0.0,
            descente: 0.0,
            periode_faible: false,
            note_chantee: Hertz(0.0),
            justesse: Derive::new(graine),
            flottement: Derive::new(graine.rotate_left(13)),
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
        self.justesse.avancer(HESITATIONS * contexte.duree);
        let retard = self.retard(contexte, couche);
        if self.prochain + TROP_TARD < fin {
            self.prochain = fin;
        }
        while self.prochain <= fin {
            let (marque, voisin) = contexte.marques.autour(self.prochain);
            let mut grain = self.grain(contexte, couche, marque, etirement, hasard);
            grain.gain *= couche.volume.0;
            let lecture = Lecture {
                repere: marque.position,
                voisin: voisin.map(|(voisin, part)| (voisin.position, part)),
                etirement,
            };
            grain.poser(&lecture, retard, contexte.son, sortie);
            self.descente = grain.descente;
            self.prochain += grain.pas as f64;
        }
    }

    /// Retard de la voix, en échantillons.
    fn retard(&mut self, contexte: &Contexte, couche: &Couche) -> i64 {
        let ecart = self.flottement.avancer(HESITATIONS * contexte.duree);
        let (part, maximum) = FLOTTEMENT;
        let flottement = ecart * (couche.retard.0 * part).min(maximum);
        ((couche.retard.0 + flottement) * 0.001 * FE) as i64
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
            montee: marque.periode,
            descente: marque.periode,
            gain: 1.0,
            pas: marque.periode,
        };
        if marque.voisee {
            let frequence = self.frequence(contexte, couche, marque.periode);
            grain.pas = (FE / (frequence * contexte.vibrato)).clamp(40.0, 2400.0);
            grain.descente = (marque.periode / etirement).min(DEMI_GRAIN_MAX);
            // Des grains plus serrés s'ajoutent davantage : on garde le même volume.
            grain.gain = (grain.pas / grain.descente).sqrt().clamp(0.45, 1.5);
        }
        grain.montee = if self.descente > 0.0 {
            self.descente
        } else {
            grain.descente
        };
        // Voix soufflée : mêmes grains, mais posés au hasard et de signe aléatoire.
        let soufflee = gorge.souffle.0 > 0.0 && hasard.part() < gorge.souffle.0;
        if !marque.voisee {
            return grain;
        }
        if soufflee {
            grain.descente = grain.descente.min(DEMI_GRAIN_SOUFFLE);
            grain.montee = grain.descente;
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
        let mut frequence = naturelle * elan * contexte.montee().ratio();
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
        let hesitation = couche.flou.0 * self.justesse.valeur();
        frequence * DemiTons(couche.hauteur.0 + hesitation).ratio()
    }
}
