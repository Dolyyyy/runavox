//! L'esprit derrière la voix : ce qu'on vient de dire revient à l'envers, comme une aspiration.
//!
//! Deux morceaux de voix se relaient, lus à rebours, chacun fondu dans le suivant. Leurs fenêtres
//! font toujours 1 ensemble : pas de trou ni de clic, même quand la longueur change.
use super::{Effet, filtre::Biquad, retard::LigneRetard, suiveur::Suiveur};
use crate::{
    genres::reglages,
    unites::{Decibels, FREQUENCE, Hertz, Millisecondes},
};
use std::f32::consts::{PI, TAU};

/// Plus long morceau permis par les réglages. On relit jusqu'à deux fois plus loin.
const LONGUEUR_MAX: Millisecondes = Millisecondes(1200.0);
/// Des graves à l'envers grondent sans rien évoquer.
const COUPE_GRAVES: Hertz = Hertz(300.0);
/// Couleur la plus sombre, en hertz, et facteur jusqu'à la plus claire : 4,5 kHz au milieu.
const SOMBRE: f32 = 1500.0;
const ETENDUE: f32 = 9.0;
/// Plus forte baisse pendant qu'on parle. L'esprit remonte dans les pauses : c'est là qu'il donne
/// le frisson, et sinon ses syllabes couvrent les nôtres.
const EFFACEMENT_MAX: Decibels = Decibels(-18.0);
/// Filtres passe-tout de la brume, en échantillons : de 30 à 90 ms, assez pour noyer une syllabe.
const BRUME: [usize; 4] = [1447, 2111, 3001, 4211];
const DIFFUSION: f32 = 0.6;
/// Volume de voix auquel l'effacement est à moitié fait.
const PAROLE: f32 = 0.025;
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

/// Étale les syllabes en un nuage, sans changer leur timbre.
struct Brume([LigneRetard; BRUME.len()]);

impl Brume {
    fn tic(&mut self, mut x: f32) -> f32 {
        for (ligne, retard) in self.0.iter_mut().zip(BRUME) {
            let ancien = ligne.lire(retard as f32);
            let nouveau = x - ancien * DIFFUSION;
            ligne.ecrire(nouveau);
            x = ancien + nouveau * DIFFUSION;
        }
        x
    }
}

pub(super) struct Inverse {
    reglages: reglages::Inverse,
    brume: Brume,
    ligne: LigneRetard,
    morceaux: [Morceau; 2],
    /// Lequel des deux a commencé en dernier.
    dernier: usize,
    coupe_graves: Biquad,
    /// Le second, plus haut, retient les sifflantes, qui crachotent à l'envers.
    voiles: [Voile; 2],
    parole: Suiveur,
}

impl Effet for Inverse {
    type Reglages = reglages::Inverse;

    fn new(reglages: &reglages::Inverse) -> Self {
        let mut coupe_graves = Biquad::default();
        coupe_graves.passe_haut(COUPE_GRAVES);
        let demi = demi_longueur(reglages.duree);
        let mut effet = Self {
            reglages: *reglages,
            brume: Brume(BRUME.map(LigneRetard::new)),
            ligne: LigneRetard::pour(Millisecondes(2.0 * LONGUEUR_MAX.0)),
            morceaux: [Morceau {
                age: 0,
                montee: demi,
                descente: demi,
            }; 2],
            dernier: 0,
            coupe_graves,
            voiles: Default::default(),
            // Attaque de 10 ms, relâchement de 150 ms : une pause entre deux phrases est courte.
            parole: Suiveur::new(1.0 / (0.01 * FREQUENCE), 1.0 / (0.15 * FREQUENCE)),
        };
        effet.morceaux[1].age = demi;
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Inverse) {
        self.reglages = *reglages;
        let coupure = SOMBRE * ETENDUE.powf(reglages.couleur.0);
        self.voiles[0].regler(Hertz(coupure));
        self.voiles[1].regler(Hertz((coupure * 1.6).min(15_000.0)));
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        for x in bloc {
            let envers = self.relire(*x);
            let parole = self.parole.suivre(*x);
            let brume = self.brume.tic(envers);
            let esprit = envers + (brume - envers) * self.reglages.brume.0;
            let esprit = esprit * RATTRAPAGE * self.presence(parole).gain();
            *x = *x * (1.0 - 0.5 * force * force) + esprit * force;
        }
    }
}

impl Inverse {
    /// Volume laissé à l'esprit selon la force de la parole.
    fn presence(&self, parole: f32) -> Decibels {
        Decibels(EFFACEMENT_MAX.0 * self.reglages.effacement.0 * parole / (parole + PAROLE))
    }

    /// Range la voix, et rend ce qu'on en relit à l'envers.
    fn relire(&mut self, x: f32) -> f32 {
        let demi = demi_longueur(self.reglages.duree);
        let brut: f32 = self
            .morceaux
            .iter()
            .map(|m| self.ligne.lire(m.retard()) * m.fenetre())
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
        let [voile, voile_haut] = &mut self.voiles;
        let envers = voile_haut.tic(voile.tic(brut));
        let entree = self.coupe_graves.tic(x);
        self.ligne
            .ecrire(entree + envers * self.reglages.repetitions.0);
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
        let mut effet = effet(1000.0, 0.0);
        let mut son = montee(1.0);
        son.resize(echantillons(1.6), 0.0);
        let envers: Vec<f32> = son.iter().map(|x| effet.relire(*x)).collect();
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
            let somme: f32 = effet.morceaux.iter().map(Morceau::fenetre).sum();
            assert!((somme - 1.0).abs() < 1e-3, "{i} : {somme}");
        }
    }

    #[test]
    fn l_esprit_remonte_dans_les_pauses() {
        let mut effet = effet(560.0, 0.0);
        let bruit = |i: usize| ((i * 7919) % 1000) as f32 / 1000.0 - 0.5;
        let part = |effet: &Inverse| effet.presence(effet.parole.niveau).0;
        let mut bloc: Vec<f32> = (0..echantillons(1.0)).map(bruit).collect();
        effet.traiter(&mut bloc);
        assert!(part(&effet) < -8.0);
        let mut silence = vec![0.0; echantillons(0.5)];
        effet.traiter(&mut silence);
        assert!(part(&effet) > -5.0);
        assert!(volume(&silence[..echantillons(0.4)]) > -35.0);
    }

    #[test]
    fn la_brume_etale_sans_changer_le_volume() {
        let mut brume = Brume(BRUME.map(LigneRetard::new));
        let mut son = montee(0.1);
        son.resize(echantillons(2.0), 0.0);
        let sortie: Vec<f32> = son.iter().map(|x| brume.tic(*x)).collect();
        let energie = |son: &[f32]| son.iter().map(|x| x * x).sum::<f32>();
        let ecart = energie(&sortie) / energie(&son);
        assert!((0.9..1.1).contains(&ecart), "{ecart}");
        let apres = energie(&sortie[echantillons(0.1)..]) / energie(&sortie);
        assert!(apres > 0.5, "{apres}");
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
