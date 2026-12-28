//! La table des bruitages livrés avec l'appli.

/// Un bruitage livré.
#[derive(Debug)]
pub struct Bruit {
    /// Gardé dans les réglages du joueur (raccourcis, volumes). Ne jamais le changer.
    /// `s-` : un son bref. `l-` : une ambiance, qui tourne en boucle.
    pub id: &'static str,
    pub nom: &'static str,
    pub icone: &'static str,
    pub cat: &'static str,
}

const MAGIE: &str = "Magie";
const CREATURES: &str = "Créatures";
const RIRES: &str = "Rires et cris";
const CHATEAU: &str = "Château";
const TENSION: &str = "Tension";
const AMBIANCES: &str = "Ambiances";

pub const CATEGORIES: [&str; 6] = [MAGIE, CREATURES, RIRES, CHATEAU, TENSION, AMBIANCES];

const fn bruit(
    cat: &'static str,
    id: &'static str,
    nom: &'static str,
    icone: &'static str,
) -> Bruit {
    Bruit {
        id,
        nom,
        icone,
        cat,
    }
}

/// Une ligne par bruitage se relit mieux qu'un bloc de six lignes, d'où `rustfmt::skip`.
#[rustfmt::skip]
pub const LIVRES: &[Bruit] = &[
    bruit(MAGIE, "s-sort",         "Sort lancé",       "fairy-wand"),
    bruit(MAGIE, "s-sort1",        "Étincelles",       "sparkles"),
    bruit(MAGIE, "s-sort2",        "Sort bref",        "psychic-waves"),
    bruit(MAGIE, "s-impact",       "Impact de sort",   "explosion-rays"),
    bruit(MAGIE, "s-carillon",     "Carillon magique", "magic-swirl"),
    bruit(MAGIE, "s-transplanage", "Transplanage",     "whirlwind"),
    bruit(MAGIE, "s-feu1",         "Boule de feu",     "fireball"),
    bruit(MAGIE, "s-feu2",         "Flammes",          "fire-ring"),
    bruit(MAGIE, "s-feu3",         "Jet de feu",       "fire-breath"),
    bruit(MAGIE, "s-explosion",    "Explosion",        "explosion-rays"),
    bruit(CREATURES, "s-rugit",   "Rugissement énorme", "dragon-head"),
    bruit(CREATURES, "s-troll",   "Troll en colère",    "troll"),
    bruit(CREATURES, "s-bete",    "Rugissement",        "lion"),
    bruit(CREATURES, "s-monstre", "Grognement",         "daemon-skull"),
    bruit(CREATURES, "s-loup",    "Loup-garou",         "werewolf"),
    bruit(CREATURES, "s-hurle",   "Hurlement",          "direwolf"),
    bruit(CREATURES, "s-aboie",   "Aboiement",          "bear-face"),
    bruit(CREATURES, "s-hibou",   "Hululement",         "owl"),
    bruit(CREATURES, "s-lutin",   "Lutin",              "fairy"),
    bruit(CREATURES, "s-rot",     "Gros rot",           "ogre"),
    bruit(CREATURES, "s-ronfle",  "Ronflement",         "giant"),
    bruit(RIRES, "s-rire1",    "Rire dément",            "imp-laugh"),
    bruit(RIRES, "s-rire2",    "Rire cruel",             "devil-mask"),
    bruit(RIRES, "s-rire3",    "Rire grave",             "cowled"),
    bruit(RIRES, "s-rire4",    "Rire de spectre",        "ghost"),
    bruit(RIRES, "s-ricane",   "Ricanement de sorcière", "witch-face"),
    bruit(RIRES, "s-cri",      "Cri strident",           "screaming"),
    bruit(RIRES, "s-plainte",  "Longue plainte",         "haunting"),
    bruit(RIRES, "s-plainte2", "Gémissement",            "spectre"),
    bruit(RIRES, "s-fantome",  "Fantôme",                "ghost"),
    bruit(RIRES, "s-respire",  "Essoufflé",              "lungs"),
    bruit(RIRES, "s-souffle",  "Souffle glacé",          "grim-reaper"),
    bruit(CHATEAU, "s-cloche",    "Cloche du château", "ringing-bell"),
    bruit(CHATEAU, "s-clochette", "Clochette",         "ringing-bell"),
    bruit(CHATEAU, "s-gong",      "Gong",              "gong"),
    bruit(CHATEAU, "s-horloge",   "Horloge",           "clockwork"),
    bruit(CHATEAU, "s-porte",     "Porte qui grince",  "wooden-door"),
    bruit(CHATEAU, "s-porte2",    "Lourde porte",      "dungeon-gate"),
    bruit(CHATEAU, "s-claque",    "Porte qui claque",  "wooden-door"),
    bruit(CHATEAU, "s-serrure",   "Serrure",           "key"),
    bruit(CHATEAU, "s-chaines",   "Chaînes",           "crossed-chains"),
    bruit(CHATEAU, "s-metal",     "Armure qui tombe",  "black-knight-helm"),
    bruit(CHATEAU, "s-lame",      "Lame",              "sword-spin"),
    bruit(CHATEAU, "s-livre",     "Pages tournées",    "spell-book"),
    bruit(CHATEAU, "s-pieces",    "Pièces d'or",       "coins"),
    bruit(CHATEAU, "s-verre",     "Verre brisé",       "glass-shot"),
    bruit(CHATEAU, "s-pierres",   "Éboulement",        "mountains"),
    bruit(CHATEAU, "s-eau",       "Plouf",             "water-splash"),
    bruit(TENSION, "s-coeur",    "Battement de cœur",  "heart-beats"),
    bruit(TENSION, "s-tambour",  "Tambours de guerre", "drum"),
    bruit(TENSION, "s-cor",      "Cor de chasse",      "hunting-horn"),
    bruit(TENSION, "s-orgue",    "Orgue sinistre",     "pipe-organ"),
    bruit(TENSION, "s-tension",  "Montée de tension",  "eyeball"),
    bruit(TENSION, "s-tonnerre", "Tonnerre",           "lightning-storm"),
    bruit(AMBIANCES, "s-vent",       "Bourrasque",           "wind-slap"),
    bruit(AMBIANCES, "l-pluie",      "Pluie",                "raining"),
    bruit(AMBIANCES, "l-riviere",    "Rivière",              "river"),
    bruit(AMBIANCES, "l-chaudron",   "Chaudron qui bout",    "boiling-bubbles"),
    bruit(AMBIANCES, "l-souterrain", "Souterrain",           "underground-cave"),
    bruit(AMBIANCES, "l-inquiet",    "Présence inquiétante", "death-skull"),
    bruit(AMBIANCES, "l-spectres",   "Nuée de spectres",     "ghost"),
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
            assert!(
                avant
                    .iter()
                    .all(|b| (b.cat, b.nom) != (bruit.cat, bruit.nom)),
                "{bruit:?}"
            );
            assert!(icone_existe(bruit.icone), "{bruit:?}");
        }
        for categorie in CATEGORIES {
            assert!(LIVRES.iter().any(|b| b.cat == categorie), "{categorie}");
        }
    }
}
