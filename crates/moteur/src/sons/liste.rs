//! La table des bruitages livrés avec l'appli.

/// Où ranger un bruitage à l'écran.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rayon {
    Epouvante,
    Rires,
    Creatures,
    Magie,
    Chateau,
    Combat,
    Tension,
    Ambiances,
}

impl Rayon {
    pub const TOUS: [Self; 8] = [
        Self::Epouvante,
        Self::Rires,
        Self::Creatures,
        Self::Magie,
        Self::Chateau,
        Self::Combat,
        Self::Tension,
        Self::Ambiances,
    ];

    #[must_use]
    pub fn nom(self) -> &'static str {
        match self {
            Self::Epouvante => "Épouvante",
            Self::Rires => "Rires et foules",
            Self::Creatures => "Créatures",
            Self::Magie => "Magie",
            Self::Chateau => "Château",
            Self::Combat => "Combat",
            Self::Tension => "Tension",
            Self::Ambiances => "Ambiances",
        }
    }
}

/// Un bruitage livré.
#[derive(Debug)]
pub struct Bruit {
    /// Gardé dans les réglages du joueur (raccourcis, volumes). Ne jamais le changer.
    /// `s-` : un son bref. `l-` : une ambiance, qui tourne en boucle.
    pub id: &'static str,
    pub nom: &'static str,
    pub icone: &'static str,
    pub rayon: Rayon,
}

const fn bruit(rayon: Rayon, id: &'static str, nom: &'static str, icone: &'static str) -> Bruit {
    Bruit {
        id,
        nom,
        icone,
        rayon,
    }
}

/// Une ligne par bruitage se relit mieux qu'un bloc de six lignes, d'où `rustfmt::skip`.
#[rustfmt::skip]
pub const LIVRES: &[Bruit] = &[
    bruit(Rayon::Epouvante,  "s-comptine",      "Rires d'enfants hantés",   "puppet"),
    bruit(Rayon::Epouvante,  "s-enfants",       "Enfants qui rient",        "kid-slide"),
    bruit(Rayon::Epouvante,  "s-gloussent",     "Gloussements",             "three-friends"),
    bruit(Rayon::Epouvante,  "s-fillette",      "Rire de fillette",         "voodoo-doll"),
    bruit(Rayon::Epouvante,  "s-fillette2",     "Rire de poupée",           "matryoshka-dolls"),
    bruit(Rayon::Epouvante,  "s-bebe",          "Bébé qui pleure",          "baby-face"),
    bruit(Rayon::Epouvante,  "s-boite-musique", "Piano jouet",              "piano-keys"),
    bruit(Rayon::Epouvante,  "s-berceuse",      "Boîte à musique",          "musical-notes"),
    bruit(Rayon::Epouvante,  "s-femme-cri",     "Hurlement de femme",       "screaming"),
    bruit(Rayon::Epouvante,  "s-hysterie",      "Cri d'hystérie",           "mirror-mirror"),
    bruit(Rayon::Epouvante,  "s-frayeur",       "Cri de frayeur",           "surprised"),
    bruit(Rayon::Epouvante,  "s-cri",           "Cri strident",             "sharp-lips"),
    bruit(Rayon::Epouvante,  "s-homme-mort",    "Cri d'agonie",             "coffin"),
    bruit(Rayon::Epouvante,  "s-damnes",        "Cris des damnés",          "skull-crossed-bones"),
    bruit(Rayon::Epouvante,  "s-sanglots",      "Sanglots",                 "tear-tracks"),
    bruit(Rayon::Epouvante,  "s-douleur",       "Gémissements",             "despair"),
    bruit(Rayon::Epouvante,  "s-sanglots-rire", "Sanglots et rires",        "drama-masks"),
    bruit(Rayon::Epouvante,  "s-demon",         "Horde de démons",          "daemon-skull"),
    bruit(Rayon::Epouvante,  "s-chuchote",      "Murmure de mutant",        "tongue"),
    bruit(Rayon::Epouvante,  "s-rale",          "Râle caverneux",           "death-skull"),
    bruit(Rayon::Epouvante,  "s-agonie",        "Dernier souffle",          "tombstone"),
    bruit(Rayon::Epouvante,  "s-respire",       "Essoufflé",                "lungs"),
    bruit(Rayon::Epouvante,  "s-souffle",       "Respiration toute proche", "nose-side"),
    bruit(Rayon::Epouvante,  "s-fantome",       "Fantôme",                  "ghost"),
    bruit(Rayon::Epouvante,  "s-plainte",       "Longue plainte",           "haunting"),
    bruit(Rayon::Epouvante,  "s-plainte2",      "Plainte sourde",           "spectre"),
    bruit(Rayon::Epouvante,  "s-violon",        "Violon inquiétant",        "violin"),
    bruit(Rayon::Epouvante,  "s-piano",         "Cordes de piano",          "harp"),

    bruit(Rayon::Rires,      "s-rire1",         "Rire dément",              "imp-laugh"),
    bruit(Rayon::Rires,      "s-rire2",         "Rire cruel",               "devil-mask"),
    bruit(Rayon::Rires,      "s-rire3",         "Rire grave",               "cowled"),
    bruit(Rayon::Rires,      "s-rire4",         "Rire de spectre",          "ceremonial-mask"),
    bruit(Rayon::Rires,      "s-ricane",        "Ricanement de sorcière",   "witch-face"),
    bruit(Rayon::Rires,      "s-rire-homme",    "Rire d'homme",             "male"),
    bruit(Rayon::Rires,      "s-rire-fou",      "Fou rire",                 "jester-hat"),
    bruit(Rayon::Rires,      "s-rire-femme",    "Rire de femme",            "female"),
    bruit(Rayon::Rires,      "s-gobelins",      "Gobelins hilares",         "goblin-head"),
    bruit(Rayon::Rires,      "s-taverne-rire",  "Ivrognes hilares",         "beer-stein"),
    bruit(Rayon::Rires,      "s-moque",         "Moqueries",                "double-face-mask"),
    bruit(Rayon::Rires,      "s-foule-joie",    "Foule en joie",            "public-speaker"),
    bruit(Rayon::Rires,      "s-applaudit",     "Applaudissements",         "theater"),
    bruit(Rayon::Rires,      "s-hue",           "Huées",                    "thumb-down"),
    bruit(Rayon::Rires,      "s-surprise",      "Femme surprise",           "talk"),

    bruit(Rayon::Creatures,  "s-rugit",         "Rugissement énorme",       "dragon-head"),
    bruit(Rayon::Creatures,  "s-rugit2",        "Monstre géant",            "giant"),
    bruit(Rayon::Creatures,  "s-dragon",        "Dragon",                   "dragon-breath"),
    bruit(Rayon::Creatures,  "s-troll",         "Troll en colère",          "troll"),
    bruit(Rayon::Creatures,  "s-cyclope",       "Cyclope",                  "eyeball"),
    bruit(Rayon::Creatures,  "s-bete",          "Rugissement",              "bear-head"),
    bruit(Rayon::Creatures,  "s-monstre",       "Grognement",               "gargoyle"),
    bruit(Rayon::Creatures,  "s-lion",          "Lion",                     "lion"),
    bruit(Rayon::Creatures,  "s-loup",          "Loup-garou",               "werewolf"),
    bruit(Rayon::Creatures,  "s-hurle",         "Hurlement de loup",        "direwolf"),
    bruit(Rayon::Creatures,  "s-meute",         "Meute au loin",            "night-sky"),
    bruit(Rayon::Creatures,  "s-aboie",         "Aboiement",                "bear-face"),
    bruit(Rayon::Creatures,  "s-chat",          "Chats en colère",          "cat"),
    bruit(Rayon::Creatures,  "s-cheval",        "Hennissement",             "horse-head"),
    bruit(Rayon::Creatures,  "s-galop",         "Galop",                    "trample"),
    bruit(Rayon::Creatures,  "s-hibou",         "Hululement",               "owl"),
    bruit(Rayon::Creatures,  "s-corbeau",       "Corbeau",                  "raven"),
    bruit(Rayon::Creatures,  "s-aigle",         "Aigle",                    "eagle-head"),
    bruit(Rayon::Creatures,  "s-ailes",         "Grandes ailes",            "feathered-wing"),
    bruit(Rayon::Creatures,  "s-envol",         "Envol",                    "bat-wing"),
    bruit(Rayon::Creatures,  "s-chauves",       "Chauves-souris",           "bat"),
    bruit(Rayon::Creatures,  "s-serpent",       "Sifflement de serpent",    "snake-tongue"),
    bruit(Rayon::Creatures,  "s-crapaud",       "Crapaud",                  "frog"),
    bruit(Rayon::Creatures,  "s-lutin",         "Lutin",                    "fairy"),
    bruit(Rayon::Creatures,  "s-rot",           "Gros rot",                 "ogre"),
    bruit(Rayon::Creatures,  "s-ronfle",        "Ronflement",               "old-king"),

    bruit(Rayon::Magie,      "s-sort",          "Sort lancé",               "fairy-wand"),
    bruit(Rayon::Magie,      "s-sort1",         "Sort qui fuse",            "crystal-wand"),
    bruit(Rayon::Magie,      "s-sort2",         "Sort bref",                "sparkles"),
    bruit(Rayon::Magie,      "s-sort3",         "Salve de sorts",           "psychic-waves"),
    bruit(Rayon::Magie,      "s-impact",        "Impact de sort",           "explosion-rays"),
    bruit(Rayon::Magie,      "s-transplanage",  "Transplanage",             "whirlwind"),
    bruit(Rayon::Magie,      "s-carillon",      "Carillon magique",         "magic-swirl"),
    bruit(Rayon::Magie,      "s-cristal",       "Cristal",                  "crystal-ball"),
    bruit(Rayon::Magie,      "s-eclair",        "Foudre",                   "lightning-storm"),
    bruit(Rayon::Magie,      "s-feu1",          "Boule de feu",             "fireball"),
    bruit(Rayon::Magie,      "s-feu3",          "Jet de feu",               "fire-breath"),
    bruit(Rayon::Magie,      "s-feu2",          "Embrasement",              "fire-ring"),
    bruit(Rayon::Magie,      "s-explosion",     "Explosion",                "falling-bomb"),
    bruit(Rayon::Magie,      "s-explosion2",    "Explosion et débris",      "falling-rocks"),

    bruit(Rayon::Chateau,    "s-porte",         "Porte qui grince",         "wooden-door"),
    bruit(Rayon::Chateau,    "s-porte2",        "Porte immense",            "temple-gate"),
    bruit(Rayon::Chateau,    "s-claque",        "Porte qui claque",         "entry-door"),
    bruit(Rayon::Chateau,    "s-fracas",        "Porte fracassée",          "doorway"),
    bruit(Rayon::Chateau,    "s-coups",         "On frappe à la porte",     "secret-door"),
    bruit(Rayon::Chateau,    "s-serrure",       "Serrure",                  "key"),
    bruit(Rayon::Chateau,    "s-plancher",      "Plancher qui craque",      "snail"),
    bruit(Rayon::Chateau,    "s-pas",           "Pas dans l'escalier",      "stairs"),
    bruit(Rayon::Chateau,    "s-degringole",    "Chute dans l'escalier",    "falling"),
    bruit(Rayon::Chateau,    "s-chute",         "Chute",                    "fall-down"),
    bruit(Rayon::Chateau,    "s-chaines",       "Chaînes traînées",         "crossed-chains"),
    bruit(Rayon::Chateau,    "s-racle",         "Métal qui racle",          "triple-scratches"),
    bruit(Rayon::Chateau,    "s-cloche",        "Cloche du château",        "ringing-bell"),
    bruit(Rayon::Chateau,    "s-glas",          "Glas",                     "church"),
    bruit(Rayon::Chateau,    "s-volee",         "Volée de cloches",         "castle"),
    bruit(Rayon::Chateau,    "s-clochette",     "Clochette",                "ringing-bell"),
    bruit(Rayon::Chateau,    "s-horloge",       "Tic-tac",                  "pendulum-swing"),
    bruit(Rayon::Chateau,    "s-coup-horloge",  "L'horloge sonne",          "clock-tower"),
    bruit(Rayon::Chateau,    "s-livre",         "Pages tournées",           "spell-book"),
    bruit(Rayon::Chateau,    "s-pieces",        "Pièces d'or",              "coins"),
    bruit(Rayon::Chateau,    "s-verre",         "Verre brisé",              "glass-shot"),
    bruit(Rayon::Chateau,    "s-eau",           "Plouf",                    "water-splash"),
    bruit(Rayon::Chateau,    "s-train",         "Sifflet du train",         "steam-locomotive"),

    bruit(Rayon::Combat,     "s-epees",         "Duel à l'épée",            "crossed-swords"),
    bruit(Rayon::Combat,     "s-lame",          "Lame",                     "sword-spin"),
    bruit(Rayon::Combat,     "s-taille",        "Épée tirée",               "sword-wound"),
    bruit(Rayon::Combat,     "s-fleches",       "Volée de flèches",         "arrow-flights"),
    bruit(Rayon::Combat,     "s-fouet",         "Fouet",                    "whip"),
    bruit(Rayon::Combat,     "s-metal",         "Armure qui tombe",         "black-knight-helm"),
    bruit(Rayon::Combat,     "s-enclume",       "Fracas de métal",          "anvil-impact"),
    bruit(Rayon::Combat,     "s-belier",        "Bélier",                   "siege-ram"),
    bruit(Rayon::Combat,     "s-gibet",         "Trappe du gibet",          "executioner-hood"),
    bruit(Rayon::Combat,     "s-pierres",       "Éboulement",               "mountains"),
    bruit(Rayon::Combat,     "s-arbre",         "Arbre qui gémit",          "evil-tree"),

    bruit(Rayon::Tension,    "s-coeur",         "Battement de cœur",        "heart-beats"),
    bruit(Rayon::Tension,    "s-tambour",       "Tambours de guerre",       "drum"),
    bruit(Rayon::Tension,    "s-tribal",        "Percussions tribales",     "tribal-mask"),
    bruit(Rayon::Tension,    "s-roulement",     "Roulement de tambour",     "metal-disc"),
    bruit(Rayon::Tension,    "s-cor",           "Cor de chasse",            "hunting-horn"),
    bruit(Rayon::Tension,    "s-clairon",       "Clairon",                  "bugle-call"),
    bruit(Rayon::Tension,    "s-corne-brume",   "Corne de brume",           "sinking-ship"),
    bruit(Rayon::Tension,    "s-orgue",         "Orgue sinistre",           "pipe-organ"),
    bruit(Rayon::Tension,    "s-tension",       "Montée de tension",        "eyeball"),
    bruit(Rayon::Tension,    "s-gong",          "Gong",                     "gong"),
    bruit(Rayon::Tension,    "s-tonnerre",      "Tonnerre",                 "thunder-struck"),
    bruit(Rayon::Tension,    "s-tonnerre2",     "Orage qui éclate",         "cloud-ring"),
    bruit(Rayon::Tension,    "s-vent",          "Vent hanté",               "wind-slap"),

    bruit(Rayon::Ambiances,  "l-chant-fantome", "Vent qui chante",          "ghost"),
    bruit(Rayon::Ambiances,  "l-spectres",      "Nuée de spectres",         "spectre"),
    bruit(Rayon::Ambiances,  "l-inquiet",       "Présence inquiétante",     "death-skull"),
    bruit(Rayon::Ambiances,  "l-presence",      "Bête tapie",               "eyeball"),
    bruit(Rayon::Ambiances,  "l-coeur",         "Cœur qui bat",             "heart-beats"),
    bruit(Rayon::Ambiances,  "l-souterrain",    "Souterrain",               "underground-cave"),
    bruit(Rayon::Ambiances,  "l-crypte",        "Crypte aux chauves-souris","evil-bat"),
    bruit(Rayon::Ambiances,  "l-caverne",       "Vent de caverne",          "crypt-entrance"),
    bruit(Rayon::Ambiances,  "l-vent-fantome",  "Vent des morts",           "haunting"),
    bruit(Rayon::Ambiances,  "l-vent",          "Vent froid",               "wind-slap"),
    bruit(Rayon::Ambiances,  "l-blizzard",      "Blizzard",                 "snowing"),
    bruit(Rayon::Ambiances,  "l-orage",         "Orage",                    "lightning-storm"),
    bruit(Rayon::Ambiances,  "l-pluie",         "Pluie",                    "raining"),
    bruit(Rayon::Ambiances,  "l-grondement",    "La terre gronde",          "earth-crack"),
    bruit(Rayon::Ambiances,  "l-feu",           "Feu de camp",              "campfire"),
    bruit(Rayon::Ambiances,  "l-brasier",       "Brasier",                  "fireplace"),
    bruit(Rayon::Ambiances,  "l-chaudron",      "Chaudron qui bout",        "boiling-bubbles"),
    bruit(Rayon::Ambiances,  "l-foret",         "Forêt",                    "forest"),
    bruit(Rayon::Ambiances,  "l-nuit",          "Grillons la nuit",         "night-sky"),
    bruit(Rayon::Ambiances,  "l-marais",        "Marais",                   "swamp"),
    bruit(Rayon::Ambiances,  "l-riviere",       "Rivière",                  "river"),
    bruit(Rayon::Ambiances,  "l-torrent",       "Torrent",                  "wave-crest"),
    bruit(Rayon::Ambiances,  "l-mer",           "Bord de mer",              "big-wave"),
    bruit(Rayon::Ambiances,  "l-navire",        "Coque qui grince",         "sailboat"),
    bruit(Rayon::Ambiances,  "l-taverne",       "Taverne",                  "beer-stein"),
    bruit(Rayon::Ambiances,  "l-foule",         "Foule qui murmure",        "discussion"),
    bruit(Rayon::Ambiances,  "l-recreation",    "Cour de récréation",       "kid-slide"),
    bruit(Rayon::Ambiances,  "l-armee",         "Troupe au pas",            "boot-prints"),
    bruit(Rayon::Ambiances,  "l-bataille",      "Bataille",                 "crossed-swords"),
    bruit(Rayon::Ambiances,  "l-horloge",       "Vieille horloge",          "clockwork"),
    bruit(Rayon::Ambiances,  "l-mecanisme",     "Machine mystérieuse",      "cog"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voix::icone_existe;

    #[test]
    fn chaque_bruitage_est_unique_et_complet() {
        for (rang, bruit) in LIVRES.iter().enumerate() {
            let avant = &LIVRES[..rang];
            assert!(avant.iter().all(|b| b.id != bruit.id), "{bruit:?}");
            assert!(avant.iter().all(|b| b.nom != bruit.nom), "{bruit:?}");
            assert!(icone_existe(bruit.icone), "{bruit:?}");
        }
        for rayon in Rayon::TOUS {
            assert!(LIVRES.iter().any(|b| b.rayon == rayon), "{rayon:?}");
        }
    }
}
