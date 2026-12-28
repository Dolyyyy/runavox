//! La voix complète : la gorge, puis les effets dans l'ordre choisi.
use super::etage::Etage;
use crate::{
    genres::Reglages,
    noeuds::{Noeud, Recette},
    psola::{Gorge, Psola},
    unites::{Decibels, Part},
};

/// Vitesse à laquelle volumes et dosages rejoignent leur réglage, par échantillon.
const LISSAGE: f32 = 0.003;
const LISSAGE_GAIN: f32 = 0.002;
/// Taille des blocs prévue d'avance ; au-delà, il faudrait réserver de la mémoire en route.
const BLOC_MAX: usize = 4096;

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
    role: Role,
    /// Volume et dosage en cours, qui rejoignent doucement ceux du nœud.
    volume: f32,
    dosage: f32,
}

impl Rang {
    fn reglages(&self) -> Reglages {
        self.noeud.modele.genre.typer(&self.noeud.valeurs)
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
    rangs: Vec<Rang>,
    gorge: Gorge,
    gain: f32,
    gain_vise: f32,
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
                    role,
                    volume: Decibels(noeud.volume).gain(),
                    dosage: noeud.dosage,
                }
            })
            .collect();
        let mut chaine = Self {
            rangs,
            gorge: Gorge::default(),
            gain: 1.0,
            gain_vise: 1.0,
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
            if rang.noeud.modele.genre != noeud.modele.genre {
                continue;
            }
            rang.noeud = *noeud;
            let reglages = rang.reglages();
            if let Role::Etage(etage) = &mut rang.role {
                etage.regler(&reglages);
            }
        }
        let effets = self
            .rangs
            .iter()
            .map(|r| (r.reglages(), Part(r.noeud.dosage)));
        self.gorge = Gorge::reunir(effets);
    }

    pub fn traiter(&mut self, bloc: &mut [f32]) {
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
