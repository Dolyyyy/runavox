//! Hauteur de la voix : corrélation normalisée, puis la suite de notes la plus vraisemblable
//! (méthode RAPT de David Talkin). Une mesure isolée se trompe volontiers d'une octave ou prend une
//! fin de voyelle pour une consonne ; ses voisines la corrigent.
use super::{FE, habitude::apprendre, sommet_parabole};
use std::{collections::VecDeque, ops::Range};

/// Périodes extrêmes d'une voix, en échantillons : de 1000 Hz (une soprano, un enfant qui crie) à
/// 72 Hz.
pub(super) const PERIODE_MIN: f32 = FE / 1000.0;
pub(super) const PERIODE_MAX: f32 = FE / 72.0;

/// On cherche la hauteur sur un échantillon sur quatre : elle n'a pas besoin des aigus.
const DECIMATION: usize = 4;
/// Morceau de voix comparé à lui-même : 17 ms à 12 kHz. Plus long, il mélangerait plusieurs notes
/// quand la voix monte ou descend vite.
const FENETRE: usize = 200;
const RETARD_MIN: usize = PERIODE_MIN as usize / DECIMATION;
const RETARD_MAX: usize = PERIODE_MAX as usize / DECIMATION + 1;
/// Son gardé : de quoi comparer une fenêtre à une autre, une période plus loin.
const MEMOIRE: usize = FENETRE + RETARD_MAX + 2;
/// Le milieu de la mesure est vieux d'autant d'échantillons.
const AGE: f64 = (MEMOIRE / 2 * DECIMATION) as f64;

/// Hauteurs possibles gardées à chaque mesure, en plus de « pas de hauteur ».
const CANDIDATS: usize = 6;
/// Mesures gardées : le futur que le retard de la gorge laisse voir, et un peu de passé.
const MESURES: usize = 12;
/// En dessous de cette énergie, c'est du silence.
const SILENCE: f32 = 1e-7;
/// Une période double ressemble autant que la vraie : on préfère la courte, d'autant.
const FAVEUR_AUX_COURTES: f32 = 0.12;
/// Ressemblance à partir de laquelle une voix a une hauteur : exigeante pour un son faible, presque
/// pas pour un son fort. Une voix éraillée ne se ressemble guère d'une période à l'autre, mais prise
/// pour une consonne elle passerait à sa hauteur d'origine au milieu d'une syllabe.
const VOISEMENT: (f32, f32) = (0.15, 0.6);
/// Un son est fort, puis faible, d'autant de décibels sous les voyelles de la personne.
const NIVEAUX: (f32, f32) = (-14.0, -34.0);
/// Le niveau des voyelles s'oublie d'autant de décibels à chaque mesure.
const OUBLI: f32 = 0.03;
/// Au-dessus de 500 Hz, c'est souvent une résonance de la bouche qu'on prend pour une note : on n'y
/// croit que si le son se répète presque parfaitement.
const NOTE_HAUTE: f32 = FE / 500.0;
const EXIGENCE: f32 = 1.0;
/// Ressemblance à partir de laquelle une mesure compte pour connaître la voix de la personne.
const SURE: f32 = 0.6;
/// Prix d'un passage de voyelle à consonne ou l'inverse.
const PRIX_DU_PASSAGE: f32 = 0.5;
/// Prix d'un changement de note, par octave, et d'un saut d'une octave juste.
const PRIX_DE_L_ECART: f32 = 1.5;
const PRIX_DU_SAUT: f32 = 0.25;

/// Hauteur de la voix en ce moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Voisement {
    /// Consonne sourde, souffle ou silence.
    Sourd,
    /// Voyelle ou consonne sonore, avec sa période en échantillons.
    Voise(f32),
}

/// Une hauteur possible, au bout de la meilleure suite qui y mène.
#[derive(Clone, Copy)]
struct Candidat {
    voisement: Voisement,
    prix: f32,
    /// Rang du candidat d'avant dans cette suite.
    origine: usize,
}

const PERSONNE: Candidat = Candidat {
    voisement: Voisement::Sourd,
    prix: 0.0,
    origine: 0,
};

/// Ce qu'on sait d'un instant de la voix.
#[derive(Clone, Copy)]
struct Mesure {
    instant: f64,
    candidats: [Candidat; CANDIDATS + 1],
    nombre: usize,
    /// Hauteur retenue, revue tant que la suite de la voix arrive.
    retenu: Voisement,
}

impl Mesure {
    fn candidats(&self) -> &[Candidat] {
        &self.candidats[..self.nombre]
    }

    fn proposer(&mut self, voisement: Voisement, prix: f32, avant: &Self) {
        let (origine, passe) = avant
            .candidats()
            .iter()
            .map(|c| c.prix + prix_du_changement(c.voisement, voisement))
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or_default();
        self.candidats[self.nombre] = Candidat {
            voisement,
            prix: prix + passe,
            origine,
        };
        self.nombre += 1;
    }
}

pub(super) struct Detecteur {
    decimee: VecDeque<f32>,
    cumul: f32,
    compte: usize,
    lissee: f32,
    recus: u64,
    /// Niveau des voyelles de la personne, en décibels.
    voyelles: f32,
    /// De la plus ancienne à la plus récente ; jamais vide.
    mesures: VecDeque<Mesure>,
}

impl Detecteur {
    pub fn new() -> Self {
        let mut mesures = VecDeque::with_capacity(MESURES + 1);
        mesures.push_back(Mesure {
            instant: -AGE,
            candidats: [PERSONNE; CANDIDATS + 1],
            nombre: 1,
            retenu: Voisement::Sourd,
        });
        Self {
            decimee: VecDeque::from(vec![0.0; MEMOIRE]),
            cumul: 0.0,
            compte: 0,
            lissee: 0.0,
            recus: 0,
            voyelles: -100.0,
            mesures,
        }
    }

    /// Hauteur la plus récente. Elle peut encore être revue.
    pub fn voisement(&self) -> Voisement {
        self.mesures[self.mesures.len() - 1].retenu
    }

    /// Hauteur au plus près d'un instant, en échantillons depuis le début.
    pub fn voisement_a(&self, instant: f64) -> Voisement {
        let suivante = self
            .mesures
            .partition_point(|m| m.instant < instant)
            .clamp(1, self.mesures.len().max(2) - 1);
        let (Some(avant), Some(apres)) =
            (self.mesures.get(suivante - 1), self.mesures.get(suivante))
        else {
            return self.voisement();
        };
        let part = ((instant - avant.instant) / (apres.instant - avant.instant)).clamp(0.0, 1.0);
        match (avant.retenu, apres.retenu) {
            (Voisement::Voise(a), Voisement::Voise(b)) if (a / b).log2().abs() < 0.2 => {
                Voisement::Voise(a + (b - a) * part as f32)
            }
            (avant, _) if part < 0.5 => avant,
            (_, apres) => apres,
        }
    }

    /// Plus longue période entendue depuis cet instant : 0 s'il n'y en a pas.
    pub fn plus_longue_depuis(&self, instant: f64) -> f32 {
        self.mesures
            .iter()
            .rev()
            .take_while(|m| m.instant > instant)
            .map(|m| match m.retenu {
                Voisement::Voise(periode) => periode,
                Voisement::Sourd => 0.0,
            })
            .fold(0.0, f32::max)
    }

    /// Range un échantillon, après un passe-bas vers 900 Hz : assez pour suivre la hauteur.
    pub fn ecouter(&mut self, x: f32) {
        self.recus += 1;
        self.lissee += 0.11 * (x - self.lissee);
        self.cumul += self.lissee;
        self.compte += 1;
        if self.compte == DECIMATION {
            self.decimee.pop_front();
            self.decimee.push_back(self.cumul / DECIMATION as f32);
            self.cumul = 0.0;
            self.compte = 0;
        }
    }

    /// Mesure la hauteur des 30 dernières millisecondes, et revoit les précédentes à sa lumière.
    pub fn mesurer(&mut self) {
        let comparaison = comparer(self.decimee.make_contiguous());
        let niveau = comparaison.as_ref().map_or(-100.0, |c| c.niveau);
        self.voyelles = (self.voyelles - OUBLI).max(niveau);
        let faiblesse = (NIVEAUX.0 - (niveau - self.voyelles)) / (NIVEAUX.0 - NIVEAUX.1);
        let seuil = VOISEMENT.0 + (VOISEMENT.1 - VOISEMENT.0) * faiblesse.clamp(0.0, 1.0);
        let avant = &self.mesures[self.mesures.len() - 1];
        let mut mesure = Mesure {
            instant: self.recus as f64 - AGE,
            candidats: [PERSONNE; CANDIDATS + 1],
            nombre: 0,
            retenu: Voisement::Sourd,
        };
        let meilleurs = comparaison.map_or([None; CANDIDATS], |c| pics(&c.ressemblances));
        let plus_net = meilleurs[0].map_or(0.0, |(score, _)| score);
        mesure.proposer(Voisement::Sourd, plus_net - seuil, avant);
        for (score, periode) in meilleurs.into_iter().flatten() {
            mesure.proposer(Voisement::Voise(periode), seuil - score, avant);
        }
        let moins_cher = mesure
            .candidats()
            .iter()
            .fold(f32::MAX, |m, c| m.min(c.prix));
        let nombre = mesure.nombre;
        for candidat in &mut mesure.candidats[..nombre] {
            candidat.prix -= moins_cher;
        }
        if self.mesures.len() == MESURES {
            self.mesures.pop_front();
        }
        self.mesures.push_back(mesure);
        self.retenir();
        if let Voisement::Voise(periode) = self.voisement()
            && plus_net > SURE
        {
            apprendre(FE / periode);
        }
    }

    /// Remonte la suite la moins chère depuis la dernière mesure.
    fn retenir(&mut self) {
        let mut rang = self.mesures.back().map_or(0, |derniere| {
            let prix = |r: &usize| derniere.candidats[*r].prix;
            (0..derniere.nombre)
                .min_by(|a, b| prix(a).total_cmp(&prix(b)))
                .unwrap_or_default()
        });
        for mesure in self.mesures.iter_mut().rev() {
            let candidat = mesure.candidats[rang];
            mesure.retenu = candidat.voisement;
            rang = candidat.origine;
        }
    }
}

fn prix_du_changement(avant: Voisement, apres: Voisement) -> f32 {
    match (avant, apres) {
        (Voisement::Voise(a), Voisement::Voise(b)) => {
            let ecart = (a / b).log2().abs();
            (PRIX_DE_L_ECART * ecart).min(PRIX_DU_SAUT + PRIX_DE_L_ECART * (ecart - 1.0).abs())
        }
        (Voisement::Sourd, Voisement::Sourd) => 0.0,
        _ => PRIX_DU_PASSAGE,
    }
}

type Ressemblances = [f32; RETARD_MAX + 2];

/// Un morceau de voix comparé à lui-même.
struct Comparaison {
    /// En décibels.
    niveau: f32,
    /// De -1 à 1, pour chaque retard.
    ressemblances: Ressemblances,
}

/// Périodes les plus ressemblantes, de la meilleure à la moins bonne, avec leur note.
fn pics(ressemblance: &Ressemblances) -> [Option<(f32, f32)>; CANDIDATS] {
    let mut meilleurs = [None; CANDIDATS];
    for retard in RETARD_MIN..=RETARD_MAX {
        let voisins = [
            ressemblance[retard - 1],
            ressemblance[retard],
            ressemblance[retard + 1],
        ];
        if voisins[1] <= voisins[0] || voisins[1] < voisins[2] || voisins[1] < 0.2 {
            continue;
        }
        let decalage = sommet_parabole(voisins);
        let sommet = voisins[1] + 0.25 * decalage * (voisins[2] - voisins[0]);
        let part = retard as f32 / RETARD_MAX as f32;
        let periode = (retard as f32 + decalage) * DECIMATION as f32;
        let trop_haute = ((NOTE_HAUTE / periode - 1.0) * 5.0).clamp(0.0, 1.0);
        let sommet = sommet.min(1.0);
        let note =
            sommet * (1.0 - FAVEUR_AUX_COURTES * part) - EXIGENCE * trop_haute * (1.0 - sommet);
        let place = meilleurs
            .iter()
            .position(|m| m.is_none_or(|(autre, _)| note > autre));
        if let Some(place) = place {
            meilleurs[place..].rotate_right(1);
            meilleurs[place] = Some((note, periode.clamp(PERIODE_MIN, PERIODE_MAX)));
        }
    }
    meilleurs
}

/// Compare deux morceaux de voix écartés de chaque retard, de part et d'autre du même milieu. Rien
/// dans le silence.
fn comparer(son: &[f32]) -> Option<Comparaison> {
    // Énergie de chaque fenêtre possible, selon son début.
    let mut energies = [0f32; MEMOIRE - FENETRE + 1];
    let mut energie: f32 = son[..FENETRE].iter().map(|x| x * x).sum();
    energies[0] = energie;
    for debut in 1..energies.len() {
        energie += son[debut + FENETRE - 1].powi(2) - son[debut - 1].powi(2);
        energies[debut] = energie.max(0.0);
    }
    let moyenne = energies[energies.len() / 2] / FENETRE as f32;
    if moyenne < SILENCE {
        return None;
    }
    let fenetre = |debut: usize| -> Range<usize> { debut..debut + FENETRE };
    let mut ressemblances = [0f32; RETARD_MAX + 2];
    for (retard, place) in ressemblances.iter_mut().enumerate().skip(RETARD_MIN - 1) {
        let premiere = (MEMOIRE - FENETRE - retard) / 2;
        let (a, b) = (premiere, premiere + retard);
        let produit: f32 = son[fenetre(a)]
            .iter()
            .zip(&son[fenetre(b)])
            .map(|(x, y)| x * y)
            .sum();
        *place = 2.0 * produit / (energies[a] + energies[b] + 1e-9);
    }
    Some(Comparaison {
        niveau: 10.0 * moyenne.log10(),
        ressemblances,
    })
}
