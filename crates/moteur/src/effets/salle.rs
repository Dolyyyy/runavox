//! Résonance d'un lieu : huit échos qui se renvoient les uns aux autres, plus les premiers
//! rebonds sur les murs, qui donnent la taille de la pièce.
use super::{Effet, filtre::Biquad, phase::Phase, retard::LigneRetard};
use crate::{
    genres::reglages,
    unites::{FREQUENCE, Hertz, Millisecondes},
};

const LIGNES: usize = 8;
/// Durées des huit échos, en secondes. Sans rapport simple entre elles, sinon la salle sonne creux.
const DUREES: [f32; LIGNES] = [
    0.0231, 0.0293, 0.0347, 0.0419, 0.0473, 0.0541, 0.0617, 0.0713,
];
/// Agrandissement maximal des échos, avec de la marge pour leur balancement.
const ETIREMENT_MAX: f32 = 1.4;
/// Filtres passe-tout qui étalent les attaques, en échantillons.
const DIFFUSEURS: [usize; 4] = [142, 107, 379, 277];
const DIFFUSION: f32 = 0.62;
/// Premiers rebonds sur les murs : durée en secondes et force.
const REBONDS: [(f32, f32); 5] = [
    (0.0043, 0.5),
    (0.0117, -0.42),
    (0.0191, 0.36),
    (0.0283, -0.3),
    (0.0397, 0.25),
];
/// Les graves ne résonnent pas : ils rendraient la voix boueuse.
const COUPE_GRAVES: Hertz = Hertz(140.0);
/// Les échos bougent un peu, sinon la queue sonne métallique.
const BALANCEMENT: (Hertz, f32) = (Hertz(0.6), 7.0);
/// Nombre d'échantillons entre deux calculs de la taille.
const PAS: usize = 32;

pub(super) struct Salle {
    reglages: reglages::Salle,
    avant: LigneRetard,
    diffuseurs: [LigneRetard; DIFFUSEURS.len()],
    echos: [LigneRetard; LIGNES],
    /// Ce que chaque écho a perdu d'aigus.
    etouffes: [f32; LIGNES],
    coupe_graves: Biquad,
    coupe_aigus: Biquad,
    balancement: Phase,
    /// Taille et distance en cours, qui rejoignent doucement les réglages.
    taille: f32,
    distance: f32,
}

/// Dimensions du lieu, pour quelques échantillons.
struct Lieu {
    retards: [f32; LIGNES],
    pertes: [f32; LIGNES],
    rebonds: [(f32, f32); REBONDS.len()],
    entree: f32,
    volume: f32,
}

impl Lieu {
    fn new(taille: f32) -> Self {
        let etirement = 0.22 + 1.1 * taille;
        // Temps pour perdre 60 dB : de 0,16 s (placard) à 5 s (cathédrale).
        let duree = 0.16 * 32f32.powf(taille);
        let pertes = DUREES.map(|d| 10f32.powf(-3.0 * d * etirement / duree));
        Self {
            retards: DUREES.map(|d| d * etirement * FREQUENCE),
            pertes,
            rebonds: REBONDS.map(|(d, force)| (d * (0.15 + 1.5 * taille) * FREQUENCE, force)),
            // Une grande salle dure plus longtemps, elle ne doit pas être plus forte pour autant.
            entree: (1.0 - pertes[4] * pertes[4]).sqrt(),
            volume: 1.5 - 0.65 * taille,
        }
    }
}

impl Effet for Salle {
    type Reglages = reglages::Salle;

    fn new(reglages: &reglages::Salle) -> Self {
        let mut salle = Self {
            reglages: *reglages,
            avant: LigneRetard::pour(Millisecondes(250.0)),
            diffuseurs: DIFFUSEURS.map(LigneRetard::new),
            echos: DUREES.map(|d| LigneRetard::new((d * ETIREMENT_MAX * FREQUENCE) as usize + 64)),
            etouffes: [0.0; LIGNES],
            coupe_graves: Biquad::default(),
            coupe_aigus: Biquad::default(),
            balancement: Phase::default(),
            taille: reglages.taille.0,
            distance: reglages.distance.0,
        };
        salle.regler(reglages);
        salle
    }

    fn regler(&mut self, reglages: &reglages::Salle) {
        self.reglages = *reglages;
        self.coupe_graves.passe_haut(COUPE_GRAVES);
        self.coupe_aigus
            .passe_bas(2600.0 + 9000.0 * reglages.clarte.0);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        let amorti = 0.62 - 0.52 * self.reglages.clarte.0;
        for bloc in bloc.chunks_mut(PAS) {
            self.taille += 0.01 * (self.reglages.taille.0 - self.taille);
            self.distance += 0.01 * (self.reglages.distance.0 - self.distance);
            let lieu = Lieu::new(self.taille);
            for x in bloc {
                let resonance = self.resonner(*x, &lieu, amorti);
                *x = *x * (1.0 - 0.5 * force) + resonance * force * lieu.volume;
            }
        }
    }
}

impl Salle {
    fn resonner(&mut self, x: f32, lieu: &Lieu, amorti: f32) -> f32 {
        self.avant.ecrire(x);
        let retardee = self
            .avant
            .lire(Millisecondes(self.distance).echantillons() + 2.0);
        let filtree = self.coupe_aigus.tic(self.coupe_graves.tic(retardee));
        let rebonds: f32 = lieu
            .rebonds
            .iter()
            .map(|(retard, force)| self.avant.lire(retard + 2.0) * force)
            .sum();
        let entree = self.diffuser(filtree) * lieu.entree;
        self.echo(entree, lieu, amorti) * 0.75 + rebonds * 0.45
    }

    /// Étale une attaque en nuage, sans changer son timbre.
    fn diffuser(&mut self, mut x: f32) -> f32 {
        for (ligne, retard) in self.diffuseurs.iter_mut().zip(DIFFUSEURS) {
            let ancien = ligne.lire(retard as f32);
            let nouveau = x - ancien * DIFFUSION;
            ligne.ecrire(nouveau);
            x = ancien + nouveau * DIFFUSION;
        }
        x
    }

    /// Un tour du réseau d'échos : chacun renvoie un peu de lui-même à tous les autres.
    fn echo(&mut self, entree: f32, lieu: &Lieu, amorti: f32) -> f32 {
        self.balancement.avancer(BALANCEMENT.0);
        let balancement = self.balancement.sinus() * BALANCEMENT.1;
        for i in 0..LIGNES {
            let ecart = if i % 3 == 0 { balancement } else { 0.0 };
            let lu = self.echos[i].lire(lieu.retards[i] + ecart + 8.0) * lieu.pertes[i];
            self.etouffes[i] = lu + (self.etouffes[i] - lu) * amorti;
        }
        let somme: f32 = self.etouffes.iter().sum();
        let mut sortie = 0.0;
        for (i, (echo, etouffe)) in self.echos.iter_mut().zip(self.etouffes).enumerate() {
            let signe_entree = if i & 1 == 0 { 1.0 } else { -1.0 };
            let signe_sortie = if i & 2 == 0 { 1.0 } else { -1.0 };
            echo.ecrire(entree * signe_entree + etouffe - somme * 0.25);
            sortie += etouffe * signe_sortie;
        }
        sortie
    }
}
