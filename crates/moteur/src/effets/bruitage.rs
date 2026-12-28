//! Fonds sonores calculés à la volée : pas de fichier, donc pas de droits à demander.
use super::{filtre::Biquad, hasard::Hasard};
use crate::unites::{FREQUENCE, Hertz};
use std::f32::consts::TAU;

/// Les cinq notes de la magie : un accord de do majeur septième, avec sa neuvième.
const NOTES_MAGIE: [f32; 5] = [523.25, 659.25, 783.99, 987.77, 1174.66];

#[derive(Clone, Copy)]
enum Sorte {
    Vent,
    Feu,
    Averse,
    Grotte,
    Magie,
    Gresillement,
    OutreTombe,
}

pub(super) struct Bruitage {
    sorte: Sorte,
    filtres: [Biquad; 2],
    hasard: Hasard,
    /// Secondes depuis le début, remises à zéro toutes les heures.
    temps: f32,
    /// Houle lente et imprévisible, de 0,15 à 1.
    houle: f32,
    houle_visee: f32,
    /// Craquement en cours : du feu ou de la radio.
    craquement: f32,
    /// Le même, sans attaque brutale : elle s'entendrait comme un défaut numérique.
    eclat: f32,
    goutte: f32,
    note_goutte: Hertz,
    /// Bruit sourd, sans aigus.
    bruit_brun: f32,
}

impl Bruitage {
    fn new(sorte: Sorte) -> Self {
        Self {
            sorte,
            filtres: Default::default(),
            hasard: Hasard::new(0x9E37_79B9),
            temps: 0.0,
            houle: 0.4,
            houle_visee: 0.4,
            craquement: 0.0,
            eclat: 0.0,
            goutte: 0.0,
            note_goutte: Hertz(1200.0),
            bruit_brun: 0.0,
        }
    }

    pub fn vent() -> Self {
        let mut b = Self::new(Sorte::Vent);
        b.filtres[0].passe_bande(420.0, 1.1);
        b.filtres[1].passe_bande(950.0, 3.0);
        b
    }

    pub fn feu() -> Self {
        let mut b = Self::new(Sorte::Feu);
        b.filtres[0].passe_bas(260.0);
        b.filtres[1].passe_bande(2300.0, 0.5);
        b
    }

    pub fn averse() -> Self {
        let mut b = Self::new(Sorte::Averse);
        b.filtres[0].passe_haut(900.0);
        b.filtres[1].passe_bas(7500.0);
        b
    }

    pub fn grotte() -> Self {
        Self::sous_terre(Sorte::Grotte)
    }

    pub fn magie() -> Self {
        Self::new(Sorte::Magie)
    }

    pub fn gresillement() -> Self {
        let mut b = Self::new(Sorte::Gresillement);
        b.filtres[0].passe_bande(1700.0, 0.6);
        b.filtres[1].passe_haut(500.0);
        b
    }

    pub fn outre_tombe() -> Self {
        Self::sous_terre(Sorte::OutreTombe)
    }

    fn sous_terre(sorte: Sorte) -> Self {
        let mut b = Self::new(sorte);
        b.filtres[0].passe_bas(170.0);
        b.filtres[1].passe_bande(620.0, 7.0);
        b
    }

    pub fn tic(&mut self) -> f32 {
        self.temps += 1.0 / FREQUENCE;
        if self.temps > 3600.0 {
            self.temps = 0.0;
        }
        let blanc = self.hasard.bruit();
        self.bruit_brun = self.bruit_brun * 0.997 + blanc * 0.05;
        if self.hasard.arrive(1.5) {
            self.houle_visee = 0.15 + 0.85 * self.hasard.part();
        }
        self.houle += 0.00003 * (self.houle_visee - self.houle);
        let houle = self.houle;
        let [a, b] = &mut self.filtres;
        match self.sorte {
            Sorte::Vent => (a.tic(blanc) * 0.9 + b.tic(blanc) * 0.6 * houle) * houle * 0.7,
            Sorte::Feu => {
                // Beaucoup de petites braises, et de temps en temps une grosse.
                if self.hasard.arrive(22.0 * houle) {
                    self.craquement = 0.15 + 0.85 * self.hasard.part().powi(3);
                }
                self.craquement *= 0.997;
                self.eclat += 0.03 * (self.craquement - self.eclat);
                a.tic(blanc) * 0.55 * (0.5 + 0.5 * houle) + b.tic(blanc) * self.eclat * 0.75
            }
            Sorte::Averse => b.tic(a.tic(blanc)) * 0.17 * (0.7 + 0.3 * houle),
            Sorte::Grotte => a.tic(self.bruit_brun) * 0.5 + self.goutte(),
            Sorte::Magie => self.scintillement(),
            Sorte::Gresillement => {
                if self.hasard.arrive(14.0) {
                    self.craquement = self.hasard.part();
                }
                self.craquement *= 0.99;
                a.tic(blanc) * 0.13 * (0.6 + 0.4 * houle) + blanc * self.craquement * 0.25
            }
            Sorte::OutreTombe => {
                let souffle = a.tic(self.bruit_brun) * 0.55 + b.tic(blanc) * 0.5 * houle * houle;
                let palpitation = 0.6 + 0.4 * (self.temps * 0.3 * TAU).sin();
                souffle + (self.temps * 55.0 * TAU).sin() * 0.05 * palpitation
            }
        }
    }

    /// Une goutte tombe de temps en temps, et sa note monte un peu.
    fn goutte(&mut self) -> f32 {
        if self.hasard.arrive(0.7) {
            self.goutte = 1.0;
            self.note_goutte = Hertz(900.0 + 900.0 * self.hasard.part());
        }
        self.goutte *= 0.9993;
        self.note_goutte.0 *= 1.00002;
        (self.temps * self.note_goutte.0 * TAU).sin() * self.goutte * self.goutte * 0.12
    }

    /// Cinq notes qui apparaissent et disparaissent chacune à son rythme.
    fn scintillement(&self) -> f32 {
        let temps = self.temps;
        let tremblement = 0.6 * (temps * 5.0 * TAU).sin() * 0.3;
        NOTES_MAGIE
            .iter()
            .zip(0u8..)
            .map(|(note, rang)| {
                let rang = f32::from(rang);
                let presence = 0.5 + 0.5 * (temps * (0.21 + 0.09 * rang) * TAU + rang * 1.7).sin();
                ((temps * note).fract() * TAU + tremblement).sin() * presence.powi(3)
            })
            .sum::<f32>()
            * 0.05
    }
}
