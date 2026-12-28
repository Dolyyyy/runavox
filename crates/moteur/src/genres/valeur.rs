//! Le passage des valeurs brutes, celles des fichiers et des cadrans, aux types du moteur.
use super::Unite;
use crate::unites::{Decibels, DemiTons, Hertz, Millisecondes, Part, Secondes};

/// Passage d'une valeur brute, déjà bornée, à son type.
pub trait Valeur: Sized {
    const UNITE: Unite;
    fn depuis(brut: f32) -> Self;
}

macro_rules! valeurs_simples {
    ($($unite:ident)*) => {$(
        impl Valeur for $unite {
            const UNITE: Unite = Unite::$unite;
            fn depuis(brut: f32) -> Self {
                $unite(brut)
            }
        }
    )*};
}
valeurs_simples! { Part DemiTons Hertz Millisecondes Decibels Secondes }

/// Un petit nombre entier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nombre(pub usize);

impl Valeur for Nombre {
    const UNITE: Unite = Unite::Nombre;
    fn depuis(brut: f32) -> Self {
        Self(brut.round().max(0.0) as usize)
    }
}

macro_rules! choix {
    ($($(#[$doc:meta])* $nom:ident { $($cas:ident = $texte:literal),* $(,)? })*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $nom { $($cas),* }

        impl $nom {
            pub const TOUS: &'static [Self] = &[$(Self::$cas),*];
            pub const NOMS: &'static [&'static str] = &[$($texte),*];
        }

        impl Valeur for $nom {
            const UNITE: Unite = Unite::Choix(Self::NOMS);
            fn depuis(brut: f32) -> Self {
                Self::TOUS[(brut.max(0.0) as usize).min(Self::TOUS.len() - 1)]
            }
        }
    )*};
}

choix! {
    /// Animal enregistré. L'ordre et les noms sont écrits dans les voix : on ajoute à la fin.
    Animal {
        Troll = "Troll", Fauve = "Fauve", Loup = "Loup", Dragon = "Dragon", Bete = "Bête", Spectre = "Spectre",
        Insecte = "Insecte", Vase = "Vase", Souffle = "Souffle", Gnome = "Gnome", Monstre = "Monstre",
    }
    /// Ambiance. Les sept premières sont calculées, les autres sont des boucles enregistrées.
    FondSonore {
        Vent = "Vent", Feu = "Feu", Averse = "Averse", Grotte = "Grotte", Magie = "Magie", Gresillement = "Grésillement",
        OutreTombe = "Outre-tombe", Pluie = "Pluie", Chaudron = "Chaudron", Riviere = "Rivière", Souterrain = "Souterrain",
        Inquietant = "Inquiétant", Spectres = "Spectres",
    }
    Gamme { Chromatique = "Toutes les notes", Majeure = "Majeure", Mineure = "Mineure", Pentatonique = "Cinq notes" }
    Ton {
        Do = "Do", DoDiese = "Do#", Re = "Ré", ReDiese = "Ré#", Mi = "Mi", Fa = "Fa", FaDiese = "Fa#", Sol = "Sol",
        SolDiese = "Sol#", La = "La", LaDiese = "La#", Si = "Si",
    }
    /// Force avec laquelle un filtre coupe : 24 ou 12 dB par octave.
    Pente { Franche = "Franche", Douce = "Douce" }
    /// Quand la bête se fait entendre.
    Moment { ApresLesPhrases = "Après tes phrases", ToutLeTemps = "Tout le temps" }
}
