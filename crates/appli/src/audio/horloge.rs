//! Deux cartes son n'ont jamais tout à fait la même horloge. Chaque sortie garde une petite
//! réserve de son et se lit un rien plus vite ou plus lentement pour que la réserve ne se vide
//! ni ne déborde.
use ringbuf::{HeapCons, traits::*};
use runavox_moteur::unites::{Hertz, Millisecondes, Secondes};

/// Écart de vitesse maximal : 4 millièmes, soit 7 centièmes de demi-ton. Inaudible.
const RATTRAPAGE_MAX: f64 = 0.004;
/// Fermeté du rattrapage : l'écart maximal est atteint quand la réserve s'éloigne d'un tiers de
/// ce qu'on vise.
const FERMETE: f64 = 3.0;
/// Le micro et la sortie arrivent par paquets, et leur ordre s'inverse de temps en temps : il
/// faut alors tenir deux lectures sans rien recevoir. Le reste est une marge.
const LECTURES_D_AVANCE: f64 = 2.0;
const MARGE: Millisecondes = Millisecondes(5.0);
/// La réserve ne grandit jamais au-delà, même si une carte demande d'énormes paquets.
const RESERVE_VISEE_MAX: Secondes = Secondes(0.25);
/// Oubli d'un gros paquet isolé : une dizaine de secondes.
const OUBLI: f64 = 0.999;
/// Part de la dernière mesure dans la réserve moyenne.
const LISSAGE: f64 = 0.02;

/// Lecture à vitesse variable d'une suite d'échantillons (interpolation cubique).
pub(super) struct Relecteur {
    voisins: [f32; 4],
    position: f64,
}

impl Relecteur {
    pub(super) fn new() -> Self {
        Self {
            voisins: [0.0; 4],
            position: 1.0,
        }
    }

    fn pousser(&mut self, x: f32) {
        self.voisins.rotate_left(1);
        self.voisins[3] = x;
        self.position -= 1.0;
    }

    /// Courbe de Catmull-Rom entre les deux voisins du milieu.
    fn interpoler(&self) -> f32 {
        let [a, b, c, d] = self.voisins;
        let t = self.position as f32;
        let cube = 0.5 * (d - a) + 1.5 * (b - c);
        let carre = a - 2.5 * b + 2.0 * c - 0.5 * d;
        ((cube * t + carre) * t + 0.5 * (c - a)) * t + b
    }

    /// Avance de `pas` échantillons de la source, prise au fur et à mesure dans `suivant`.
    fn tirer(&mut self, pas: f64, mut suivant: impl FnMut() -> f32) -> f32 {
        while self.position >= 1.0 {
            self.pousser(suivant());
        }
        let x = self.interpoler();
        self.position += pas;
        x
    }

    /// Reçoit un échantillon de la source et donne ceux qu'il permet de calculer.
    pub(super) fn verser(&mut self, pas: f64, x: f32, mut sortie: impl FnMut(f32)) {
        self.pousser(x);
        while self.position < 1.0 {
            sortie(self.interpoler());
            self.position += pas;
        }
    }
}

/// Ce que lit une carte de sortie.
pub struct Sortie {
    reserve: HeapCons<f32>,
    relecteur: Relecteur,
    /// Échantillons du moteur lus pour chaque échantillon de la carte.
    pas: f64,
    reserve_moyenne: f64,
    /// Ce que la carte prend à chaque lecture, en échantillons du moteur.
    lecture: f64,
    /// Faux tant que la réserve se remplit : on joue du silence.
    prete: bool,
}

impl Sortie {
    /// `lecture` : ce qu'une carte prend d'habitude d'un coup.
    pub(super) fn new(reserve: HeapCons<f32>, frequence: Hertz, lecture: Millisecondes) -> Self {
        Self {
            reserve,
            relecteur: Relecteur::new(),
            pas: 1.0 / f64::from(frequence.pas()),
            reserve_moyenne: 0.0,
            lecture: f64::from(lecture.echantillons()),
            prete: false,
        }
    }

    pub(super) fn reserve_visee(&self) -> f64 {
        (self.lecture * LECTURES_D_AVANCE + f64::from(MARGE.echantillons()))
            .min(f64::from(RESERVE_VISEE_MAX.echantillons()))
    }

    /// Donne `trames` échantillons à `poser(rang, valeur)`.
    pub fn remplir(&mut self, trames: usize, mut poser: impl FnMut(usize, f32)) {
        let remplissage = self.reserve.occupied_len() as f64;
        let visee = self.reserve_visee();
        if !self.prete {
            if remplissage < visee {
                (0..trames).for_each(|rang| poser(rang, 0.0));
                return;
            }
            self.prete = true;
            self.reserve_moyenne = remplissage;
        }
        let lecture = trames as f64 * self.pas;
        self.lecture = lecture.max(lecture + (self.lecture - lecture) * OUBLI);
        // Trop de retard accumulé (PC figé un instant) : on saute au présent.
        if remplissage > visee * 3.0 + lecture {
            self.reserve.skip((remplissage - visee) as usize);
            self.reserve_moyenne = visee;
        }
        self.reserve_moyenne += LISSAGE * (remplissage - self.reserve_moyenne);
        let ecart = (self.reserve_moyenne - visee) / visee * FERMETE;
        let pas = self.pas * (1.0 + ecart.clamp(-1.0, 1.0) * RATTRAPAGE_MAX);
        let mut vide = false;
        for rang in 0..trames {
            let reserve = &mut self.reserve;
            let x = self.relecteur.tirer(pas, || {
                reserve.try_pop().unwrap_or_else(|| {
                    vide = true;
                    0.0
                })
            });
            poser(rang, x);
        }
        self.prete = !vide;
    }

    #[cfg(test)]
    pub(super) fn en_reserve(&self) -> usize {
        self.reserve.occupied_len()
    }
    #[cfg(test)]
    pub(super) fn prete(&self) -> bool {
        self.prete
    }
}
