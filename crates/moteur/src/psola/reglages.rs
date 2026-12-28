//! Ce que la gorge doit faire : tous les effets de gorge d'une voix, réunis en un seul réglage.
use crate::{
    genres::{Gamme, Reglages, Ton, reglages},
    unites::{DemiTons, Hertz, Millisecondes, Part},
};

/// Nombre maximal de voix ajoutées par-dessus la principale.
pub const MAX_COUCHES: usize = 6;

/// Une voix de plus, réglée par rapport à la voix transformée.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Couche {
    pub hauteur: DemiTons,
    pub taille: DemiTons,
    pub volume: Part,
    pub retard: Millisecondes,
    /// Écart de justesse qui va et vient : personne ne tient une note au cheveu près.
    pub flou: DemiTons,
}

/// Les voix ajoutées, sans allocation : la gorge en change sur le fil audio.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Couches {
    places: [Couche; MAX_COUCHES],
    nombre: usize,
}

impl Couches {
    /// Ajoute une voix ; au-delà de [`MAX_COUCHES`], elle est ignorée.
    pub fn ajouter(&mut self, couche: Couche) {
        if let Some(place) = self.places.get_mut(self.nombre) {
            *place = couche;
            self.nombre += 1;
        }
    }

    #[must_use]
    pub fn liste(&self) -> &[Couche] {
        &self.places[..self.nombre]
    }
}

/// Tous les effets de gorge réunis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gorge {
    pub hauteur: DemiTons,
    pub taille: DemiTons,
    pub expression: Part,
    pub adaptation: Part,
    pub monotone: Part,
    pub note: Hertz,
    pub chant: Part,
    pub gamme: Gamme,
    pub ton: Ton,
    pub vibrato: DemiTons,
    pub vitesse_vibrato: Hertz,
    pub souffle: Part,
    pub rauque: Part,
    /// Part de la voix d'origine laissée telle quelle.
    pub voix_nue: Part,
    pub couches: Couches,
}

impl Default for Gorge {
    /// Ne change rien à la voix.
    fn default() -> Self {
        Self {
            hauteur: DemiTons(0.0),
            taille: DemiTons(0.0),
            expression: Part(1.0),
            adaptation: Part(0.0),
            monotone: Part(0.0),
            note: Hertz(110.0),
            chant: Part(0.0),
            gamme: Gamme::Chromatique,
            ton: Ton::Do,
            vibrato: DemiTons(0.0),
            vitesse_vibrato: Hertz(5.0),
            souffle: Part(0.0),
            rauque: Part(0.0),
            voix_nue: Part(0.0),
            couches: Couches::default(),
        }
    }
}

/// Un double parfaitement juste se confond avec la voix et la creuse : il hésite de quelques
/// centièmes de ton.
const JUSTESSE_DOUBLE: DemiTons = DemiTons(0.08);

/// Personne n'a la même voix dans une foule : écart de hauteur et retard de chacun, en parts des
/// réglages choisis.
const FOULE: [(f32, f32); 5] = [
    (-1.0, 0.55),
    (0.8, 1.0),
    (-0.45, 0.3),
    (0.35, 0.8),
    (0.1, 0.15),
];

impl Gorge {
    /// Réunit les effets de gorge d'une chaîne, chacun avec son dosage. Les autres sont ignorés.
    #[must_use]
    pub fn reunir(effets: impl Iterator<Item = (Reglages, Part)>) -> Self {
        let mut gorge = Self::default();
        let mut dosage_total = 1.0;
        for (effet, dosage) in effets {
            match effet {
                Reglages::Hauteur(h) => {
                    gorge.deplacer(h);
                    dosage_total *= dosage.0;
                }
                Reglages::Tremblement(t) => {
                    gorge.vibrato = t.force;
                    gorge.vitesse_vibrato = t.vitesse;
                }
                Reglages::Rauque(r) => gorge.rauque.0 = (gorge.rauque.0 + r.force.0).min(1.0),
                Reglages::Souffle(s) => gorge.souffle.0 = (gorge.souffle.0 + s.force.0).min(1.0),
                Reglages::Note(n) => {
                    gorge.monotone = n.force;
                    gorge.note = n.note;
                }
                Reglages::Chant(c) => {
                    gorge.chant = c.force;
                    gorge.gamme = c.gamme;
                    gorge.ton = c.ton;
                }
                Reglages::Double(d) => gorge.couches.ajouter(Couche {
                    hauteur: d.hauteur,
                    taille: d.taille,
                    volume: d.volume,
                    retard: d.retard,
                    flou: JUSTESSE_DOUBLE,
                }),
                Reglages::Foule(f) => gorge.ajouter_foule(f),
                _ => {}
            }
        }
        gorge.expression.0 = gorge.expression.0.clamp(0.0, 3.0);
        gorge.voix_nue = Part(1.0 - dosage_total);
        gorge
    }

    fn deplacer(&mut self, h: reglages::Hauteur) {
        self.hauteur.0 = (self.hauteur.0 + h.hauteur.0).clamp(-30.0, 30.0);
        self.taille.0 = (self.taille.0 + h.taille.0).clamp(-14.0, 14.0);
        self.expression.0 *= h.expression.0;
        self.adaptation.0 = h.adaptation.0.max(self.adaptation.0);
    }

    fn ajouter_foule(&mut self, foule: reglages::Foule) {
        for i in 0..foule.nombre.0.max(1) {
            let (ecart, retard) = FOULE[i % FOULE.len()];
            self.couches.ajouter(Couche {
                hauteur: DemiTons(ecart * foule.ecart.0),
                taille: DemiTons(ecart * foule.ecart.0 * 0.6 + 0.3),
                volume: Part(foule.volume.0 * 0.75),
                retard: Millisecondes(8.0 + retard * foule.decalage.0),
                flou: DemiTons(0.35),
            });
        }
    }
}
