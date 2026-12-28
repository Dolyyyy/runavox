//! La palette du Labo : des effets déjà réglés, avec un nom qui parle.
use crate::genres::{Genre, Valeurs};
use std::sync::LazyLock;

/// Rayon de la palette. L'ordre est celui de l'écran.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Famille {
    Personnages,
    Gorge,
    Creatures,
    Matiere,
    Lieux,
    Ambiances,
    Tonalite,
}

pub const FAMILLES: [Famille; 7] = [
    Famille::Personnages,
    Famille::Gorge,
    Famille::Creatures,
    Famille::Matiere,
    Famille::Lieux,
    Famille::Ambiances,
    Famille::Tonalite,
];

impl Famille {
    #[must_use]
    pub fn nom(self) -> &'static str {
        match self {
            Self::Personnages => "Personnages",
            Self::Gorge => "Gorge",
            Self::Creatures => "Créatures",
            Self::Matiere => "Matière",
            Self::Lieux => "Lieux",
            Self::Ambiances => "Ambiances",
            Self::Tonalite => "Tonalité",
        }
    }

    #[must_use]
    pub fn icone(self) -> &'static str {
        match self {
            Self::Personnages => "wizard-face",
            Self::Gorge => "sharp-lips",
            Self::Creatures => "werewolf",
            Self::Matiere => "metal-bar",
            Self::Lieux => "castle",
            Self::Ambiances => "raining",
            Self::Tonalite => "settings-knobs",
        }
    }
}

/// Une pastille de la palette : un effet déjà réglé.
#[derive(Debug)]
pub struct Modele {
    /// Écrit dans les voix et les codes de partage. Ne jamais le changer.
    pub id: &'static str,
    pub nom: &'static str,
    pub icone: &'static str,
    pub famille: Famille,
    pub description: &'static str,
    pub genre: Genre,
    pub valeurs: Valeurs,
    pub dosage: f32,
}

/// Toutes les pastilles, famille par famille.
pub static MODELES: LazyLock<Vec<Modele>> = LazyLock::new(|| {
    FAMILLES
        .into_iter()
        .flat_map(|famille| pastilles(famille).iter().map(move |p| p.modele(famille)))
        .collect()
});

#[must_use]
pub fn modele(id: &str) -> Option<&'static Modele> {
    MODELES.iter().find(|modele| modele.id == id)
}

/// Une ligne des tableaux ci-dessous.
struct Pastille {
    id: &'static str,
    nom: &'static str,
    icone: &'static str,
    genre: Genre,
    /// Ce qui change par rapport aux valeurs de départ du genre, comme dans un fichier de voix.
    reglages: &'static str,
    description: &'static str,
}

const fn pastille(
    id: &'static str,
    nom: &'static str,
    icone: &'static str,
    genre: Genre,
    reglages: &'static str,
    description: &'static str,
) -> Pastille {
    Pastille {
        id,
        nom,
        icone,
        genre,
        reglages,
        description,
    }
}

impl Pastille {
    fn modele(&self, famille: Famille) -> Modele {
        Modele {
            id: self.id,
            nom: self.nom,
            icone: self.icone,
            famille,
            description: self.description,
            genre: self.genre,
            valeurs: self.valeurs(),
            dosage: 1.0,
        }
    }

    /// Une faute dans les tableaux arrête tout : un test construit la palette entière.
    fn valeurs(&self) -> Valeurs {
        let mut valeurs = self.genre.defauts();
        for mot in self.reglages.split_whitespace() {
            let lue = mot.split_once('=').and_then(|(cle, texte)| {
                let (place, reglage) = self.genre.reglage(cle)?;
                let valeur = reglage.lire_brut(texte)?;
                reglage.accepte(valeur).then_some((place, valeur))
            });
            let (place, valeur) =
                lue.unwrap_or_else(|| panic!("pastille {} : « {mot} » est faux", self.id));
            valeurs[place] = valeur;
        }
        valeurs
    }
}

/// Une ligne par pastille se relit mieux qu'un bloc de huit lignes, d'où `rustfmt::skip`.
#[rustfmt::skip]
fn pastilles(famille: Famille) -> &'static [Pastille] {
    match famille {
        Famille::Personnages => const { &[
            pastille("geant",     "Géant",         "giant",       Genre::Hauteur, "h=-7 t=-5.5 e=0.8 a=0.8",  "Un corps énorme : tout est plus grave et plus lent"),
            pastille("ogre",      "Ogre",          "ogre",        Genre::Hauteur, "h=-5 t=-4 e=1.2 a=0.8",    "Large et bourru"),
            pastille("seigneur",  "Seigneur",      "crown",       Genre::Hauteur, "h=-3 t=-1.8 e=0.7 a=0.7",  "Posé, sûr de lui"),
            pastille("vieillard", "Vieillard",     "beard",       Genre::Hauteur, "h=1.5 t=-0.6 e=1.1 a=0.6", "Une voix d'homme qui a vécu"),
            pastille("adulte",    "Voix d'homme",  "male",        Genre::Hauteur, "h=0 t=-0.4 a=1",           "Ramène n'importe quelle voix vers celle d'un homme"),
            pastille("dame",      "Voix de femme", "female",      Genre::Hauteur, "h=8.5 t=2.6 e=1.15 a=1",   "Ramène n'importe quelle voix vers celle d'une femme"),
            pastille("enfant",    "Enfant",        "baby-face",   Genre::Hauteur, "h=13 t=4.6 e=1.3 a=1",     "Petite voix claire"),
            pastille("gnome",     "Gobelin",       "goblin-head", Genre::Hauteur, "h=6 t=4.2 e=1.7 a=0.8",    "Petit, nerveux, qui monte dans les aigus"),
            pastille("elfe",      "Elfe",          "elf-ear",     Genre::Hauteur, "h=11 t=5.5 e=1.5 a=0.8",   "Minuscule et craintif"),
            pastille("lutin",     "Lutin",         "fairy",       Genre::Hauteur, "h=15 t=7.5 e=1.8 a=0.8",   "Tient dans une poche"),
            pastille("sorciere",  "Sorcière",      "witch-face",  Genre::Hauteur, "h=7 t=1.6 e=1.6 a=0.9",    "Aigre, qui part dans les hauteurs"),
            pastille("spectral",  "Voix glacée",   "cowled",      Genre::Hauteur, "h=2 t=-1 e=0.45 a=0.6",    "Haute et presque sans émotion"),
        ] },
        Famille::Gorge => const { &[
            pastille("hauteur",    "Hauteur",        "sing",             Genre::Hauteur,     "",                      "Change la hauteur et la taille de la voix"),
            pastille("grave",      "Plus grave",     "anvil",            Genre::Hauteur,     "h=-4 t=-1.5",           "Descend la voix"),
            pastille("aigu",       "Plus aigu",      "feather",          Genre::Hauteur,     "h=4 t=1.5",             "Monte la voix"),
            pastille("expression", "Théâtral",       "theater",          Genre::Hauteur,     "e=1.7",                 "Exagère tes intonations"),
            pastille("froid",      "Sans émotion",   "iron-mask",        Genre::Hauteur,     "e=0.3",                 "Écrase tes intonations"),
            pastille("tremble",    "Tremblement",    "vibrating-ball",   Genre::Tremblement, "",                      "Voix chevrotante"),
            pastille("frisson",    "Frisson",        "psychic-waves",    Genre::Tremblement, "f=0.35 v=9",            "Petit tremblement rapide, de peur ou de froid"),
            pastille("rauque",     "Rauque",         "screaming",        Genre::Rauque,      "",                      "Une gorge qui racle"),
            pastille("souffle",    "Souffle",        "wind-slap",        Genre::Souffle,     "",                      "De l'air dans la voix"),
            pastille("murmure",    "Murmure",        "sharp-lips",       Genre::Souffle,     "f=1",                   "Chuchote à ta place"),
            pastille("note",       "Une seule note", "robot-golem",      Genre::Note,        "",                      "Ne monte et ne descend plus"),
            pastille("chant",      "Voix chantée",   "harp",             Genre::Chant,       "",                      "Accroche ta voix à une gamme"),
            pastille("double",     "Double",         "double-face-mask", Genre::Double,      "",                      "Une deuxième voix parle avec toi"),
            pastille("octave",     "Ombre grave",    "hooded-figure",    Genre::Double,      "f=0.5 h=-12 t=-3 r=12", "Ton double, une octave plus bas"),
            pastille("ange",       "Ombre aiguë",    "angel-outfit",     Genre::Double,      "f=0.3 h=12 t=1 r=25",   "Ton double, une octave plus haut"),
            pastille("foule",      "Foule",          "three-friends",    Genre::Foule,       "",                      "Plusieurs personnes disent la même chose"),
        ] },
        Famille::Creatures => const { &[
            pastille("b-troll",    "Troll",         "troll",        Genre::Bete,  "s=Troll",                     "De vrais grognements de troll articulent tes mots"),
            pastille("b-fauve",    "Fauve",         "lion",         Genre::Bete,  "s=Fauve f=0.7",               "Feulements et crocs"),
            pastille("b-loup",     "Loup",          "werewolf",     Genre::Bete,  "s=Loup f=0.7",                "La bête gronde sous chaque mot"),
            pastille("b-dragon",   "Dragon",        "dragon-head",  Genre::Bete,  "s=Dragon f=0.8 h=-3 a=0.55",  "Un grondement immense"),
            pastille("b-bete",     "Bête",          "bear-face",    Genre::Bete,  "s=Bête",                      "Grosse bête indéfinissable"),
            pastille("b-monstre",  "Monstre",       "daemon-skull", Genre::Bete,  "s=Monstre f=0.7",             "Gueule pleine de dents"),
            pastille("b-spectre",  "Spectre",       "spectre",      Genre::Bete,  "s=Spectre f=0.7 a=0.8",       "Des plaintes de fantômes disent tes mots"),
            pastille("b-insecte",  "Insecte",       "insect-jaws",  Genre::Bete,  "s=Insecte f=0.6 a=0.6",       "Cliquetis et mandibules"),
            pastille("b-vase",     "Vase",          "slime",        Genre::Bete,  "s=Vase f=0.7 a=0.6",          "Ça gargouille"),
            pastille("b-gnome",    "Petite bête",   "monkey",       Genre::Bete,  "s=Gnome f=0.5",               "Un petit animal bavard"),
            pastille("b-souffle",  "Souffle froid", "grim-reaper",  Genre::Bete,  "s=Souffle f=0.8 a=0.9 v=0.5", "Un souffle dit tes mots"),
            pastille("r-souffle",  "Respiration",   "lungs",        Genre::Repos, "s=Souffle f=0.5",             "On t'entend respirer après tes phrases"),
            pastille("r-grogne",   "Grognements",   "ogre",         Genre::Repos, "s=Troll f=0.5",               "Grogne quand tu te tais"),
            pastille("r-fauve",    "Feulements",    "bear-head",    Genre::Repos, "s=Fauve f=0.45",              "Gronde quand tu te tais"),
            pastille("r-plainte",  "Plaintes",      "haunting",     Genre::Repos, "s=Spectre f=0.4 d=2.4",       "Gémit quand tu te tais"),
            pastille("r-cliquete", "Cliquetis",     "spider-face",  Genre::Repos, "s=Insecte f=0.4 d=0.8",       "Cliquette quand tu te tais"),
        ] },
        Famille::Matiere => const { &[
            pastille("cinema",     "Voix de cinéma",    "strong",            Genre::Compresseur, "",             "Dense, proche, puissante"),
            pastille("sature",     "Saturation",        "shouting",          Genre::Saturation,  "",             "Voix qui crache"),
            pastille("enfer",      "Feu d'enfer",       "fire-breath",       Genre::Saturation,  "f=0.7 t=3500", "Voix brûlée"),
            pastille("metal",      "Métal",             "metal-bar",         Genre::Metal,       "",             "Vibration métallique"),
            pastille("cristal",    "Cristal",           "glass-shot",        Genre::Metal,       "f=0.35 n=740", "Tinte comme du verre"),
            pastille("abime",      "Son abîmé",         "cracked-mask",      Genre::Abime,       "",             "Vieille machine cassée"),
            pastille("choeur",     "Dédoublement",      "duality-mask",      Genre::Choeur,      "",             "Large et flottant"),
            pastille("tourbillon", "Tourbillon",        "whirlwind",         Genre::Tourbillon,  "",             "Balayage magique"),
            pastille("inverse",    "Inverser",          "swirl-ring",        Genre::Inverse,     "",             "Ta voix revient à l'envers, comme un sortilège"),
            pastille("battement",  "Battement",         "pendulum-swing",    Genre::Battement,   "",             "Le volume palpite"),
            pastille("ailes",      "Battement d'ailes", "wave-crest",        Genre::Battement,   "f=0.7 v=22",   "Hache la voix très vite"),
            pastille("tuyau",      "Tuyau",             "lead-pipe",         Genre::Tuyau,       "",             "Parle dans un tuyau"),
            pastille("armure",     "Armure",            "black-knight-helm", Genre::Tuyau,       "f=0.6 n=260",  "Résonne dans le métal"),
            pastille("bouteille",  "Bouteille",         "bubbling-flask",    Genre::Tuyau,       "f=0.65 n=520", "Enfermé dans une fiole"),
        ] },
        Famille::Lieux => const { &[
            pastille("salle",        "Salle",         "doorway",          Genre::Salle,       "",                          "Une pièce ordinaire"),
            pastille("placard",      "Placard",       "locked-chest",     Genre::Salle,       "f=0.35 t=0.03 c=0.2 d=0",   "Tout petit et étouffé"),
            pastille("bain",         "Salle de bain", "bathtub",          Genre::Salle,       "f=0.4 t=0.18 c=0.95 d=2",   "Carrelage partout"),
            pastille("couloir",      "Couloir",       "secret-door",      Genre::Salle,       "f=0.35 t=0.4 c=0.7 d=8",    "Un long couloir de pierre"),
            pastille("cachot",       "Cachot",        "dungeon-gate",     Genre::Salle,       "f=0.42 t=0.45 c=0.35 d=10", "Humide et sombre"),
            pastille("escalier",     "Tour",          "evil-tower",       Genre::Salle,       "f=0.45 t=0.6 c=0.75 d=18",  "Dans l'escalier d'une tour"),
            pastille("grande-salle", "Grande salle",  "castle",           Genre::Salle,       "f=0.38 t=0.72 c=0.5 d=28",  "Un banquet sous un haut plafond"),
            pastille("grotte",       "Grotte",        "underground-cave", Genre::Salle,       "f=0.5 t=0.8 c=0.4 d=35",    "Au fond d'une caverne"),
            pastille("cathedrale",   "Cathédrale",    "church",           Genre::Salle,       "f=0.5 t=0.97 c=0.6 d=45",   "Une nef immense"),
            pastille("miroitement",  "Miroitement",   "crystal-ball",     Genre::Miroitement, "",                          "Ta voix laisse une traînée de lumière"),
            pastille("au-dela",      "Au-delà",       "cloud-ring",       Genre::Salle,       "f=0.8 t=1 c=0.3 d=80",      "Plus aucun mur"),
            pastille("foret",        "Forêt",         "forest",           Genre::Echo,        "f=0.18 d=140 r=0.3",        "Les troncs renvoient un peu ta voix"),
            pastille("echo",         "Écho",          "echo-ripples",     Genre::Echo,        "",                          "Se répète"),
            pastille("montagne",     "Montagne",      "mountains",        Genre::Echo,        "f=0.45 d=520 r=0.45",       "Se répète au loin"),
            pastille("ricochet",     "Ricochet",      "ultrasound",       Genre::Echo,        "f=0.45 d=95 r=0.55",        "Rebondit très vite"),
        ] },
        Famille::Ambiances => const { &[
            pastille("f-vent",       "Vent",         "tornado",         Genre::Fond, "s=Vent",                "Le vent souffle derrière toi"),
            pastille("f-feu",        "Feu",          "campfire",        Genre::Fond, "s=Feu f=0.45",          "La cheminée craque"),
            pastille("f-pluie",      "Pluie",        "raining",         Genre::Fond, "s=Pluie",               "Il pleut"),
            pastille("f-riviere",    "Rivière",      "river",           Genre::Fond, "s=Rivière",             "L'eau coule à côté"),
            pastille("f-chaudron",   "Chaudron",     "boiling-bubbles", Genre::Fond, "s=Chaudron",            "Ça bout"),
            pastille("f-grotte",     "Gouttes",      "well",            Genre::Fond, "s=Grotte",              "Des gouttes tombent au loin"),
            pastille("f-souterrain", "Souterrain",   "stairs",          Genre::Fond, "s=Souterrain",          "Grondement sous la terre"),
            pastille("f-inquiet",    "Inquiétant",   "eyeball",         Genre::Fond, "s=Inquiétant f=0.25",   "Quelque chose approche"),
            pastille("f-spectres",   "Spectres",     "ghost",           Genre::Fond, "s=Spectres f=0.3",      "Des présences autour de toi"),
            pastille("f-tombe",      "Outre-tombe",  "death-skull",     Genre::Fond, "s=Outre-tombe f=0.4",   "Le vide"),
            pastille("f-magie",      "Magie",        "magic-swirl",     Genre::Fond, "s=Magie f=0.2",         "Scintille doucement"),
            pastille("f-radio",      "Grésillement", "static-waves",    Genre::Fond, "s=Grésillement f=0.35", "Vieux poste"),
        ] },
        Famille::Tonalite => const { &[
            pastille("volume",    "Volume",            "speaker",        Genre::Volume,    "",                     "Plus fort ou moins fort"),
            pastille("egal",      "Égaliseur",         "settings-knobs", Genre::Egaliseur, "",                     "Cinq réglages de tonalité"),
            pastille("profond",   "Profond",           "weight-scale",   Genre::Egaliseur, "g=6 b=2 m=-2 p=1 a=2", "Du coffre sans perdre les mots"),
            pastille("brillant",  "Brillant",          "sparkles",       Genre::Egaliseur, "g=-3 p=3 a=6",         "Clair et tranchant"),
            pastille("filtre",    "Filtre",            "sound-waves",    Genre::Filtre,    "",                     "Coupe les graves et les aigus"),
            pastille("radio",     "Radio",             "radio-tower",    Genre::Filtre,    "h=3000 b=420",         "Petit haut-parleur"),
            pastille("etouffe",   "Derrière la porte", "wooden-door",    Genre::Filtre,    "h=750 b=20",           "De l'autre côté du mur"),
            pastille("sous-leau", "Sous l'eau",        "drowning",       Genre::Filtre,    "h=520 b=20",           "La tête dans le lac"),
            pastille("nez",       "Nasillard",         "nose-side",      Genre::Resonance, "f=11 n=1250",          "Parle du nez"),
            pastille("gorge",     "Gorge",             "talk",           Genre::Resonance, "f=8 n=420",            "Parle du fond de la gorge"),
            pastille("dents",     "Sifflant",          "snake-tongue",   Genre::Resonance, "f=10 n=5200",          "Fait siffler les s"),
        ] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voix::icone_existe;
    use std::collections::HashSet;

    #[test]
    fn chaque_pastille_est_unique_et_complete() {
        let (mut ids, mut noms) = (HashSet::new(), HashSet::new());
        for m in MODELES.iter() {
            assert!(ids.insert(m.id), "identifiant {} en double", m.id);
            assert!(
                noms.insert((m.famille, m.nom)),
                "nom {} en double dans sa famille",
                m.nom
            );
            assert_eq!(crate::voix::slug(m.id), m.id);
            assert!(!m.nom.is_empty() && !m.description.is_empty(), "{}", m.id);
            assert!(icone_existe(m.icone), "{} : icône {}", m.id, m.icone);
        }
    }

    #[test]
    fn chaque_pastille_reste_dans_les_bornes_de_ses_reglages() {
        for m in MODELES.iter() {
            for (reglage, valeur) in m.genre.reglages().iter().zip(m.valeurs) {
                assert!(reglage.accepte(valeur), "{} : {}", m.id, reglage.nom);
            }
        }
    }

    #[test]
    fn chaque_genre_et_chaque_famille_ont_une_pastille() {
        for genre in Genre::TOUS {
            assert!(MODELES.iter().any(|m| m.genre == *genre), "{genre:?}");
        }
        for (rang, famille) in FAMILLES.into_iter().enumerate() {
            assert_eq!(famille as usize, rang);
            assert!(icone_existe(famille.icone()), "{famille:?}");
            assert!(MODELES.iter().any(|m| m.famille == famille), "{famille:?}");
        }
    }
}
