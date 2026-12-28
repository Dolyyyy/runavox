//! L'esprit derrière la voix : ce qu'on vient de dire revient à l'envers, comme une aspiration.
//!
//! Deux morceaux de voix se relaient, lus à rebours, chacun fondu dans le suivant. Leurs fenêtres
//! font toujours 1 ensemble : pas de trou ni de clic, même quand la longueur change. Un second
//! relais, décalé d'un quart de tour, comble les creux : on n'entend plus le rythme des morceaux.
use super::{
    Effet,
    diffusion::Diffusion,
    douceur::Douceur,
    effacement::Effacement,
    filtre::{Biquad, Cote},
    retard::LigneRetard,
};
use crate::{
    genres::reglages,
    unites::{Decibels, FREQUENCE, Hertz, Millisecondes, Part},
};
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

/// Plus long morceau permis par les réglages. On relit jusqu'à deux fois plus loin.
const LONGUEUR_MAX: Millisecondes = Millisecondes(1200.0);
/// Des graves à l'envers grondent sans rien évoquer.
const COUPE_GRAVES: Hertz = Hertz(300.0);
/// Couleur la plus sombre, en hertz, et facteur jusqu'à la plus claire : 4,5 kHz au milieu.
const SOMBRE: f32 = 1500.0;
const ETENDUE: f32 = 9.0;
/// Air ajouté quand la couleur est au bout, côté cristallin.
const AIR: Hertz = Hertz(6000.0);
const AIR_MAX: Decibels = Decibels(9.0);
/// L'esprit chante les voyelles et laisse les consonnes à la voix.
const AIGUS_PERMIS: Part = Part(0.06);
/// Plus forte baisse pendant qu'on parle. L'esprit remonte dans les pauses : c'est là qu'il donne
/// le frisson, et sinon ses syllabes couvrent les nôtres.
const EFFACEMENT_MAX: Decibels = Decibels(-18.0);
/// Durée de la brume : assez pour noyer une syllabe.
const BRUME: Millisecondes = Millisecondes(450.0);
/// Rend aux morceaux filtrés à peu près le volume de la voix.
const RATTRAPAGE: f32 = 2.4;

/// Un morceau de voix lu à rebours.
#[derive(Clone, Copy, Default)]
struct Morceau {
    age: usize,
    /// Longueur de la montée et de la descente de la fenêtre.
    montee: usize,
    descente: usize,
}

impl Morceau {
    fn fenetre(&self) -> f32 {
        let place = if self.age < self.montee {
            self.age as f32 / self.montee as f32 - 1.0
        } else if self.age < self.montee + self.descente {
            (self.age - self.montee) as f32 / self.descente as f32
        } else {
            return 0.0;
        };
        0.5 + 0.5 * (PI * place).cos()
    }

    /// On recule d'un échantillon pendant que le présent avance d'autant.
    fn retard(&self) -> f32 {
        (2 * self.age + 1) as f32
    }
}

/// Adoucit les aigus de 6 dB par octave.
#[derive(Default)]
struct Voile {
    vitesse: f32,
    memoire: f32,
}

impl Voile {
    fn regler(&mut self, coupure: Hertz) {
        self.vitesse = 1.0 - (-TAU * coupure.pas()).exp();
    }

    fn tic(&mut self, x: f32) -> f32 {
        self.memoire += (x - self.memoire) * self.vitesse;
        self.memoire
    }
}

/// Deux morceaux qui se passent le relais.
struct Relais {
    morceaux: [Morceau; 2],
    /// Lequel des deux a commencé en dernier.
    dernier: usize,
}

impl Relais {
    /// `avance` : âge du morceau en cours au départ, pour décaler les relais entre eux.
    fn new(demi: usize, avance: usize) -> Self {
        let morceau = |age| Morceau {
            age,
            montee: demi,
            descente: demi,
        };
        Self {
            morceaux: [morceau(avance), morceau(demi + avance)],
            dernier: 0,
        }
    }

    fn tic(&mut self, ligne: &LigneRetard, demi: usize) -> f32 {
        let lu = self
            .morceaux
            .iter()
            .map(|m| ligne.lire(m.retard()) * m.fenetre())
            .sum();
        for morceau in &mut self.morceaux {
            morceau.age += 1;
        }
        let dernier = self.morceaux[self.dernier];
        if dernier.age >= dernier.montee {
            self.dernier = 1 - self.dernier;
            self.morceaux[self.dernier] = Morceau {
                age: 0,
                montee: dernier.descente,
                descente: demi,
            };
        }
        lu
    }
}

pub(super) struct Inverse {
    reglages: reglages::Inverse,
    brume: Diffusion<5>,
    ligne: LigneRetard,
    relais: [Relais; 2],
    coupe_graves: Biquad,
    /// Le second, plus haut, retient les sifflantes, qui crachotent à l'envers.
    voiles: [Voile; 2],
    air: Biquad,
    douceur: Douceur,
    effacement: Effacement,
}

impl Effet for Inverse {
    type Reglages = reglages::Inverse;

    fn new(reglages: &reglages::Inverse) -> Self {
        let mut coupe_graves = Biquad::default();
        coupe_graves.passe_haut(COUPE_GRAVES);
        let demi = demi_longueur(reglages.duree);
        let mut effet = Self {
            reglages: *reglages,
            brume: Diffusion::new(BRUME, 1.0, 0x0B5C_0DE1),
            ligne: LigneRetard::pour(Millisecondes(2.0 * LONGUEUR_MAX.0)),
            relais: [Relais::new(demi, 0), Relais::new(demi, demi / 2)],
            coupe_graves,
            voiles: Default::default(),
            air: Biquad::default(),
            douceur: Douceur::new(AIGUS_PERMIS),
            effacement: Effacement::new(EFFACEMENT_MAX),
        };
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Inverse) {
        self.reglages = *reglages;
        let coupure = SOMBRE * ETENDUE.powf(reglages.couleur.0);
        self.voiles[0].regler(Hertz(coupure));
        self.voiles[1].regler(Hertz((coupure * 1.6).min(15_000.0)));
        let cristal = (2.0 * reglages.couleur.0 - 1.0).max(0.0);
        self.air
            .plateau(AIR, Decibels(AIR_MAX.0 * cristal), Cote::Aigus);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        for x in bloc {
            let envers = self.relire(*x);
            let presence = self.effacement.tic(*x, self.reglages.effacement);
            let brume = self.brume.tic(envers, 1.0)[0];
            let esprit = envers + (brume - envers) * self.reglages.brume.0;
            let esprit = self.air.tic(esprit) * RATTRAPAGE * presence;
            *x = *x * (1.0 - 0.5 * force * force) + esprit * force;
        }
    }
}

impl Inverse {
    /// Range la voix, et rend ce qu'on en relit à l'envers.
    fn relire(&mut self, x: f32) -> f32 {
        let demi = demi_longueur(self.reglages.duree);
        let brut: f32 = self
            .relais
            .iter_mut()
            .map(|relais| relais.tic(&self.ligne, demi))
            .sum();
        let brut = brut * FRAC_1_SQRT_2;
        let [voile, voile_haut] = &mut self.voiles;
        let envers = voile_haut.tic(voile.tic(brut));
        let entree = self.douceur.tic(self.coupe_graves.tic(x));
        // Les deux relais relisent parfois le même instant : ensemble ils ne doivent pas dépasser 1,
        // sinon les répétitions s'emballent.
        let repetition = envers * FRAC_1_SQRT_2 * self.reglages.repetitions.0;
        self.ligne.ecrire(entree + repetition);
        envers
    }
}

fn demi_longueur(duree: Millisecondes) -> usize {
    ((duree.0.min(LONGUEUR_MAX.0) * 0.5 * FREQUENCE / 1000.0) as usize).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        effets::tests::{echantillons, volume},
        genres::{Genre, Reglages},
    };

    fn effet(duree: f32, repetitions: f32) -> Inverse {
        let Reglages::Inverse(r) = Genre::Inverse.typer(&[1.0, duree, 0.5, repetitions, 0.6, 0.0])
        else {
            unreachable!()
        };
        Inverse::new(&r)
    }

    /// Note qui monte de 500 à 3000 Hz pendant `duree` secondes.
    fn montee(duree: f32) -> Vec<f32> {
        let mut phase = 0.0f32;
        (0..echantillons(duree))
            .map(|i| {
                phase += (500.0 + 2500.0 * i as f32 / echantillons(duree) as f32) / FREQUENCE;
                0.3 * (phase * TAU).sin()
            })
            .collect()
    }

    /// Fréquence moyenne d'après les passages par zéro.
    fn frequence(son: &[f32]) -> f32 {
        let passages = son.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        passages as f32 * FREQUENCE / son.len() as f32
    }

    #[test]
    fn ce_qui_monte_redescend() {
        // Un seul morceau à la fois au milieu de sa fenêtre : on y entend la montée à l'envers.
        let demi = echantillons(0.5);
        let mut relais = Relais::new(demi, 0);
        let mut ligne = LigneRetard::pour(Millisecondes(2000.0));
        let mut son = montee(1.0);
        son.resize(echantillons(1.6), 0.0);
        let envers: Vec<f32> = son
            .iter()
            .map(|x| {
                let lu = relais.tic(&ligne, demi);
                ligne.ecrire(*x);
                lu
            })
            .collect();
        // Le morceau parti à 1 s relit la montée depuis sa fin.
        let tot = frequence(&envers[echantillons(1.1)..echantillons(1.2)]);
        let tard = frequence(&envers[echantillons(1.4)..echantillons(1.5)]);
        assert!(tot > tard + 300.0, "{tot} puis {tard}");
    }

    #[test]
    fn les_fenetres_font_toujours_un() {
        let mut effet = effet(560.0, 0.0);
        for i in 0..echantillons(4.0) {
            if i == echantillons(1.0) {
                effet.reglages.duree = Millisecondes(1200.0);
            }
            if i == echantillons(2.5) {
                effet.reglages.duree = Millisecondes(200.0);
            }
            effet.relire(0.0);
            for relais in &effet.relais {
                let somme: f32 = relais.morceaux.iter().map(Morceau::fenetre).sum();
                assert!((somme - 1.0).abs() < 1e-3, "{i} : {somme}");
            }
        }
    }

    #[test]
    fn l_esprit_remonte_dans_les_pauses() {
        let mut effet = effet(560.0, 0.0);
        let bruit = |i: usize| ((i * 7919) % 1000) as f32 / 1000.0 - 0.5;
        let part = |effet: &Inverse| effet.effacement.baisse(effet.reglages.effacement).0;
        let mut bloc: Vec<f32> = (0..echantillons(1.0)).map(bruit).collect();
        effet.traiter(&mut bloc);
        assert!(part(&effet) < -8.0);
        let mut silence = vec![0.0; echantillons(0.5)];
        effet.traiter(&mut silence);
        assert!(part(&effet) > -5.0);
        assert!(volume(&silence[..echantillons(0.4)]) > -35.0);
    }

    #[test]
    fn les_repetitions_finissent_par_s_eteindre() {
        let mut effet = effet(400.0, 0.8);
        let mut son = montee(1.0);
        son.resize(echantillons(12.0), 0.0);
        effet.traiter(&mut son);
        let volumes =
            [2.0, 6.0, 11.0].map(|t| volume(&son[echantillons(t)..echantillons(t + 0.9)]));
        assert!(
            volumes[0] > volumes[1] + 10.0 && volumes[1] > volumes[2] + 10.0,
            "{volumes:?}"
        );
    }
}
