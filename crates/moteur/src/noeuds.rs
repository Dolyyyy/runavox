//! Une voix est une chaîne d'effets posés dans l'ordre qu'on veut. Ici : la liste des
//! effets possibles, leurs réglages, et la façon de les écrire (voix livrées, fichiers, codes).
use crate::ancien::{Ambiance, Params};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};

use crate::genres::{Genre, MAX_REGLAGES, Reglage, Unite};

pub const MAX_NOEUDS: usize = 16;

pub const FAMILLES: [(&str, &str); 7] = [
    ("Personnages", "wizard-face"),
    ("Gorge", "sharp-lips"),
    ("Créatures", "werewolf"),
    ("Matière", "metal-bar"),
    ("Lieux", "castle"),
    ("Ambiances", "raining"),
    ("Tonalité", "settings-knobs"),
];

/// Une pastille de la palette : un effet déjà réglé, avec un nom qui parle.
pub struct Modele {
    pub id: &'static str,
    pub nom: &'static str,
    pub icone: &'static str,
    pub famille: usize,
    pub description: &'static str,
    pub genre: Genre,
    pub valeurs: [f32; MAX_REGLAGES],
    pub dosage: f32,
}

macro_rules! modeles { ($($fam:literal { $($id:literal $nom:literal $ic:literal $g:ident $val:literal $desc:literal)* })*) => { vec![$($(Modele { id: $id, nom: $nom, icone: $ic, famille: $fam, description: $desc, genre: Genre::$g, valeurs: valeurs(Genre::$g, $val), dosage: 1.0 },)*)*] } }

fn valeurs(g: Genre, s: &str) -> [f32; MAX_REGLAGES] {
    let mut v = [0.0; MAX_REGLAGES];
    for (i, r) in g.reglages().iter().enumerate() {
        v[i] = r.defaut
    }
    for m in s.split_whitespace() {
        let (k, x) = m.split_once('=').unwrap_or_else(|| panic!("réglage : {m}"));
        let i = g
            .reglages()
            .iter()
            .position(|r| r.cle == k)
            .unwrap_or_else(|| panic!("réglage inconnu : {m} pour {g:?}"));
        v[i] = lire(&g.reglages()[i], x).unwrap_or_else(|| panic!("valeur : {m}"))
    }
    v
}
/// Un choix s'écrit par son nom, pour que les voix restent lisibles et durables.
fn lire(r: &Reglage, s: &str) -> Option<f32> {
    r.lire(s)
}

pub static MODELES: LazyLock<Vec<Modele>> = LazyLock::new(|| {
    modeles! {
        0 {
            "geant" "Géant" "giant" Hauteur "h=-7 t=-5.5 e=0.8 a=0.8" "Un corps énorme : tout est plus grave et plus lent"
            "ogre" "Ogre" "ogre" Hauteur "h=-5 t=-4 e=1.2 a=0.8" "Large et bourru"
            "seigneur" "Seigneur" "crown" Hauteur "h=-3 t=-1.8 e=0.7 a=0.7" "Posé, sûr de lui"
            "vieillard" "Vieillard" "beard" Hauteur "h=1.5 t=-0.6 e=1.1 a=0.6" "Une voix d'homme qui a vécu"
            "adulte" "Voix d'homme" "male" Hauteur "h=0 t=-0.4 a=1" "Ramène n'importe quelle voix vers celle d'un homme"
            "dame" "Voix de femme" "female" Hauteur "h=8.5 t=2.6 e=1.15 a=1" "Ramène n'importe quelle voix vers celle d'une femme"
            "enfant" "Enfant" "baby-face" Hauteur "h=13 t=4.6 e=1.3 a=1" "Petite voix claire"
            "gnome" "Gobelin" "goblin-head" Hauteur "h=6 t=4.2 e=1.7 a=0.8" "Petit, nerveux, qui monte dans les aigus"
            "elfe" "Elfe" "elf-ear" Hauteur "h=11 t=5.5 e=1.5 a=0.8" "Minuscule et craintif"
            "lutin" "Lutin" "fairy" Hauteur "h=15 t=7.5 e=1.8 a=0.8" "Tient dans une poche"
            "sorciere" "Sorcière" "witch-face" Hauteur "h=7 t=1.6 e=1.6 a=0.9" "Aigre, qui part dans les hauteurs"
            "spectral" "Voix glacée" "cowled" Hauteur "h=2 t=-1 e=0.45 a=0.6" "Haute et presque sans émotion"
        }
        1 {
            "hauteur" "Hauteur" "sing" Hauteur "" "Change la hauteur et la taille de la voix"
            "grave" "Plus grave" "anvil" Hauteur "h=-4 t=-1.5" "Descend la voix"
            "aigu" "Plus aigu" "feather" Hauteur "h=4 t=1.5" "Monte la voix"
            "expression" "Théâtral" "theater" Hauteur "e=1.7" "Exagère tes intonations"
            "froid" "Sans émotion" "iron-mask" Hauteur "e=0.3" "Écrase tes intonations"
            "tremble" "Tremblement" "vibrating-ball" Tremblement "" "Voix chevrotante"
            "frisson" "Frisson" "psychic-waves" Tremblement "f=0.35 v=9" "Petit tremblement rapide, de peur ou de froid"
            "rauque" "Rauque" "screaming" Rauque "" "Une gorge qui racle"
            "souffle" "Souffle" "wind-slap" Souffle "" "De l'air dans la voix"
            "murmure" "Murmure" "sharp-lips" Souffle "f=1" "Chuchote à ta place"
            "note" "Une seule note" "robot-golem" Note "" "Ne monte et ne descend plus"
            "chant" "Voix chantée" "harp" Chant "" "Accroche ta voix à une gamme"
            "double" "Double" "double-face-mask" Double "" "Une deuxième voix parle avec toi"
            "octave" "Ombre grave" "hooded-figure" Double "f=0.5 h=-12 t=-3 r=12" "Ton double, une octave plus bas"
            "ange" "Ombre aiguë" "angel-outfit" Double "f=0.3 h=12 t=1 r=25" "Ton double, une octave plus haut"
            "foule" "Foule" "three-friends" Foule "" "Plusieurs personnes disent la même chose"
        }
        2 {
            "b-troll" "Troll" "troll" Bete "s=Troll" "De vrais grognements de troll articulent tes mots"
            "b-fauve" "Fauve" "lion" Bete "s=Fauve f=0.7" "Feulements et crocs"
            "b-loup" "Loup" "werewolf" Bete "s=Loup f=0.7" "La bête gronde sous chaque mot"
            "b-dragon" "Dragon" "dragon-head" Bete "s=Dragon f=0.8 h=-3 a=0.55" "Un grondement immense"
            "b-bete" "Bête" "bear-face" Bete "s=Bête" "Grosse bête indéfinissable"
            "b-monstre" "Monstre" "daemon-skull" Bete "s=Monstre f=0.7" "Gueule pleine de dents"
            "b-spectre" "Spectre" "spectre" Bete "s=Spectre f=0.7 a=0.8" "Des plaintes de fantômes disent tes mots"
            "b-insecte" "Insecte" "insect-jaws" Bete "s=Insecte f=0.6 a=0.6" "Cliquetis et mandibules"
            "b-vase" "Vase" "slime" Bete "s=Vase f=0.7 a=0.6" "Ça gargouille"
            "b-gnome" "Petite bête" "monkey" Bete "s=Gnome f=0.5" "Un petit animal bavard"
            "b-souffle" "Souffle froid" "grim-reaper" Bete "s=Souffle f=0.8 a=0.9 v=0.5" "Un souffle dit tes mots"
            "r-souffle" "Respiration" "lungs" Repos "s=Souffle f=0.5" "On t'entend respirer après tes phrases"
            "r-grogne" "Grognements" "ogre" Repos "s=Troll f=0.5" "Grogne quand tu te tais"
            "r-fauve" "Feulements" "bear-head" Repos "s=Fauve f=0.45" "Gronde quand tu te tais"
            "r-plainte" "Plaintes" "haunting" Repos "s=Spectre f=0.4 d=2.4" "Gémit quand tu te tais"
            "r-cliquete" "Cliquetis" "spider-face" Repos "s=Insecte f=0.4 d=0.8" "Cliquette quand tu te tais"
        }
        3 {
            "cinema" "Voix de cinéma" "strong" Compresseur "" "Dense, proche, puissante"
            "sature" "Saturation" "shouting" Saturation "" "Voix qui crache"
            "enfer" "Feu d'enfer" "fire-breath" Saturation "f=0.7 t=3500" "Voix brûlée"
            "metal" "Métal" "metal-bar" Metal "" "Vibration métallique"
            "cristal" "Cristal" "glass-shot" Metal "f=0.35 n=740" "Tinte comme du verre"
            "abime" "Son abîmé" "cracked-mask" Abime "" "Vieille machine cassée"
            "choeur" "Dédoublement" "duality-mask" Choeur "" "Large et flottant"
            "tourbillon" "Tourbillon" "whirlwind" Tourbillon "" "Balayage magique"
            "inverse" "Inverser" "swirl-ring" Inverse "" "Ta voix revient à l'envers, comme un sortilège"
            "battement" "Battement" "pendulum-swing" Battement "" "Le volume palpite"
            "ailes" "Battement d'ailes" "wave-crest" Battement "f=0.7 v=22" "Hache la voix très vite"
            "tuyau" "Tuyau" "lead-pipe" Tuyau "" "Parle dans un tuyau"
            "armure" "Armure" "black-knight-helm" Tuyau "f=0.6 n=260" "Résonne dans le métal"
            "bouteille" "Bouteille" "bubbling-flask" Tuyau "f=0.65 n=520" "Enfermé dans une fiole"
        }
        4 {
            "salle" "Salle" "doorway" Salle "" "Une pièce ordinaire"
            "placard" "Placard" "locked-chest" Salle "f=0.35 t=0.03 c=0.2 d=0" "Tout petit et étouffé"
            "bain" "Salle de bain" "bathtub" Salle "f=0.4 t=0.18 c=0.95 d=2" "Carrelage partout"
            "couloir" "Couloir" "secret-door" Salle "f=0.35 t=0.4 c=0.7 d=8" "Un long couloir de pierre"
            "cachot" "Cachot" "dungeon-gate" Salle "f=0.42 t=0.45 c=0.35 d=10" "Humide et sombre"
            "escalier" "Tour" "evil-tower" Salle "f=0.45 t=0.6 c=0.75 d=18" "Dans l'escalier d'une tour"
            "grande-salle" "Grande salle" "castle" Salle "f=0.38 t=0.72 c=0.5 d=28" "Un banquet sous un haut plafond"
            "grotte" "Grotte" "underground-cave" Salle "f=0.5 t=0.8 c=0.4 d=35" "Au fond d'une caverne"
            "cathedrale" "Cathédrale" "church" Salle "f=0.5 t=0.97 c=0.6 d=45" "Une nef immense"
            "miroitement" "Miroitement" "crystal-ball" Miroitement "" "Ta voix laisse une traînée de lumière"
            "au-dela" "Au-delà" "cloud-ring" Salle "f=0.8 t=1 c=0.3 d=80" "Plus aucun mur"
            "foret" "Forêt" "forest" Echo "f=0.18 d=140 r=0.3" "Les troncs renvoient un peu ta voix"
            "echo" "Écho" "echo-ripples" Echo "" "Se répète"
            "montagne" "Montagne" "mountains" Echo "f=0.45 d=520 r=0.45" "Se répète au loin"
            "ricochet" "Ricochet" "ultrasound" Echo "f=0.45 d=95 r=0.55" "Rebondit très vite"
        }
        5 {
            "f-vent" "Vent" "tornado" Fond "s=Vent" "Le vent souffle derrière toi"
            "f-feu" "Feu" "campfire" Fond "s=Feu f=0.45" "La cheminée craque"
            "f-pluie" "Pluie" "raining" Fond "s=Pluie" "Il pleut"
            "f-riviere" "Rivière" "river" Fond "s=Rivière" "L'eau coule à côté"
            "f-chaudron" "Chaudron" "boiling-bubbles" Fond "s=Chaudron" "Ça bout"
            "f-grotte" "Gouttes" "well" Fond "s=Grotte" "Des gouttes tombent au loin"
            "f-souterrain" "Souterrain" "stairs" Fond "s=Souterrain" "Grondement sous la terre"
            "f-inquiet" "Inquiétant" "eyeball" Fond "s=Inquiétant f=0.25" "Quelque chose approche"
            "f-spectres" "Spectres" "ghost" Fond "s=Spectres f=0.3" "Des présences autour de toi"
            "f-tombe" "Outre-tombe" "death-skull" Fond "s=Outre-tombe f=0.4" "Le vide"
            "f-magie" "Magie" "magic-swirl" Fond "s=Magie f=0.2" "Scintille doucement"
            "f-radio" "Grésillement" "static-waves" Fond "s=Grésillement f=0.35" "Vieux poste"
        }
        6 {
            "volume" "Volume" "speaker" Volume "" "Plus fort ou moins fort"
            "egal" "Égaliseur" "settings-knobs" Egaliseur "" "Cinq réglages de tonalité"
            "profond" "Profond" "weight-scale" Egaliseur "g=6 b=2 m=-2 p=1 a=2" "Du coffre sans perdre les mots"
            "brillant" "Brillant" "sparkles" Egaliseur "g=-3 p=3 a=6" "Clair et tranchant"
            "filtre" "Filtre" "sound-waves" Filtre "" "Coupe les graves et les aigus"
            "radio" "Radio" "radio-tower" Filtre "h=3000 b=420" "Petit haut-parleur"
            "etouffe" "Derrière la porte" "wooden-door" Filtre "h=750 b=20" "De l'autre côté du mur"
            "sous-leau" "Sous l'eau" "drowning" Filtre "h=520 b=20" "La tête dans le lac"
            "nez" "Nasillard" "nose-side" Resonance "f=11 n=1250" "Parle du nez"
            "gorge" "Gorge" "talk" Resonance "f=8 n=420" "Parle du fond de la gorge"
            "dents" "Sifflant" "snake-tongue" Resonance "f=10 n=5200" "Fait siffler les s"
        }
    }
});

pub fn modele(id: &str) -> Option<&'static Modele> {
    MODELES.iter().find(|m| m.id == id)
}

#[derive(Clone, Copy)]
pub struct Noeud {
    pub modele: &'static Modele,
    pub actif: bool,
    pub dosage: f32,
    pub volume: f32,
    pub valeurs: [f32; MAX_REGLAGES],
}
impl PartialEq for Noeud {
    fn eq(&self, o: &Self) -> bool {
        self.modele.id == o.modele.id
            && self.actif == o.actif
            && self.dosage == o.dosage
            && self.volume == o.volume
            && self.valeurs == o.valeurs
    }
}
impl std::fmt::Debug for Noeud {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{:?}", self.modele.id, self.valeurs)
    }
}
impl Noeud {
    pub fn de(m: &'static Modele) -> Self {
        Self {
            modele: m,
            actif: true,
            dosage: m.dosage,
            volume: 0.0,
            valeurs: m.valeurs,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(from = "Brute", into = "Brute")]
pub struct Recette {
    pub noeuds: Vec<Noeud>,
    pub gain: f32,
}

/// Forme écrite : que ce qui change par rapport à la pastille d'origine.
#[derive(Serialize, Deserialize, Default)]
struct Brute {
    #[serde(default)]
    n: Vec<NBrut>,
    #[serde(default, skip_serializing_if = "zero")]
    gain: f32,
}
#[derive(Serialize, Deserialize)]
struct NBrut {
    m: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    off: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mix: Option<f32>,
    #[serde(default, skip_serializing_if = "zero")]
    vol: f32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    v: BTreeMap<String, String>,
}
fn zero(x: &f32) -> bool {
    *x == 0.0
}
fn sur(x: f32, a: f32, b: f32, d: f32) -> f32 {
    if x.is_finite() { x.clamp(a, b) } else { d }
}

impl From<Brute> for Recette {
    /// Tout est ramené dans des bornes sûres : un code reçu peut contenir n'importe quoi.
    fn from(b: Brute) -> Self {
        let n =
            b.n.into_iter()
                .filter_map(|x| {
                    let m = modele(&x.m)?;
                    let mut n = Noeud::de(m);
                    n.actif = !x.off;
                    n.dosage = sur(x.mix.unwrap_or(m.dosage), 0.0, 1.0, 1.0);
                    n.volume = sur(x.vol, -24.0, 24.0, 0.0);
                    for (k, s) in x.v {
                        if let Some(i) = m.genre.reglages().iter().position(|r| r.cle == k)
                            && let Some(y) = lire(&m.genre.reglages()[i], &s)
                        {
                            n.valeurs[i] = y
                        }
                    }
                    Some(n)
                })
                .take(MAX_NOEUDS)
                .collect();
        Recette {
            noeuds: n,
            gain: sur(b.gain, -24.0, 24.0, 0.0),
        }
    }
}
impl From<Recette> for Brute {
    fn from(r: Recette) -> Self {
        Brute {
            gain: r.gain,
            n: r.noeuds
                .into_iter()
                .map(|n| NBrut {
                    m: n.modele.id.into(),
                    off: !n.actif,
                    mix: (n.dosage != n.modele.dosage).then_some(n.dosage),
                    vol: n.volume,
                    v: n.modele
                        .genre
                        .reglages()
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| n.valeurs[*i] != n.modele.valeurs[*i])
                        .map(|(i, g)| {
                            (
                                g.cle.to_string(),
                                match g.unite {
                                    Unite::Choix(l) => {
                                        l[(n.valeurs[i] as usize).min(l.len() - 1)].to_string()
                                    }
                                    _ => n.valeurs[i].to_string(),
                                },
                            )
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// Écriture courte d'une chaîne : `geant h=-6 | b-troll f=0.7 | cachot`. Un choix s'écrit par
/// son nom, avec `_` à la place des espaces.
pub fn ecrite(s: &str) -> Result<Recette, String> {
    let mut l = vec![];
    for x in s.split('|').map(str::trim).filter(|x| !x.is_empty()) {
        let mut mots = x.split_whitespace();
        let id = mots.next().unwrap_or("");
        let m = modele(id).ok_or_else(|| format!("effet inconnu : {id}"))?;
        let mut n = Noeud::de(m);
        let regs = m.genre.reglages();
        for k in mots {
            if k == "coupe" {
                n.actif = false;
                continue;
            }
            let (c, y) = k
                .split_once('=')
                .ok_or_else(|| format!("{id} : « {k} » devrait s'écrire réglage=valeur"))?;
            let nombre = || {
                y.parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| format!("{id} : {k} n'est pas un nombre"))
            };
            match c {
                "mix" => n.dosage = nombre()?.clamp(0.0, 1.0),
                "vol" => n.volume = nombre()?.clamp(-24.0, 24.0),
                _ => {
                    let i = regs
                        .iter()
                        .position(|r| r.cle == c)
                        .ok_or_else(|| format!("{id} n'a pas de réglage « {c} »"))?;
                    n.valeurs[i] = lire(&regs[i], &y.replace('_', " "))
                        .ok_or_else(|| format!("{id} : valeur inconnue dans {k}"))?
                }
            }
        }
        l.push(n)
    }
    Ok(Recette {
        noeuds: l,
        gain: 0.0,
    })
}

impl Recette {
    /// Deux chaînes de même forme se règlent en direct ; sinon on en refait une et on fond les deux.
    pub fn meme_forme(&self, o: &Self) -> bool {
        self.noeuds.len() == o.noeuds.len()
            && self.noeuds.iter().zip(&o.noeuds).all(|(a, b)| {
                a.modele.genre == b.modele.genre
                    && a.actif == b.actif
                    && a.modele.genre.reglages().iter().enumerate().all(|(i, r)| {
                        !matches!(r.unite, Unite::Choix(_))
                            || a.modele.genre == Genre::Chant
                            || a.valeurs[i] == b.valeurs[i]
                    })
            })
    }

    /// Contraire de `ecrite`, une ligne par effet, sans ce qui vaut déjà la valeur de la pastille.
    pub fn lignes(&self) -> Vec<String> {
        let court = |x: f32| ((x * 1000.0).round() / 1000.0).to_string();
        self.noeuds
            .iter()
            .map(|n| {
                let mut s = n.modele.id.to_string();
                for (i, g) in n.modele.genre.reglages().iter().enumerate() {
                    if n.valeurs[i] != n.modele.valeurs[i] {
                        s += &match g.unite {
                            Unite::Choix(l) => format!(
                                " {}={}",
                                g.cle,
                                l[(n.valeurs[i] as usize).min(l.len() - 1)].replace(' ', "_")
                            ),
                            _ => format!(" {}={}", g.cle, court(n.valeurs[i])),
                        }
                    }
                }
                if n.dosage != n.modele.dosage {
                    s += &format!(" mix={}", court(n.dosage))
                }
                if n.volume != 0.0 {
                    s += &format!(" vol={}", court(n.volume))
                }
                if !n.actif {
                    s += " coupe"
                }
                s
            })
            .collect()
    }

    /// Reprend une voix faite avec les versions 0.1 et 0.2, dont l'ordre des effets était fixe.
    pub fn ancienne(p: &Params) -> Self {
        let p = p.clone().assainir();
        let mut n = vec![];
        let mut met = |id: &str, l: &[(&str, f32)]| {
            let m = modele(id).unwrap();
            let mut x = Noeud::de(m);
            for (k, v) in l {
                let i = m.genre.reglages().iter().position(|r| r.cle == *k).unwrap();
                let g = &m.genre.reglages()[i];
                x.valeurs[i] = v.clamp(g.min, g.max)
            }
            n.push(x)
        };
        if p.hauteur != 0.0 || p.timbre != 0.0 {
            met("hauteur", &[("h", p.hauteur), ("t", p.timbre)])
        }
        if p.vibrato > 0.0 {
            met("tremble", &[("f", p.vibrato), ("v", p.vibrato_hz)])
        }
        if p.rauque > 0.0 {
            met("rauque", &[("f", p.rauque)])
        }
        if p.souffle > 0.0 {
            met("souffle", &[("f", p.souffle)])
        }
        if p.monotone > 0.0 {
            met("note", &[("f", p.monotone), ("n", p.note)])
        }
        for c in &p.couches {
            met(
                "double",
                &[
                    ("f", c.volume),
                    ("h", c.hauteur - p.hauteur),
                    ("t", c.timbre - p.timbre),
                    ("r", c.retard_ms),
                ],
            )
        }
        if p.anneau > 0.0 {
            met("metal", &[("f", p.anneau), ("n", p.anneau_hz)])
        }
        if p.saturation > 0.0 {
            met("sature", &[("f", p.saturation), ("t", 9000.0)])
        }
        if p.ecrasement > 0.0 {
            met("abime", &[("f", p.ecrasement)])
        }
        if p.coupe_bas > 21.0 || p.coupe_haut < 19000.0 {
            met("filtre", &[("h", p.coupe_haut), ("b", p.coupe_bas)])
        }
        if p.graves != 0.0 || p.mediums != 0.0 || p.aigus != 0.0 {
            met("egal", &[("g", p.graves), ("m", p.mediums), ("a", p.aigus)])
        }
        if p.choeur > 0.0 {
            met("choeur", &[("f", p.choeur)])
        }
        if p.tremolo > 0.0 {
            met("battement", &[("f", p.tremolo), ("v", p.tremolo_hz)])
        }
        if p.echo > 0.0 {
            met(
                "echo",
                &[("f", p.echo), ("d", p.echo_ms), ("r", p.echo_retour)],
            )
        }
        if p.reverb > 0.0 {
            met("salle", &[("f", p.reverb), ("t", p.reverb_taille)])
        }
        let f = match p.ambiance {
            Ambiance::Aucune => "",
            Ambiance::Vent => "f-vent",
            Ambiance::Feu => "f-feu",
            Ambiance::Pluie => "f-pluie",
            Ambiance::Grotte => "f-grotte",
            Ambiance::Magie => "f-magie",
            Ambiance::Radio => "f-radio",
            Ambiance::Outretombe => "f-tombe",
        };
        if !f.is_empty() {
            met(f, &[("f", p.ambiance_volume)])
        }
        n.truncate(MAX_NOEUDS);
        Recette {
            noeuds: n,
            gain: p.gain,
        }
    }

    /// Une voix tirée au sort, mais qui se tient : un personnage, une matière, un lieu.
    pub fn au_hasard(g: &mut impl FnMut() -> f32) -> Self {
        let tire = |f: usize, ok: &dyn Fn(&Modele) -> bool, g: &mut dyn FnMut() -> f32| {
            let l: Vec<&'static Modele> =
                MODELES.iter().filter(|m| m.famille == f && ok(m)).collect();
            let mut n = Noeud::de(l[(g() * l.len() as f32) as usize % l.len()]);
            for (i, r) in n.modele.genre.reglages().iter().enumerate() {
                if !matches!(r.unite, Unite::Choix(_)) && r.cle != "a" {
                    n.valeurs[i] = (n.valeurs[i] + (g() - 0.5) * 0.12 * (r.max - r.min).min(20.0))
                        .clamp(r.min, r.max)
                }
            }
            n
        };
        let mut n = vec![tire(0, &|_| true, g)];
        if g() < 0.6 {
            n.push(tire(
                1,
                &|m| !matches!(m.genre, Genre::Hauteur | Genre::Note | Genre::Chant) && m.id != "murmure",
                g,
            ))
        }
        if g() < 0.45 {
            n.push(tire(2, &|m| m.genre == Genre::Bete, g))
        }
        if g() < 0.45 {
            n.push(tire(3, &|m| m.id != "abime", g))
        }
        n.push(Noeud::de(modele("cinema").unwrap()));
        if g() < 0.75 {
            n.push(tire(4, &|_| true, g))
        }
        if g() < 0.25 {
            n.push(tire(2, &|m| m.genre == Genre::Repos, g))
        }
        if g() < 0.25 {
            n.push(tire(5, &|_| true, g))
        }
        Recette {
            noeuds: n,
            gain: 0.0,
        }
    }
}
