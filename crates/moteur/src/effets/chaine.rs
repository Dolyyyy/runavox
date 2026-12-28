//! La voix complète : la gorge, puis les effets dans l'ordre choisi.
use super::{etage::Etage, filtre::Biquad};
use crate::{
    genres::{Reglages, Unite, Valeurs},
    noeuds::{Noeud, Recette},
    psola::{Gorge, Psola},
    unites::{Decibels, Hertz, Part},
};

/// Vitesse à laquelle volumes et dosages rejoignent leur réglage, par échantillon.
const LISSAGE: f32 = 0.003;
const LISSAGE_GAIN: f32 = 0.002;
/// Un micro ne dépasse pas 1 ; on laisse de la marge aux réglages de volume.
const ENTREE_MAX: f32 = 8.0;
/// Rien d'utile dans une voix en dessous. Beaucoup de micros ajoutent un ronflement, ou un décalage
/// continu que la gorge découpe période par période : il devient un bourdonnement.
const COUPE_BAS: Hertz = Hertz(70.0);
/// Plus grand morceau traité d'un coup : la mémoire est réservée d'avance pour lui.
const BLOC_MAX: usize = 4096;
/// Pendant qu'on tourne un bouton, son réglage fait à chaque échantillon cette part du chemin qui
/// reste : il arrive en 50 ms environ. Avancer par paquets d'échantillons s'entendrait grésiller.
const GLISSADE: f32 = 0.0016;

/// Ce que fait un rang de la chaîne.
enum Role {
    /// Premier effet de gorge : il fait le travail de tous les autres.
    Gorge(Box<Psola>),
    /// Effet de gorge déjà fait par le premier.
    Absorbe,
    Etage(Etage),
}

struct Rang {
    noeud: Noeud,
    /// Réglages en cours, qui rejoignent doucement ceux du nœud.
    valeurs: Valeurs,
    role: Role,
    /// Volume et dosage en cours, qui rejoignent doucement ceux du nœud.
    volume: f32,
    dosage: f32,
}

impl Rang {
    fn reglages(&self) -> Reglages {
        self.noeud.modele.genre.typer(&self.valeurs)
    }

    /// Fait un pas vers les réglages voulus. Faux s'ils y étaient déjà.
    fn glisser(&mut self) -> bool {
        if self.valeurs == self.noeud.valeurs {
            return false;
        }
        let reglages = self.noeud.modele.genre.reglages();
        for ((valeur, visee), reglage) in self
            .valeurs
            .iter_mut()
            .zip(self.noeud.valeurs)
            .zip(reglages)
        {
            let (suivante, proche) = match reglage.unite {
                Unite::Choix(_) | Unite::Nombre => (visee, 0.0),
                // L'oreille compte les fréquences en octaves.
                Unite::Hertz => (*valeur * (visee / *valeur).powf(GLISSADE), visee),
                _ => {
                    let suivante = *valeur + GLISSADE * (visee - *valeur);
                    (suivante, reglage.max - reglage.min)
                }
            };
            let arrivee = (visee - suivante).abs() <= proche * 1e-3;
            *valeur = if arrivee { visee } else { suivante };
        }
        let reglages = self.reglages();
        if let Role::Etage(etage) = &mut self.role {
            etage.regler(&reglages);
        }
        true
    }

    /// Vrai s'il faut garder le son d'avant l'effet pour le mélanger à celui d'après.
    fn se_dose(&self) -> bool {
        matches!(self.role, Role::Etage(_))
            && self.noeud.modele.genre.se_dose()
            && (self.noeud.dosage < 1.0 || self.dosage < 0.999)
    }

    fn doser(&mut self, bloc: &mut [f32], avant: &[f32]) {
        for (x, avant) in bloc.iter_mut().zip(avant) {
            self.dosage += LISSAGE * (self.noeud.dosage - self.dosage);
            *x = *avant + (*x - *avant) * self.dosage;
        }
    }

    fn regler_volume(&mut self, bloc: &mut [f32]) {
        let vise = Decibels(self.noeud.volume).gain();
        if vise == 1.0 && (self.volume - 1.0).abs() <= 1e-4 {
            return;
        }
        for x in bloc {
            self.volume += LISSAGE * (vise - self.volume);
            *x *= self.volume;
        }
    }
}

/// Une voix prête à jouer.
pub struct Chaine {
    coupe_bas: Biquad,
    rangs: Vec<Rang>,
    gorge: Gorge,
    gain: f32,
    gain_vise: f32,
    /// Vrai tant qu'un réglage n'est pas arrivé à sa place.
    glissade: bool,
    /// Son d'avant l'effet en cours, pour les dosages.
    avant: Vec<f32>,
}

impl Chaine {
    /// À fabriquer hors du fil audio : décode les sons et réserve la mémoire.
    #[must_use]
    pub fn new(recette: &Recette) -> Self {
        let mut gorge_posee = false;
        let rangs = actifs(recette)
            .map(|noeud| {
                let role = match Etage::new(&noeud.modele.genre.typer(&noeud.valeurs)) {
                    Some(etage) => Role::Etage(etage),
                    None if std::mem::replace(&mut gorge_posee, true) => Role::Absorbe,
                    None => Role::Gorge(Box::default()),
                };
                Rang {
                    noeud: *noeud,
                    valeurs: noeud.valeurs,
                    role,
                    volume: Decibels(noeud.volume).gain(),
                    dosage: noeud.dosage,
                }
            })
            .collect();
        let mut coupe_bas = Biquad::default();
        coupe_bas.passe_haut(COUPE_BAS);
        let mut chaine = Self {
            coupe_bas,
            rangs,
            gorge: Gorge::default(),
            gain: 1.0,
            gain_vise: 1.0,
            glissade: false,
            avant: Vec::with_capacity(BLOC_MAX),
        };
        chaine.regler(recette);
        chaine.gain = chaine.gain_vise;
        chaine
    }

    /// Change les réglages en direct ; la forme de la chaîne doit être la même.
    pub fn regler(&mut self, recette: &Recette) {
        self.gain_vise = Decibels(recette.gain).gain();
        for (rang, noeud) in self.rangs.iter_mut().zip(actifs(recette)) {
            if rang.noeud.modele.genre == noeud.modele.genre {
                rang.noeud = *noeud;
            }
        }
        self.glissade = true;
        self.reunir_gorge();
    }

    fn glisser(&mut self) {
        self.glissade = false;
        let mut gorge_touchee = false;
        for rang in &mut self.rangs {
            if rang.glisser() {
                self.glissade = true;
                gorge_touchee |= !matches!(rang.role, Role::Etage(_));
            }
        }
        if gorge_touchee {
            self.reunir_gorge();
        }
    }

    fn reunir_gorge(&mut self) {
        let effets = self
            .rangs
            .iter()
            .map(|r| (r.reglages(), Part(r.noeud.dosage)));
        self.gorge = Gorge::reunir(effets);
    }

    /// Transforme la voix, sur place.
    pub fn traiter(&mut self, bloc: &mut [f32]) {
        // Un seul nombre infini resterait à jamais dans la mémoire des filtres et des échos.
        for x in &mut *bloc {
            let propre = if x.is_finite() {
                x.clamp(-ENTREE_MAX, ENTREE_MAX)
            } else {
                0.0
            };
            *x = self.coupe_bas.tic(propre);
        }
        let mut reste = bloc;
        while !reste.is_empty() {
            let pas = if self.glissade {
                self.glisser();
                1
            } else {
                BLOC_MAX
            };
            let (morceau, suite) = reste.split_at_mut(pas.min(reste.len()));
            self.passer(morceau);
            reste = suite;
        }
    }

    fn passer(&mut self, bloc: &mut [f32]) {
        for rang in &mut self.rangs {
            let se_dose = rang.se_dose();
            if se_dose {
                self.avant.clear();
                self.avant.extend_from_slice(bloc);
            }
            match &mut rang.role {
                Role::Absorbe => {}
                Role::Gorge(psola) => psola.traiter(bloc, &self.gorge),
                Role::Etage(etage) => etage.traiter(bloc),
            }
            if se_dose {
                rang.doser(bloc, &self.avant);
            } else {
                rang.dosage = rang.noeud.dosage;
            }
            rang.regler_volume(bloc);
        }
        for x in bloc {
            self.gain += LISSAGE_GAIN * (self.gain_vise - self.gain);
            let sortie = *x * self.gain;
            *x = if sortie.is_finite() { sortie } else { 0.0 };
        }
    }
}

fn actifs(recette: &Recette) -> impl Iterator<Item = &Noeud> {
    recette.noeuds.iter().filter(|noeud| noeud.actif)
}
