//! Un grain : une période de la voix, fenêtrée, posée sur la sortie.
use super::anneau::Anneau;
use std::f32::consts::PI;

/// Une période prête à être posée.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grain {
    pub centre: f64,
    /// Longueur de la montée et de la descente. La montée d'un grain a la longueur de la descente
    /// du précédent : le volume ne se creuse pas quand on passe d'une voyelle à une consonne.
    pub montee: f32,
    pub descente: f32,
    pub gain: f32,
    /// Distance jusqu'au grain suivant.
    pub pas: f32,
}

/// La voix qu'on découpe : ses aigus sont à part, voir [`Air`](super::air::Air).
#[derive(Clone, Copy)]
pub(super) struct Source<'a> {
    pub voix: &'a Anneau,
    pub aigus: &'a Anneau,
}

/// Ce qu'on lit pour remplir un grain.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lecture {
    pub repere: f64,
    /// Période voisine fondue dans la première, et sa part : la voix glisse d'une période à l'autre
    /// au lieu d'en répéter ou d'en sauter une d'un coup.
    pub voisin: Option<(f64, f32)>,
    /// Vitesse de lecture : au-dessus de 1, un corps plus petit.
    pub etirement: f32,
    /// Part des aigus mis de côté qu'on reprend avec la période.
    pub chantant: f32,
}

impl Lecture {
    fn a(&self, source: Source, distance: f32) -> f32 {
        let ecart = (distance * self.etirement) as f64;
        let lire = |repere: f64| {
            let voix = source.voix.entre(repere + ecart);
            if self.chantant > 0.0 {
                voix + self.chantant * source.aigus.entre(repere + ecart)
            } else {
                voix
            }
        };
        let valeur = lire(self.repere);
        match self.voisin {
            Some((repere, part)) => valeur + part * (lire(repere) - valeur),
            None => valeur,
        }
    }
}

/// Demi-fenêtre de Hann parcourue échantillon par échantillon, sans recalculer de cosinus.
struct Fenetre {
    cosinus: f32,
    sinus: f32,
    pas: (f32, f32),
}

impl Fenetre {
    /// `distance` au centre du grain, et sens du parcours donné par le signe de `longueur`.
    fn new(distance: f32, longueur: f32) -> Self {
        let (sinus, cosinus) = (PI * distance / longueur).sin_cos();
        let (pas_sinus, pas_cosinus) = (PI / longueur).sin_cos();
        Self {
            cosinus,
            sinus,
            pas: (pas_cosinus, pas_sinus),
        }
    }

    fn tic(&mut self) -> f32 {
        let hauteur = 0.5 + 0.5 * self.cosinus;
        let (cosinus, sinus) = (self.cosinus, self.sinus);
        self.cosinus = cosinus * self.pas.0 - sinus * self.pas.1;
        self.sinus = sinus * self.pas.0 + cosinus * self.pas.1;
        hauteur
    }
}

impl Grain {
    /// Ajoute le grain à la sortie, `retard` échantillons plus loin. Ce qui tomberait avant `depuis`
    /// est déjà sorti.
    pub fn poser(
        &self,
        lecture: &Lecture,
        retard: i64,
        depuis: i64,
        source: Source,
        sortie: &mut Anneau,
    ) {
        let debut = ((self.centre - self.montee as f64).ceil() as i64).max(depuis - retard);
        let milieu = (self.centre.ceil() as i64).max(debut);
        let fin = (self.centre + self.descente as f64).floor() as i64 + 1;
        for (cote, longueur) in [(debut..milieu, self.montee), (milieu..fin, self.descente)] {
            let depart = (cote.start as f64 - self.centre) as f32;
            let mut fenetre = Fenetre::new(depart, longueur);
            for (i, instant) in cote.enumerate() {
                let hauteur = fenetre.tic();
                let Ok(place) = usize::try_from(instant + retard) else {
                    continue;
                };
                let valeur = lecture.a(source, depart + i as f32);
                sortie.ajouter(place, valeur * hauteur * self.gain);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_grains_qui_se_suivent_gardent_le_volume() {
        // Voix constante : quelles que soient les longueurs, la somme des fenêtres doit rester à 1.
        let aigus = Anneau::new();
        let mut son = Anneau::new();
        (0..4000).for_each(|i| son.ecrire(i, 1.0));
        let mut sortie = Anneau::new();
        let mut centre = 1000.0;
        let mut montee = 240.0;
        for descente in [240.0, 400.5, 400.5, 240.0, 240.0] {
            let grain = Grain {
                centre,
                montee,
                descente,
                gain: 1.0,
                pas: descente,
            };
            let lecture = Lecture {
                repere: 2000.0,
                voisin: Some((2100.0, 0.3)),
                etirement: 1.0,
                chantant: 0.0,
            };
            let source = Source {
                voix: &son,
                aigus: &aigus,
            };
            grain.poser(&lecture, 0, 0, source, &mut sortie);
            centre += descente as f64;
            montee = descente;
        }
        for i in 1000..(centre - montee as f64) as usize {
            assert!((sortie.a(i) - 1.0).abs() < 1e-3, "{i} : {}", sortie.a(i));
        }
    }
}
