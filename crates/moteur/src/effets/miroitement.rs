//! Résonance dont chaque écho monte d'une octave : une traînée de lumière derrière la voix.
use super::{
    Effet,
    effacement::Effacement,
    octave::Octave,
    retard::LigneRetard,
    reverberation::{Lieu, PAS, Reverberation, approcher},
};
use crate::{
    genres::reglages,
    unites::{Decibels, Hertz, Millisecondes, Part},
};

/// La lumière n'a pas de graves.
const COUPE_GRAVES: Hertz = Hertz(280.0);
/// Un peu de vide entre la voix et sa traînée, pour que les mots restent nets.
const DISTANCE: Millisecondes = Millisecondes(35.0);
/// Part de la traînée renvoyée une octave plus haut quand l'éclat est au maximum.
const RETOUR_MAX: f32 = 0.8;
/// Les octaves s'ajoutent à la traînée : sans cela, elle couvrirait la voix.
const VOLUME: f32 = 0.38;
/// Plus forte baisse de la traînée pendant qu'on parle.
const EFFACEMENT_MAX: Decibels = Decibels(-14.0);

pub(super) struct Miroitement {
    reglages: reglages::Miroitement,
    avant: LigneRetard,
    reverberation: Reverberation,
    octave: Octave,
    effacement: Effacement,
    /// Traînée montée d'une octave, à renvoyer dans le lieu.
    retour: f32,
    taille: Part,
}

impl Effet for Miroitement {
    type Reglages = reglages::Miroitement;

    fn new(reglages: &reglages::Miroitement) -> Self {
        let mut effet = Self {
            reglages: *reglages,
            avant: LigneRetard::pour(DISTANCE),
            reverberation: Reverberation::new(&Lieu::new(reglages.taille, reglages.clarte)),
            octave: Octave::new(),
            effacement: Effacement::new(EFFACEMENT_MAX),
            retour: 0.0,
            taille: reglages.taille,
        };
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Miroitement) {
        self.reglages = *reglages;
        self.reverberation.regler(COUPE_GRAVES, reglages.clarte);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        let retour = self.reglages.eclat.0 * RETOUR_MAX;
        for bloc in bloc.chunks_mut(PAS) {
            approcher(&mut self.taille.0, self.reglages.taille.0, bloc.len());
            let lieu = Lieu::new(self.taille, self.reglages.clarte);
            self.reverberation.preparer(&lieu, bloc.len());
            for x in bloc {
                self.avant.ecrire(*x);
                let entree = self.avant.lire(DISTANCE.echantillons()) + self.retour * retour;
                let trainee = self.reverberation.tic(entree, &lieu);
                // Arrondi : quoi qu'on règle, la boucle ne peut pas s'emballer.
                self.retour = self.octave.tic(trainee).tanh();
                let presence = self.effacement.tic(*x, self.reglages.effacement);
                *x = *x * (1.0 - 0.4 * force) + trainee * VOLUME * force * presence;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effets::tests::{echantillons, note, volume, volume_a};

    fn trainee(eclat: f32) -> Vec<f32> {
        let mut effet = Miroitement::new(&reglages::Miroitement {
            force: Part(1.0),
            taille: Part(0.8),
            eclat: Part(eclat),
            clarte: Part(0.8),
            effacement: Part(0.0),
        });
        let mut son = note(400.0, 0.3);
        son.resize(echantillons(6.0), 0.0);
        effet.traiter(&mut son);
        son
    }

    #[test]
    fn la_trainee_monte_d_octave_en_octave() {
        let (avec, sans) = (trainee(1.0), trainee(0.0));
        let fin = echantillons(0.6)..echantillons(1.6);
        for octave in [800.0, 1600.0] {
            // Les morceaux relus deux fois plus vite élargissent un peu la note.
            let fort = |son: &[f32]| {
                (-6..=6)
                    .map(|k| volume_a(&son[fin.clone()], octave + k as f32 * 2.0))
                    .fold(f32::MIN, f32::max)
            };
            assert!(fort(&avec) > fort(&sans) + 20.0, "{octave}");
        }
    }

    #[test]
    fn la_trainee_s_eteint_meme_a_plein_eclat() {
        let son = trainee(1.0);
        let debut = volume(&son[echantillons(0.5)..echantillons(1.0)]);
        let fin = volume(&son[echantillons(5.0)..]);
        assert!(fin < debut - 30.0, "{debut} puis {fin}");
    }
}
