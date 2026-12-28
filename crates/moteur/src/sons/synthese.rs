//! Les bruitages calculés, sans enregistrement : une petite fonction par son.
use crate::{effets::Biquad, unites::FREQUENCE};
use std::f32::consts::{PI, TAU};

/// Fabrique un bruitage calculé, ou `None` si cet identifiant n'en est pas un.
pub(super) fn calculer(id: &str) -> Option<Vec<f32>> {
    Some(match id {
        "s-sort" => sort(),
        "s-impact" => impact(),
        "s-carillon" => carillon(),
        "s-transplanage" => transplanage(),
        "s-cloche" => cloche(),
        "s-gong" => gong(),
        "s-coeur" => coeur(),
        "s-vent" => vent(),
        "s-horloge" => horloge(),
        "s-cor" => cor(),
        "s-tambour" => tambour(),
        "s-orgue" => orgue(),
        "s-hibou" => hibou(),
        "s-tension" => tension(),
        _ => return None,
    })
}

/// De quoi fabriquer un son : du bruit, un filtre et une onde qui avance.
struct Atelier {
    graine: u32,
    filtre: Biquad,
    /// Place dans l'onde, en tours.
    phase: f32,
}

impl Atelier {
    fn new() -> Self {
        Self {
            graine: 0x2545_F491,
            filtre: Biquad::default(),
            phase: 0.0,
        }
    }

    fn passe_bas(hertz: f32) -> Self {
        let mut atelier = Self::new();
        atelier.filtre.passe_bas(hertz);
        atelier
    }

    fn passe_bande(hertz: f32, finesse: f32) -> Self {
        let mut atelier = Self::new();
        atelier.filtre.passe_bande(hertz, finesse);
        atelier
    }

    /// Appelle `onde` pour chaque échantillon, avec le temps écoulé en secondes.
    fn rendre(mut self, secondes: f32, mut onde: impl FnMut(&mut Self, f32) -> f32) -> Vec<f32> {
        (0..(secondes * FREQUENCE) as usize)
            .map(|i| onde(&mut self, i as f32 / FREQUENCE))
            .collect()
    }

    /// Bruit blanc, de -1 à 1. Toujours le même d'un lancement à l'autre.
    fn bruit(&mut self) -> f32 {
        self.graine ^= self.graine << 13;
        self.graine ^= self.graine >> 17;
        self.graine ^= self.graine << 5;
        self.graine as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn bruit_filtre(&mut self) -> f32 {
        let bruit = self.bruit();
        self.filtre.tic(bruit)
    }

    /// Avance l'onde d'un échantillon à cette fréquence.
    fn avancer(&mut self, hertz: f32) {
        self.phase += hertz / FREQUENCE;
    }

    fn sinus(&self) -> f32 {
        (self.phase * TAU).sin()
    }
}

/// Une vibration d'un corps frappé : elle s'éteint d'autant plus vite que `chute` est grand.
struct Partiel {
    rapport: f32,
    force: f32,
    chute: f32,
}

const fn partiel(rapport: f32, force: f32, chute: f32) -> Partiel {
    Partiel {
        rapport,
        force,
        chute,
    }
}

/// Un corps frappé au temps zéro, sur cette note.
fn frapper(temps: f32, note: f32, partiels: &[Partiel]) -> f32 {
    partiels
        .iter()
        .map(|p| (temps * note * p.rapport * TAU).sin() * p.force * (-temps * p.chute).exp())
        .sum()
}

/// Une peau frappée : un coup grave qui descend un peu.
fn coup(temps: f32, note: f32, glisse: f32, vitesse: f32, chute: f32) -> f32 {
    ((temps * note + glisse * (1.0 - (-temps * vitesse).exp())) * TAU).sin()
        * (-temps * chute).exp()
}

fn sort() -> Vec<f32> {
    Atelier::new().rendre(1.1, |a, t| {
        let note = 340.0 + 2600.0 * (-t * 5.5).exp();
        a.avancer(note);
        a.filtre.passe_bande(note * 1.6, 2.0);
        let souffle = a.bruit_filtre();
        (a.sinus() * 0.4 + ((a.phase * 1.5).fract() * 2.0 - 1.0) * 0.15 + souffle * 1.4)
            * (t * 60.0).min(1.0)
            * (-t * 4.0).exp()
    })
}

fn impact() -> Vec<f32> {
    Atelier::passe_bas(900.0).rendre(1.4, |a, t| {
        a.avancer(45.0 + 130.0 * (-t * 16.0).exp());
        a.sinus() * (-t * 5.0).exp()
            + a.bruit_filtre() * 1.3 * (-t * 7.0).exp()
            + a.bruit() * 0.5 * (-t * 45.0).exp()
    })
}

fn carillon() -> Vec<f32> {
    const NOTES: [f32; 6] = [1046.5, 1318.5, 1568.0, 1975.5, 2637.0, 3136.0];
    const CLOCHETTE: [Partiel; 3] = [
        partiel(1.0, 0.25, 2.2),
        partiel(2.76, 0.08, 4.0),
        partiel(5.4, 0.04, 7.0),
    ];
    Atelier::new().rendre(3.0, |_, t| {
        NOTES
            .iter()
            .enumerate()
            .map(|(rang, note)| {
                let depuis = t - rang as f32 * 0.09;
                if depuis < 0.0 {
                    0.0
                } else {
                    frapper(depuis, *note, &CLOCHETTE)
                }
            })
            .sum()
    })
}

fn transplanage() -> Vec<f32> {
    const CLAQUEMENT: f32 = 0.22;
    Atelier::passe_bande(700.0, 0.8).rendre(0.7, |a, t| {
        let (avant, apres) = if t < CLAQUEMENT {
            ((t / CLAQUEMENT).powi(3), 0.0)
        } else {
            (0.0, (-(t - CLAQUEMENT) * 38.0).exp())
        };
        if apres > 0.0 {
            a.avancer(60.0 + 240.0 * apres);
        }
        a.bruit_filtre() * avant * 1.2 + a.bruit() * apres * 0.9 + a.sinus() * apres
    })
}

fn cloche() -> Vec<f32> {
    const BRONZE: [Partiel; 7] = [
        partiel(0.5, 0.3, 0.5),
        partiel(1.0, 0.35, 0.8),
        partiel(1.19, 0.25, 1.0),
        partiel(1.5, 0.15, 1.3),
        partiel(2.0, 0.3, 1.5),
        partiel(2.74, 0.12, 2.4),
        partiel(4.1, 0.1, 4.0),
    ];
    Atelier::new().rendre(5.5, |a, t| {
        frapper(t, 196.0, &BRONZE) + a.bruit() * 0.15 * (-t * 90.0).exp()
    })
}

fn gong() -> Vec<f32> {
    const CORPS: [Partiel; 4] = [
        partiel(1.0, 0.4, 0.6),
        partiel(1.48, 0.3, 0.7),
        partiel(2.13, 0.25, 0.9),
        partiel(2.91, 0.2, 1.1),
    ];
    /// Les aigus d'un gong arrivent après le coup.
    const ECLAT: [Partiel; 3] = [
        partiel(4.37, 0.16, 1.2),
        partiel(6.21, 0.12, 1.5),
        partiel(8.73, 0.08, 1.9),
    ];
    Atelier::new().rendre(6.0, |a, t| {
        let montee = (t * 3.0).min(1.0);
        frapper(t, 82.0, &CORPS)
            + montee * frapper(t, 82.0, &ECLAT)
            + a.bruit() * 0.04 * montee * (-t * 1.6).exp()
    })
}

fn coeur() -> Vec<f32> {
    let battement = |temps: f32| {
        if temps < 0.0 {
            0.0
        } else {
            coup(temps, 52.0, 0.5, 30.0, 17.0)
        }
    };
    Atelier::new().rendre(4.0, |_, t| {
        let temps = t % 1.0;
        battement(temps) + 0.7 * battement(temps - 0.27)
    })
}

fn vent() -> Vec<f32> {
    const DUREE: f32 = 4.5;
    Atelier::new().rendre(DUREE, |a, t| {
        let rafale = (t / DUREE * PI).sin().max(0.0).powi(2);
        a.filtre.passe_bande(300.0 + 700.0 * rafale, 1.4);
        a.bruit_filtre() * rafale * 1.6
    })
}

fn horloge() -> Vec<f32> {
    const ROUAGE: [Partiel; 2] = [partiel(1.0, 0.3, 55.0), partiel(2.3, 0.15, 80.0)];
    Atelier::passe_bande(2300.0, 5.0).rendre(4.0, |a, t| {
        let tic = ((t * 2.0) as u32).is_multiple_of(2);
        let depuis = t % 0.5;
        let choc = a.bruit() * (-depuis * 210.0).exp();
        a.filtre.tic(choc) * 5.0 + frapper(depuis, 900.0 * if tic { 1.0 } else { 0.72 }, &ROUAGE)
    })
}

fn cor() -> Vec<f32> {
    const DUREE: f32 = 3.2;
    // La note part un peu bas et glisse, comme un vrai souffle dans une corne.
    let mut note = 215.0;
    Atelier::passe_bas(1500.0).rendre(DUREE, |a, t| {
        let visee = if t < 0.55 { 220.0 } else { 329.63 };
        if t < 0.001 {
            note = 215.0;
        } else {
            note += 0.0009 * (visee - note);
        }
        a.avancer(note * (1.0 + 0.004 * (t * 5.2 * TAU).sin()));
        a.phase = a.phase.fract();
        let onde = (a.phase * 2.0 - 1.0) * 0.7 + a.sinus() * 0.4;
        a.filtre.tic(onde) * (t * 14.0).min(1.0) * ((DUREE - t) * 2.2).min(1.0)
    })
}

fn tambour() -> Vec<f32> {
    const COUPS: [f32; 9] = [0.0, 0.5, 0.75, 1.0, 2.0, 2.5, 2.75, 3.0, 3.25];
    Atelier::passe_bas(700.0).rendre(4.0, |a, t| {
        let peau = a.bruit_filtre();
        COUPS
            .iter()
            .filter(|debut| t >= **debut)
            .map(|debut| {
                let depuis = t - debut;
                coup(depuis, 62.0, 1.1, 22.0, 6.5) + peau * (-depuis * 28.0).exp()
            })
            .sum()
    })
}

fn orgue() -> Vec<f32> {
    const DUREE: f32 = 5.0;
    const ACCORD: [f32; 5] = [73.42, 146.83, 174.61, 220.0, 311.13];
    const JEUX: [f32; 6] = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0];
    let tuyaux = |t: f32, note: f32| -> f32 {
        JEUX.iter()
            .enumerate()
            .map(|(rang, jeu)| (t * note * jeu * TAU).sin() / (rang as f32 + 1.4))
            .sum()
    };
    Atelier::new().rendre(DUREE, |_, t| {
        ACCORD.iter().map(|note| tuyaux(t, *note)).sum::<f32>()
            * 0.12
            * (t * 9.0).min(1.0)
            * ((DUREE - t) * 1.6).min(1.0)
    })
}

fn hibou() -> Vec<f32> {
    /// Début et durée de chaque cri.
    const CRIS: [(f32, f32); 4] = [(0.0, 0.32), (0.55, 0.16), (0.8, 0.16), (1.1, 0.75)];
    Atelier::passe_bande(420.0, 1.5).rendre(2.4, |a, t| {
        let mut son = 0.0;
        for (debut, duree) in CRIS {
            let avancee = (t - debut) / duree;
            if (0.0..1.0).contains(&avancee) {
                let arc = (avancee * PI).sin();
                let force = arc.powf(0.7);
                a.avancer(372.0 + 26.0 * arc);
                son = a.sinus() * force
                    + 0.18 * (a.phase * 2.0 * TAU).sin() * force
                    + a.bruit_filtre() * 0.25 * force;
            }
        }
        son
    })
}

fn tension() -> Vec<f32> {
    const DUREE: f32 = 5.0;
    Atelier::new().rendre(DUREE, |a, t| {
        let avancee = t / DUREE;
        a.filtre.passe_bas(200.0 + 5000.0 * avancee * avancee);
        // Cinq cordes presque à l'unisson, qui montent ensemble.
        let mut cordes = 0.0;
        for corde in 0..5 {
            let note = 55.0 * (1.0 + 0.008 * corde as f32);
            cordes += ((t * note + 27.5 * avancee * t).fract() * 2.0 - 1.0) * 0.2;
        }
        let souffle = a.bruit() * 0.35 * avancee;
        a.filtre.tic(cordes + souffle) * (0.1 + avancee * avancee) * ((DUREE - t) * 25.0).min(1.0)
    })
}
