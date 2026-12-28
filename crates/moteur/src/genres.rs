//! Les genres d'effets et leurs réglages. Un seul tableau, plus bas, décrit chaque réglage : son
//! nom à l'écran, ses bornes, sa valeur de départ. La macro en tire à la fois la liste que
//! parcourt l'interface et une structure typée que lit le moteur : impossible de se tromper de
//! réglage ou d'unité.
use crate::unites::{Decibels, DemiTons, Hertz, Millisecondes, Part, Secondes};

/// Nombre maximal de réglages d'un effet.
pub const MAX_REGLAGES: usize = 6;
/// Valeurs brutes d'un effet, dans l'ordre de [`Genre::reglages`].
pub type Valeurs = [f32; MAX_REGLAGES];

/// Ce qu'un réglage représente, pour l'afficher et le parcourir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unite {
    Part,
    DemiTons,
    Hertz,
    Millisecondes,
    Decibels,
    Secondes,
    Nombre,
    /// Un choix dans une liste ; la valeur est sa position.
    Choix(&'static [&'static str]),
}

/// Description d'un réglage.
#[derive(Debug)]
pub struct Reglage {
    /// Lettre utilisée dans les fichiers de voix et les codes de partage. Ne jamais la changer.
    pub cle: &'static str,
    pub nom: &'static str,
    pub min: f32,
    pub max: f32,
    pub defaut: f32,
    pub unite: Unite,
    pub aide: &'static str,
}

/// Passage d'une valeur brute, déjà bornée, à son type.
pub trait Valeur: Sized {
    const UNITE: Unite;
    fn depuis(brut: f32) -> Self;
}

macro_rules! valeurs_simples {
    ($($t:ident)*) => {$(
        impl Valeur for $t {
            const UNITE: Unite = Unite::$t;
            fn depuis(brut: f32) -> Self {
                $t(brut)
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
    ($($(#[$doc:meta])* $nom:ident { $($v:ident = $texte:literal),* $(,)? })*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $nom { $($v),* }

        impl $nom {
            pub const TOUS: &'static [Self] = &[$(Self::$v),*];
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

macro_rules! genres {
    ($(
        $(#[$doc:meta])*
        $genre:ident {
            $($champ:ident : $t:ty = $cle:literal, $nom:literal, $min:literal ..= $max:literal, $defaut:literal, $aide:literal;)*
        }
    )*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Genre { $($(#[$doc])* $genre),* }

        /// Une structure typée par genre d'effet.
        pub mod reglages {
            use super::*;
            $(
                $(#[$doc])*
                #[derive(Clone, Copy, Debug, PartialEq)]
                pub struct $genre { $(#[doc = $nom] pub $champ: $t),* }
            )*
        }

        /// Les réglages d'un effet, typés : c'est ce que lit le moteur.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Reglages { $($genre(reglages::$genre)),* }

        impl Genre {
            pub const TOUS: &'static [Self] = &[$(Self::$genre),*];

            /// Tous les réglages. Le premier est celui du bouton rond.
            #[must_use]
            pub fn reglages(self) -> &'static [Reglage] {
                match self {
                    $(Self::$genre => const {
                        &[$(Reglage { cle: $cle, nom: $nom, min: $min, max: $max, defaut: $defaut, unite: <$t as Valeur>::UNITE, aide: $aide }),*]
                    }),*
                }
            }

            /// Donne leur type aux valeurs brutes.
            #[must_use]
            pub fn typer(self, valeurs: &Valeurs) -> Reglages {
                let mut suite = valeurs.iter().copied();
                let mut prochain = || suite.next().unwrap_or_default();
                match self {
                    $(Self::$genre => Reglages::$genre(reglages::$genre { $($champ: <$t as Valeur>::depuis(prochain())),* })),*
                }
            }
        }
    };
}

genres! {
    /// Hauteur et taille du personnage.
    Hauteur {
        hauteur: DemiTons = "h", "Hauteur", -24.0..=24.0, 0.0, "Plus grave ou plus aigu";
        taille: DemiTons = "t", "Taille du personnage", -12.0..=12.0, 0.0, "Géant à gauche, lutin à droite";
        expression: Part = "e", "Expression", 0.0..=2.5, 1.0, "Bas : voix froide et plate. Haut : voix qui s'agite.";
        adaptation: Part = "a", "S'adapte à ta voix", 0.0..=1.0, 0.0, "Donne le même personnage que ta voix soit grave ou aiguë";
    }
    /// Voix chevrotante.
    Tremblement {
        force: DemiTons = "f", "Tremblement", 0.0..=4.0, 0.5, "Voix chevrotante";
        vitesse: Hertz = "v", "Vitesse", 0.1..=14.0, 5.5, "";
    }
    /// Gorge qui racle.
    Rauque {
        force: Part = "f", "Rauque", 0.0..=1.0, 0.4, "Gorge qui racle";
    }
    /// De l'air dans la voix, jusqu'au murmure.
    Souffle {
        force: Part = "f", "Souffle", 0.0..=1.0, 0.3, "Jusqu'au murmure complet";
    }
    /// Parle sur une seule note.
    Note {
        force: Part = "f", "Une seule note", 0.0..=1.0, 1.0, "La voix ne monte et ne descend plus";
        note: Hertz = "n", "Note", 50.0..=500.0, 110.0, "";
    }
    /// Accroche la voix à une gamme.
    Chant {
        force: Part = "f", "Voix chantée", 0.0..=1.0, 1.0, "Accroche ta voix à une gamme";
        gamme: Gamme = "g", "Gamme", 0.0..=3.0, 2.0, "";
        ton: Ton = "k", "Ton", 0.0..=11.0, 2.0, "";
    }
    /// Une deuxième voix par-dessus la première.
    Double {
        volume: Part = "f", "Volume du double", 0.0..=1.0, 0.6, "";
        hauteur: DemiTons = "h", "Hauteur", -24.0..=24.0, -12.0, "Par rapport à ta voix transformée";
        taille: DemiTons = "t", "Taille", -12.0..=12.0, -2.0, "";
        retard: Millisecondes = "r", "Retard", 0.0..=150.0, 10.0, "";
    }
    /// Plusieurs personnes disent la même chose.
    Foule {
        volume: Part = "f", "Volume de la foule", 0.0..=1.0, 0.6, "";
        nombre: Nombre = "n", "Nombre de voix", 1.0..=5.0, 4.0, "";
        ecart: DemiTons = "e", "Écart entre les voix", 0.0..=7.0, 1.5, "Personne n'a tout à fait la même voix";
        decalage: Millisecondes = "r", "Décalage", 0.0..=150.0, 80.0, "Personne ne parle tout à fait en même temps";
    }
    /// De vrais cris d'animaux articulent les mots.
    Bete {
        presence: Part = "f", "Présence de la bête", 0.0..=1.0, 0.6, "De vrais cris d'animaux articulent tes mots";
        bete: Animal = "s", "Bête", 0.0..=10.0, 0.0, "";
        hauteur: DemiTons = "h", "Hauteur", -18.0..=18.0, 0.0, "Bête énorme ou minuscule";
        articulation: Part = "a", "Articulation", 0.0..=1.0, 0.7, "Bas : un grondement sous ta voix. Haut : la bête parle.";
        voix: Part = "v", "Ta voix", 0.0..=1.0, 1.0, "Ce qui reste de ta voix à côté de la bête";
    }
    /// Grogne ou respire quand on se tait.
    Repos {
        volume: Part = "f", "Volume", 0.0..=1.0, 0.5, "Grogne ou respire quand tu te tais";
        bete: Animal = "s", "Bête", 0.0..=10.0, 8.0, "";
        hauteur: DemiTons = "h", "Hauteur", -18.0..=18.0, 0.0, "";
        moment: Moment = "q", "Quand", 0.0..=1.0, 0.0, "";
        duree: Secondes = "d", "Durée", 0.3..=3.0, 1.2, "";
    }
    /// Rend la voix dense et proche.
    Compresseur {
        force: Part = "f", "Force", 0.0..=1.0, 0.5, "Rend la voix dense et proche, comme au cinéma";
        chaleur: Part = "c", "Chaleur", 0.0..=1.0, 0.3, "";
    }
    /// Voix qui crache.
    Saturation {
        force: Part = "f", "Saturation", 0.0..=1.0, 0.4, "Voix qui crache";
        brillance: Hertz = "t", "Brillance", 800.0..=12000.0, 6000.0, "";
    }
    /// Modulation en anneau.
    Metal {
        force: Part = "f", "Métal", 0.0..=1.0, 0.4, "Résonance métallique";
        note: Hertz = "n", "Note", 5.0..=1500.0, 60.0, "";
    }
    /// Moins d'échantillons, moins de niveaux.
    Abime {
        force: Part = "f", "Son abîmé", 0.0..=1.0, 0.4, "Vieille machine";
    }
    /// Dédoublement flottant.
    Choeur {
        force: Part = "f", "Dédoublement", 0.0..=1.0, 0.6, "Voix large et flottante";
        vitesse: Hertz = "v", "Vitesse", 0.05..=6.0, 0.7, "";
    }
    /// Balayage en peigne (flanger).
    Tourbillon {
        force: Part = "f", "Tourbillon", 0.0..=1.0, 0.6, "Balayage qui monte et descend";
        vitesse: Hertz = "v", "Vitesse", 0.05..=6.0, 0.3, "";
        resonance: Part = "r", "Résonance", 0.0..=0.9, 0.55, "";
    }
    /// Le volume palpite.
    Battement {
        force: Part = "f", "Battement", 0.0..=1.0, 0.5, "Le volume palpite";
        vitesse: Hertz = "v", "Vitesse", 0.1..=40.0, 6.0, "";
    }
    /// Cinq bandes de tonalité.
    Egaliseur {
        graves: Decibels = "g", "Graves", -18.0..=18.0, 0.0, "";
        bas_mediums: Decibels = "b", "Bas-médiums", -18.0..=18.0, 0.0, "Boîte, chaleur";
        mediums: Decibels = "m", "Médiums", -18.0..=18.0, 0.0, "Nez, présence";
        presence: Decibels = "p", "Présence", -18.0..=18.0, 0.0, "Netteté des mots";
        aigus: Decibels = "a", "Aigus", -18.0..=18.0, 0.0, "Air, sifflantes";
    }
    /// Coupe les graves et les aigus.
    Filtre {
        haut: Hertz = "h", "Couper au-dessus", 300.0..=20000.0, 3500.0, "Voix étouffée";
        bas: Hertz = "b", "Couper en dessous", 20.0..=2000.0, 300.0, "Petit haut-parleur";
        pente: Pente = "p", "Pente", 0.0..=1.0, 0.0, "Franche : on entend la coupure. Douce : la voix s'allège.";
    }
    /// Une bosse étroite dans le spectre.
    Resonance {
        resonance: Decibels = "f", "Résonance", -18.0..=18.0, 9.0, "";
        endroit: Hertz = "n", "Endroit", 200.0..=6000.0, 1200.0, "Bas : gorge. Milieu : nez. Haut : dents.";
    }
    /// Résonance d'un lieu.
    Salle {
        force: Part = "f", "Force", 0.0..=1.0, 0.3, "Près ou loin de toi";
        taille: Part = "t", "Taille du lieu", 0.0..=1.0, 0.5, "Du placard à la cathédrale";
        clarte: Part = "c", "Clarté", 0.0..=1.0, 0.5, "Tapis et tentures à gauche, pierre nue à droite";
        distance: Millisecondes = "d", "Distance des murs", 0.0..=120.0, 12.0, "";
        graves: Hertz = "g", "Couper les graves", 20.0..=600.0, 180.0, "La voix garde ses graves, le lieu n'en renvoie pas : c'est ce qui le rend net";
    }
    /// Répétitions.
    Echo {
        force: Part = "f", "Force", 0.0..=1.0, 0.35, "";
        delai: Millisecondes = "d", "Délai", 20.0..=1000.0, 300.0, "";
        repetitions: Part = "r", "Répétitions", 0.0..=0.85, 0.35, "";
    }
    /// De petits bouts de voix rejoués à l'envers.
    Inverse {
        force: Part = "f", "Force", 0.0..=1.0, 0.5, "Mélange avec ta voix à l'endroit";
        duree: Millisecondes = "d", "Longueur", 200.0..=1200.0, 560.0, "Court : magie. Long : rêve.";
        couleur: Part = "c", "Couleur", 0.0..=1.0, 0.5, "Sombre à gauche, cristallin à droite";
        repetitions: Part = "r", "Répétitions", 0.0..=0.8, 0.28, "";
    }
    /// Résonance dont chaque écho monte d'une octave.
    Miroitement {
        force: Part = "f", "Force", 0.0..=1.0, 0.4, "Une traînée de lumière derrière la voix";
        taille: Part = "t", "Taille du lieu", 0.0..=1.0, 0.8, "";
        eclat: Part = "e", "Éclat", 0.0..=1.0, 0.5, "Ce qui monte à l'octave à chaque tour";
        clarte: Part = "c", "Clarté", 0.0..=1.0, 0.6, "";
    }
    /// Enfermé dans un objet creux.
    Tuyau {
        resonance: Part = "f", "Résonance", 0.0..=1.0, 0.5, "Comme enfermé dans un objet";
        note: Hertz = "n", "Taille du tuyau", 40.0..=900.0, 180.0, "Long à gauche, court à droite";
    }
    /// Ambiance derrière la voix.
    Fond {
        volume: Part = "f", "Volume", 0.0..=1.0, 0.3, "S'entend dès que ton micro est ouvert";
        fond: FondSonore = "s", "Fond", 0.0..=12.0, 0.0, "";
    }
    /// Plus fort ou moins fort.
    Volume {
        volume: Decibels = "f", "Volume", -24.0..=24.0, 0.0, "";
    }
}

impl Genre {
    /// Valeurs de départ.
    #[must_use]
    pub fn defauts(self) -> Valeurs {
        let mut v = [0.0; MAX_REGLAGES];
        for (v, r) in v.iter_mut().zip(self.reglages()) {
            *v = r.defaut;
        }
        v
    }

    /// Effets de gorge : ils se fondent en un seul calcul, pour ne pas ajouter de retard.
    #[must_use]
    pub fn de_gorge(self) -> bool {
        matches!(
            self,
            Self::Hauteur
                | Self::Tremblement
                | Self::Rauque
                | Self::Souffle
                | Self::Note
                | Self::Chant
                | Self::Double
                | Self::Foule
        )
    }

    /// Vrai si mélanger « avant » et « après » a un sens ; sinon la force de l'effet suffit.
    #[must_use]
    pub fn se_dose(self) -> bool {
        matches!(
            self,
            Self::Hauteur
                | Self::Compresseur
                | Self::Saturation
                | Self::Metal
                | Self::Abime
                | Self::Tourbillon
                | Self::Egaliseur
                | Self::Filtre
                | Self::Resonance
                | Self::Tuyau
        )
    }
}

impl Reglage {
    fn logarithmique(&self) -> bool {
        self.unite == Unite::Hertz && self.min > 0.0 && self.max / self.min > 8.0
    }

    /// Place d'une valeur sur le cadran, de 0 à 1.
    #[must_use]
    pub fn position(&self, valeur: f32) -> f32 {
        let p = if self.logarithmique() {
            (valeur / self.min).ln() / (self.max / self.min).ln()
        } else {
            (valeur - self.min) / (self.max - self.min)
        };
        p.clamp(0.0, 1.0)
    }

    /// Valeur pour une place sur le cadran.
    #[must_use]
    pub fn valeur(&self, position: f32) -> f32 {
        let p = position.clamp(0.0, 1.0);
        let v = if self.logarithmique() {
            self.min * (self.max / self.min).powf(p)
        } else {
            self.min + p * (self.max - self.min)
        };
        if matches!(self.unite, Unite::Choix(_) | Unite::Nombre) {
            v.round()
        } else {
            v
        }
    }

    /// Texte affiché, avec son unité.
    #[must_use]
    pub fn ecrire(&self, v: f32) -> String {
        let s = match self.unite {
            Unite::Choix(noms) => return noms[(v.max(0.0) as usize).min(noms.len() - 1)].into(),
            Unite::Part => format!("{:.0} %", v * 100.0),
            Unite::DemiTons if v.abs() < 0.05 => "0".into(),
            Unite::DemiTons => format!("{v:+.1} demi-tons"),
            Unite::Hertz if v < 20.0 => format!("{v:.1} Hz"),
            Unite::Hertz if v >= 1000.0 => format!("{:.1} kHz", v / 1000.0),
            Unite::Hertz => format!("{v:.0} Hz"),
            Unite::Millisecondes => format!("{v:.0} ms"),
            Unite::Decibels => format!("{v:+.1} dB"),
            Unite::Secondes => format!("{v:.1} s"),
            Unite::Nombre => format!("{v:.0}"),
        };
        s.replace('.', ",")
    }

    /// Lit une valeur écrite, par son nom pour un choix, et la ramène dans ses bornes.
    #[must_use]
    pub fn lire(&self, texte: &str) -> Option<f32> {
        if let Unite::Choix(noms) = self.unite
            && let Some(i) = noms
                .iter()
                .position(|n| n.to_lowercase() == texte.to_lowercase())
        {
            return Some(i as f32);
        }
        texte
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .map(|v| v.clamp(self.min, self.max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_reglages_se_tiennent() {
        for g in Genre::TOUS {
            let regs = g.reglages();
            assert!((1..=MAX_REGLAGES).contains(&regs.len()), "{g:?}");
            for (i, r) in regs.iter().enumerate() {
                assert!(
                    r.min < r.max && (r.min..=r.max).contains(&r.defaut),
                    "{g:?} {}",
                    r.nom
                );
                assert!(
                    regs[..i].iter().all(|x| x.cle != r.cle),
                    "{g:?} : clé {} en double",
                    r.cle
                );
                if let Unite::Choix(noms) = r.unite {
                    assert_eq!(r.max as usize + 1, noms.len(), "{g:?} {}", r.nom);
                }
            }
        }
    }

    #[test]
    fn typer_garde_l_ordre() {
        let Reglages::Salle(s) = Genre::Salle.typer(&[0.1, 0.2, 0.3, 40.0, 0.0, 0.0]) else {
            panic!()
        };
        assert_eq!(
            (s.force, s.taille, s.clarte, s.distance),
            (Part(0.1), Part(0.2), Part(0.3), Millisecondes(40.0))
        );
        let Reglages::Bete(b) = Genre::Bete.typer(&[0.5, 2.0, -3.0, 0.9, 1.0, 0.0]) else {
            panic!()
        };
        assert_eq!((b.bete, b.hauteur), (Animal::Loup, DemiTons(-3.0)));
    }

    #[test]
    fn le_cadran_fait_l_aller_retour() {
        for g in Genre::TOUS {
            for r in g.reglages() {
                for v in [r.min, r.defaut, r.max] {
                    assert!(
                        (r.valeur(r.position(v)) - v).abs() < (r.max - r.min) * 1e-3,
                        "{g:?} {} {v}",
                        r.nom
                    );
                }
            }
        }
    }

    #[test]
    fn une_valeur_ecrite_est_toujours_bornee() {
        let r = &Genre::Echo.reglages()[2];
        assert_eq!(r.lire("99"), Some(r.max));
        assert_eq!(r.lire("NaN"), None);
        assert_eq!(r.lire("inf"), None);
        assert_eq!(Genre::Bete.reglages()[1].lire("bête"), Some(4.0));
    }
}
