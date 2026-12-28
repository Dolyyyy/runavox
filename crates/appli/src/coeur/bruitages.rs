//! Les bruitages en cours de lecture.
use super::{
    liaison::{Rebut, Reception},
    partage::Partage,
};
use crate::sons::Echantillon;

pub const LECTURES_MAX: usize = 24;
/// Place réservée pour un identifiant affiché, pour ne jamais agrandir un texte en direct.
const NOM_MAX: usize = 64;
/// Baisse à chaque échantillon quand on arrête un son : silence en 100 ms environ.
const EXTINCTION: f32 = 0.9985;
const INAUDIBLE: f32 = 0.001;
const GLISSEMENT_VOLUME: f32 = 0.002;

pub struct Lecture {
    id: String,
    son: Echantillon,
    position: usize,
    volume: f32,
    volume_voulu: f32,
    boucle: bool,
    arretee: bool,
}

impl Lecture {
    fn finie(&self) -> bool {
        self.position >= self.son.len()
    }

    fn avancer(&mut self) -> f32 {
        let Some(son) = self.son.get(self.position) else {
            return 0.0;
        };
        let x = son * self.volume;
        self.position += 1;
        // Même arrêtée, une boucle continue de tourner le temps de s'éteindre.
        if self.boucle && self.finie() {
            self.position = 0;
        }
        if self.arretee {
            self.volume *= EXTINCTION;
            if self.volume < INAUDIBLE {
                self.position = self.son.len();
            }
        } else {
            self.volume += GLISSEMENT_VOLUME * (self.volume_voulu - self.volume);
        }
        x
    }
}

pub struct Table {
    lectures: Vec<Lecture>,
    /// Textes déjà réservés, pour publier la liste sans rien allouer.
    noms_libres: Vec<String>,
}

impl Table {
    pub fn new() -> Self {
        Self {
            lectures: Vec::with_capacity(LECTURES_MAX),
            noms_libres: (0..LECTURES_MAX)
                .map(|_| String::with_capacity(NOM_MAX))
                .collect(),
        }
    }

    /// Un son relancé repart du début ; le passage d'avant s'éteint en fondu.
    pub fn jouer(
        &mut self,
        id: String,
        son: Echantillon,
        volume: f32,
        boucle: bool,
        reception: &mut Reception,
    ) {
        self.arreter(Some(&id));
        let lecture = Lecture {
            id,
            son,
            position: 0,
            volume,
            volume_voulu: volume,
            boucle,
            arretee: false,
        };
        if self.lectures.len() < LECTURES_MAX {
            self.lectures.push(lecture);
        } else {
            reception.rendre(Rebut::Bruitage(lecture));
        }
    }

    pub fn regler_volume(&mut self, id: &str, volume: f32) {
        for lecture in self.lectures.iter_mut().filter(|l| l.id == id) {
            lecture.volume_voulu = volume;
        }
    }

    /// Sans identifiant, arrête tout.
    pub fn arreter(&mut self, id: Option<&str>) {
        for lecture in &mut self.lectures {
            lecture.arretee |= id.is_none_or(|id| id == lecture.id);
        }
    }

    pub fn traiter(&mut self, sortie: &mut [f32], reception: &mut Reception) {
        sortie.fill(0.0);
        for lecture in &mut self.lectures {
            for x in sortie.iter_mut() {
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
        let audibles = self.lectures.iter().filter(|l| !l.arretee).count();
        while liste.len() > audibles {
            self.noms_libres.extend(liste.pop().map(|(nom, _)| nom));
        }
        while liste.len() < audibles {
            liste.push((self.noms_libres.pop().unwrap_or_default(), 0.0));
        }
        let en_cours = self.lectures.iter().filter(|l| !l.arretee);
        for ((nom, avancement), lecture) in liste.iter_mut().zip(en_cours) {
            nom.clear();
            nom.push_str(&lecture.id);
            *avancement = lecture.position as f32 / lecture.son.len() as f32;
        }
    }
}
