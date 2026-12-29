//! Les bruitages en cours de lecture.
use super::{
    liaison::{Rebut, Reception},
    partage::Partage,
};
use crate::sons::Echantillon;
use runavox_moteur::unites::Millisecondes;
use std::ops::Range;

pub const LECTURES_MAX: usize = 24;
/// Place réservée pour un identifiant affiché, pour ne jamais agrandir un texte en direct.
const NOM_MAX: usize = 64;
const INAUDIBLE: f32 = 0.001;
const GLISSEMENT_VOLUME: f32 = 0.002;
/// Une ambiance arrive et repart doucement. Un son bref part tout de suite.
const ARRIVEE_AMBIANCE: Millisecondes = Millisecondes(250.0);
const DEPART_AMBIANCE: Millisecondes = Millisecondes(900.0);
const DEPART_BREF: Millisecondes = Millisecondes(280.0);
/// Fondu là où la personne a coupé dans son enregistrement.
const COUPE: Millisecondes = Millisecondes(15.0);
/// La fin d'une boucle se fond dans son début : la reprise ne s'entend pas.
const RACCORD: Millisecondes = Millisecondes(40.0);

/// Tout ce qu'il faut pour lancer un bruitage.
pub struct Depart {
    pub id: String,
    pub son: Echantillon,
    /// La partie à faire entendre.
    pub plage: Range<usize>,
    pub volume: f32,
    pub boucle: bool,
    /// Dans le casque seulement : le jeu ne l'entend pas.
    pub pour_moi: bool,
}

impl Depart {
    pub fn new(id: impl Into<String>, son: Echantillon) -> Self {
        Self {
            id: id.into(),
            plage: 0..son.len(),
            son,
            volume: 1.0,
            boucle: false,
            pour_moi: false,
        }
    }
}

/// Ce que l'écran sait d'un bruitage en cours.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct EnCours {
    pub id: String,
    /// Échantillons déjà lus, et longueur de la partie lue.
    pub position: usize,
    pub longueur: usize,
    pub boucle: bool,
    pub pour_moi: bool,
}

impl EnCours {
    pub fn avancement(&self) -> f32 {
        self.position as f32 / self.longueur.max(1) as f32
    }
}

pub struct Lecture {
    depart: Depart,
    position: usize,
    /// Volume du moment, qui rejoint doucement celui demandé.
    volume: f32,
    arrivee: f32,
    pas_arrivee: f32,
    raccord: usize,
    /// Baisse à chaque échantillon, une fois le son arrêté.
    extinction: Option<f32>,
}

/// Baisse par échantillon qui mène au silence dans ce délai.
fn extinction(duree: Millisecondes) -> f32 {
    INAUDIBLE.powf(1.0 / duree.echantillons())
}

impl Lecture {
    fn new(mut depart: Depart) -> Self {
        depart.plage.end = depart.plage.end.min(depart.son.len());
        depart.plage.start = depart.plage.start.min(depart.plage.end);
        let coupe = depart.plage.start > 0;
        let arrivee = match (depart.boucle, coupe) {
            (true, _) => Some(ARRIVEE_AMBIANCE),
            (false, true) => Some(COUPE),
            (false, false) => None,
        };
        Self {
            position: depart.plage.start,
            volume: depart.volume,
            arrivee: if arrivee.is_some() { 0.0 } else { 1.0 },
            pas_arrivee: arrivee.map_or(0.0, |duree| 1.0 / duree.echantillons()),
            raccord: (RACCORD.echantillons() as usize).min(depart.plage.len() / 4),
            extinction: None,
            depart,
        }
    }

    fn finie(&self) -> bool {
        self.position >= self.depart.plage.end
    }

    fn arreter(&mut self, duree: Millisecondes) {
        if self.extinction.is_none() {
            self.extinction = Some(extinction(duree));
        }
    }

    /// L'échantillon à cette place, bords adoucis.
    fn lire(&self) -> f32 {
        let Depart { son, plage, .. } = &self.depart;
        let x = son[self.position];
        let reste = plage.end - self.position;
        if self.depart.boucle && reste <= self.raccord {
            let part = 1.0 - reste as f32 / self.raccord as f32;
            let reprise = son[plage.start + self.raccord - reste];
            return x + (reprise - x) * part;
        }
        if !self.depart.boucle && plage.end < son.len() {
            return x * (reste as f32 / COUPE.echantillons()).min(1.0);
        }
        x
    }

    fn avancer(&mut self) -> f32 {
        if self.finie() {
            return 0.0;
        }
        let x = self.lire() * self.volume * self.arrivee;
        self.arrivee = (self.arrivee + self.pas_arrivee).min(1.0);
        self.position += 1;
        // Même arrêtée, une boucle continue de tourner le temps de s'éteindre.
        if self.depart.boucle && self.finie() {
            self.position = self.depart.plage.start + self.raccord;
        }
        if let Some(extinction) = self.extinction {
            self.volume *= extinction;
            if self.volume < INAUDIBLE {
                self.position = self.depart.plage.end;
            }
        } else {
            self.volume += GLISSEMENT_VOLUME * (self.depart.volume - self.volume);
        }
        x
    }
}

pub struct Table {
    lectures: Vec<Lecture>,
    /// Textes déjà réservés, pour publier la liste sans rien allouer.
    libres: Vec<EnCours>,
}

impl Table {
    pub fn new() -> Self {
        let reserve = || EnCours {
            id: String::with_capacity(NOM_MAX),
            ..EnCours::default()
        };
        Self {
            lectures: Vec::with_capacity(LECTURES_MAX),
            libres: (0..LECTURES_MAX).map(|_| reserve()).collect(),
        }
    }

    /// Un son relancé repart du début ; le passage d'avant s'éteint en fondu.
    pub fn jouer(&mut self, depart: Depart, reception: &mut Reception) {
        self.arreter(&depart.id);
        let lecture = Lecture::new(depart);
        if self.lectures.len() < LECTURES_MAX {
            self.lectures.push(lecture);
        } else {
            reception.rendre(Rebut::Bruitage(lecture));
        }
    }

    pub fn regler_volume(&mut self, id: &str, volume: f32) {
        for lecture in self.lectures.iter_mut().filter(|l| l.depart.id == id) {
            lecture.depart.volume = volume;
        }
    }

    pub fn arreter(&mut self, id: &str) {
        for lecture in self.lectures.iter_mut().filter(|l| l.depart.id == id) {
            lecture.arreter(if lecture.depart.boucle {
                DEPART_AMBIANCE
            } else {
                DEPART_BREF
            });
        }
    }

    pub fn tout_arreter(&mut self) {
        for lecture in &mut self.lectures {
            lecture.arreter(DEPART_BREF);
        }
    }

    /// Remplit ce que tout le monde entend, et ce qui reste dans le casque.
    pub fn traiter(&mut self, tous: &mut [f32], pour_moi: &mut [f32], reception: &mut Reception) {
        tous.fill(0.0);
        pour_moi.fill(0.0);
        for lecture in &mut self.lectures {
            let sortie = if lecture.depart.pour_moi {
                &mut *pour_moi
            } else {
                &mut *tous
            };
            for x in sortie {
                *x += lecture.avancer();
            }
        }
        let mut rang = 0;
        while rang < self.lectures.len() {
            if self.lectures[rang].finie() {
                reception.rendre(Rebut::Bruitage(self.lectures.remove(rang)));
            } else {
                rang += 1;
            }
        }
    }

    /// Dit à l'écran ce qui joue. S'il est en train de lire la liste, ce sera pour la suite.
    pub fn publier(&mut self, partage: &Partage) {
        let Ok(mut liste) = partage.jouent.try_lock() else {
            return;
        };
        let audible = |l: &&Lecture| l.extinction.is_none();
        let audibles = self.lectures.iter().filter(audible).count();
        while liste.len() > audibles {
            self.libres.extend(liste.pop());
        }
        while liste.len() < audibles {
            liste.push(self.libres.pop().unwrap_or_default());
        }
        for (place, lecture) in liste.iter_mut().zip(self.lectures.iter().filter(audible)) {
            let depart = &lecture.depart;
            place.id.clear();
            place.id.push_str(&depart.id);
            place.position = lecture.position - depart.plage.start;
            place.longueur = depart.plage.len();
            place.boucle = depart.boucle;
            place.pour_moi = depart.pour_moi;
        }
    }
}
