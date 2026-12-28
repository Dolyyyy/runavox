//! Résonance d'un lieu : les premiers rebonds sur les murs, qui donnent la taille de la pièce, puis
//! la réverbération.
use super::{
    Effet,
    effacement::Effacement,
    filtre::Biquad,
    rampe::Rampe,
    retard::LigneRetard,
    reverberation::{Lieu, PAS, Reverberation, approcher},
};
use crate::{
    genres::reglages,
    unites::{Decibels, FREQUENCE, Hertz, Millisecondes, Part},
};

/// Premiers rebonds sur les murs : durée en secondes et force.
const REBONDS: [(f32, f32); 5] = [
    (0.0053, 0.42),
    (0.0117, -0.4),
    (0.0197, 0.36),
    (0.0289, -0.3),
    (0.0397, 0.25),
];
/// Une copie très proche de la voix la creuse et la fait sonner comme dans un tuyau : les rebonds
/// attendent une part de la distance des murs, et le mur garde les aigus.
const AVANCE_DES_REBONDS: f32 = 0.35;
const COUPE_AIGUS: Hertz = Hertz(5500.0);
/// Plus forte baisse de la résonance pendant qu'on parle.
const EFFACEMENT_MAX: Decibels = Decibels(-12.0);

/// Éloignement des murs, par rapport à celui de [`REBONDS`].
fn eloignement(taille: Part) -> f32 {
    0.15 + 1.5 * taille.0
}

pub(super) struct Salle {
    reglages: reglages::Salle,
    avant: LigneRetard,
    /// Les rebonds aussi laissent les graves à la voix.
    coupe_graves: Biquad,
    coupe_aigus: Biquad,
    effacement: Effacement,
    reverberation: Reverberation,
    /// Taille et distance en cours, qui rejoignent doucement les réglages.
    taille: Part,
    distance: Millisecondes,
    retard: Rampe,
    murs: Rampe,
}

impl Effet for Salle {
    type Reglages = reglages::Salle;

    fn new(reglages: &reglages::Salle) -> Self {
        let mut salle = Self {
            reglages: *reglages,
            avant: LigneRetard::pour(Millisecondes(250.0)),
            coupe_graves: Biquad::default(),
            coupe_aigus: Biquad::default(),
            effacement: Effacement::new(EFFACEMENT_MAX),
            reverberation: Reverberation::new(&Lieu::new(reglages.taille, reglages.clarte)),
            taille: reglages.taille,
            distance: reglages.distance,
            retard: Rampe::new(reglages.distance.echantillons()),
            murs: Rampe::new(eloignement(reglages.taille)),
        };
        salle.coupe_aigus.passe_bas(COUPE_AIGUS);
        salle.regler(reglages);
        salle
    }

    fn regler(&mut self, reglages: &reglages::Salle) {
        self.reglages = *reglages;
        self.coupe_graves.passe_haut(reglages.graves);
        self.reverberation.regler(reglages.graves, reglages.clarte);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        for bloc in bloc.chunks_mut(PAS) {
            let lieu = self.preparer(bloc.len());
            let volume = force * (1.4 - 0.7 * self.taille.0);
            for x in bloc {
                self.avant.ecrire(self.coupe_graves.tic(*x));
                let retard = self.retard.tic();
                let retardee = self.avant.lire(retard + 2.0);
                let presence = self.effacement.tic(*x, self.reglages.effacement);
                let queue = self.reverberation.tic(retardee, &lieu) * presence;
                let rebonds = self.rebondir(retard * AVANCE_DES_REBONDS);
                *x = *x * (1.0 - 0.5 * force) + (queue * 0.75 + rebonds * 0.4) * volume;
            }
        }
    }
}

impl Salle {
    /// Rapproche le lieu de celui qu'on demande, pour les `longueur` échantillons qui viennent.
    fn preparer(&mut self, longueur: usize) -> Lieu {
        approcher(&mut self.taille.0, self.reglages.taille.0, longueur);
        approcher(&mut self.distance.0, self.reglages.distance.0, longueur);
        self.retard.viser(self.distance.echantillons(), longueur);
        self.murs.viser(eloignement(self.taille), longueur);
        let lieu = Lieu::new(self.taille, self.reglages.clarte);
        self.reverberation.preparer(&lieu, longueur);
        lieu
    }

    fn rebondir(&mut self, avance: f32) -> f32 {
        let eloignement = self.murs.tic() * FREQUENCE;
        let rebonds = REBONDS
            .iter()
            .map(|(duree, force)| self.avant.lire(duree * eloignement + avance + 2.0) * force)
            .sum();
        self.coupe_aigus.tic(rebonds)
    }
}
