//! Table de bruitages : sons enregistrés (domaine public), sons calculés par l'appli et
//! fichiers ajoutés par l'utilisateur.
use crate::{effets::Biquad, psola::FE};
use std::{
    collections::HashMap,
    f32::consts::TAU,
    path::Path,
    sync::{Arc, LazyLock, Mutex},
};

pub type Echantillon = Arc<Vec<f32>>;

struct G(u32);
impl G {
    fn r(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    fn b(&mut self) -> f32 {
        self.r() * 2.0 - 1.0
    }
}

pub struct Bruit {
    pub id: &'static str,
    pub nom: &'static str,
    pub icone: &'static str,
    pub cat: &'static str,
}
pub const CATEGORIES: [&str; 6] = [
    "Magie",
    "Créatures",
    "Rires et cris",
    "Château",
    "Tension",
    "Ambiances",
];
macro_rules! bruits { ($($cat:literal { $($id:literal $nom:literal $ic:literal)* })*) => { &[$($(Bruit { id: $id, nom: $nom, icone: $ic, cat: $cat },)*)*] } }
pub const LIVRES: &[Bruit] = bruits! {
    "Magie" { "s-sort" "Sort lancé" "fairy-wand" "s-sort1" "Étincelles" "sparkles" "s-sort2" "Sort bref" "psychic-waves" "s-impact" "Impact de sort" "explosion-rays" "s-carillon" "Carillon magique" "magic-swirl" "s-transplanage" "Transplanage" "whirlwind"
        "s-feu1" "Boule de feu" "fireball" "s-feu2" "Flammes" "fire-ring" "s-feu3" "Jet de feu" "fire-breath" "s-explosion" "Explosion" "explosion-rays" }
    "Créatures" { "s-rugit" "Rugissement énorme" "dragon-head" "s-troll" "Troll en colère" "troll" "s-bete" "Rugissement" "lion" "s-monstre" "Grognement" "daemon-skull" "s-loup" "Loup-garou" "werewolf" "s-hurle" "Hurlement" "direwolf" "s-aboie" "Aboiement" "bear-face" "s-hibou" "Hululement" "owl" "s-lutin" "Lutin" "fairy" "s-rot" "Gros rot" "ogre" "s-ronfle" "Ronflement" "giant" }
    "Rires et cris" { "s-rire1" "Rire dément" "imp-laugh" "s-rire2" "Rire cruel" "devil-mask" "s-rire3" "Rire grave" "cowled" "s-rire4" "Rire de spectre" "ghost" "s-ricane" "Ricanement de sorcière" "witch-face" "s-cri" "Cri strident" "screaming" "s-plainte" "Longue plainte" "haunting" "s-plainte2" "Gémissement" "spectre" "s-fantome" "Fantôme" "ghost" "s-respire" "Essoufflé" "lungs" "s-souffle" "Souffle glacé" "grim-reaper" }
    "Château" { "s-cloche" "Cloche du château" "ringing-bell" "s-clochette" "Clochette" "ringing-bell" "s-gong" "Gong" "gong" "s-horloge" "Horloge" "clockwork" "s-porte" "Porte qui grince" "wooden-door" "s-porte2" "Lourde porte" "dungeon-gate" "s-claque" "Porte qui claque" "wooden-door" "s-serrure" "Serrure" "key" "s-chaines" "Chaînes" "crossed-chains" "s-metal" "Armure qui tombe" "black-knight-helm" "s-lame" "Lame" "sword-spin" "s-livre" "Pages tournées" "spell-book" "s-pieces" "Pièces d'or" "coins" "s-verre" "Verre brisé" "glass-shot" "s-pierres" "Éboulement" "mountains" "s-eau" "Plouf" "water-splash" }
    "Tension" { "s-coeur" "Battement de cœur" "heart-beats" "s-tambour" "Tambours de guerre" "drum" "s-cor" "Cor de chasse" "hunting-horn" "s-orgue" "Orgue sinistre" "pipe-organ" "s-tension" "Montée de tension" "eyeball" "s-tonnerre" "Tonnerre" "lightning-storm" }
    "Ambiances" { "s-vent" "Bourrasque" "wind-slap" "l-pluie" "Pluie" "raining" "l-riviere" "Rivière" "river" "l-chaudron" "Chaudron qui bout" "boiling-bubbles" "l-souterrain" "Souterrain" "underground-cave" "l-inquiet" "Présence inquiétante" "death-skull" "l-spectres" "Nuée de spectres" "ghost" }
};

mod fichiers {
    include!(concat!(env!("OUT_DIR"), "/sons.rs"));
}

/// Son embarqué décodé une seule fois, pour les bêtes et les fonds. Jamais depuis le fil audio.
pub fn matiere(id: &str) -> Echantillon {
    static DEJA: LazyLock<Mutex<HashMap<String, Echantillon>>> = LazyLock::new(Default::default);
    if let Some(s) = DEJA.lock().unwrap_or_else(|e| e.into_inner()).get(id) {
        return s.clone();
    }
    let mut s = fichiers::ogg(id)
        .and_then(|d| decoder(Box::new(std::io::Cursor::new(d)), "ogg").ok())
        .unwrap_or_default();
    let e = (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32)
        .sqrt()
        .max(1e-5);
    for x in &mut s {
        *x *= 0.16 / e
    }
    let s = Arc::new(s);
    DEJA.lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id.into(), s.clone());
    s
}

fn rendu(sec: f32, mut f: impl FnMut(f32, &mut G) -> f32) -> Vec<f32> {
    let mut g = G(0x2545_F491);
    (0..(sec * FE) as usize)
        .map(|i| f(i as f32 / FE, &mut g))
        .collect()
}
fn partiels(t: f32, f0: f32, l: &[(f32, f32, f32)]) -> f32 {
    l.iter()
        .map(|&(r, a, d)| (t * f0 * r * TAU).sin() * a * (-t * d).exp())
        .sum()
}

pub fn fabriquer(id: &str) -> Vec<f32> {
    let mut a = Biquad::default();
    let mut ph = 0.0f32;
    let mut e = 0.0f32;
    let mut s = match id {
        "s-sort" => rendu(1.1, |t, g| {
            let f = 340.0 + 2600.0 * (-t * 5.5).exp();
            ph += f / FE;
            a.passe_bande(f * 1.6, 2.0);
            let n = a.tic(g.b());
            ((ph * TAU).sin() * 0.4 + ((ph * 1.5).fract() * 2.0 - 1.0) * 0.15 + n * 1.4)
                * (t * 60.0).min(1.0)
                * (-t * 4.0).exp()
        }),
        "s-impact" => {
            a.passe_bas(900.0);
            rendu(1.4, |t, g| {
                ph += (45.0 + 130.0 * (-t * 16.0).exp()) / FE;
                (ph * TAU).sin() * (-t * 5.0).exp()
                    + a.tic(g.b()) * 1.3 * (-t * 7.0).exp()
                    + g.b() * 0.5 * (-t * 45.0).exp()
            })
        }
        "s-carillon" => rendu(3.0, |t, _| {
            [1046.5, 1318.5, 1568.0, 1975.5, 2637.0, 3136.0]
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let u = t - i as f32 * 0.09;
                    if u < 0.0 {
                        0.0
                    } else {
                        partiels(
                            u,
                            *f,
                            &[(1.0, 0.25, 2.2), (2.76, 0.08, 4.0), (5.4, 0.04, 7.0)],
                        )
                    }
                })
                .sum()
        }),
        "s-transplanage" => {
            a.passe_bande(700.0, 0.8);
            rendu(0.7, |t, g| {
                let av = if t < 0.22 { (t / 0.22).powi(3) } else { 0.0 };
                let ap = if t >= 0.22 {
                    (-(t - 0.22) * 38.0).exp()
                } else {
                    0.0
                };
                if ap > 0.0 {
                    ph += (60.0 + 240.0 * ap) / FE
                }
                a.tic(g.b()) * av * 1.2 + g.b() * ap * 0.9 + (ph * TAU).sin() * ap
            })
        }
        "s-cloche" => rendu(5.5, |t, g| {
            partiels(
                t,
                196.0,
                &[
                    (0.5, 0.3, 0.5),
                    (1.0, 0.35, 0.8),
                    (1.19, 0.25, 1.0),
                    (1.5, 0.15, 1.3),
                    (2.0, 0.3, 1.5),
                    (2.74, 0.12, 2.4),
                    (4.1, 0.1, 4.0),
                ],
            ) + g.b() * 0.15 * (-t * 90.0).exp()
        }),
        "s-gong" => rendu(6.0, |t, g| {
            let m = (t * 3.0).min(1.0);
            partiels(
                t,
                82.0,
                &[
                    (1.0, 0.4, 0.6),
                    (1.48, 0.3, 0.7),
                    (2.13, 0.25, 0.9),
                    (2.91, 0.2, 1.1),
                ],
            ) + m * partiels(
                t,
                82.0,
                &[(4.37, 0.16, 1.2), (6.21, 0.12, 1.5), (8.73, 0.08, 1.9)],
            ) + g.b() * 0.04 * m * (-t * 1.6).exp()
        }),
        "s-coeur" => rendu(4.0, |t, _| {
            let u = t % 1.0;
            let c = |v: f32| {
                if v < 0.0 {
                    0.0
                } else {
                    ((v * 52.0 + 0.5 * (1.0 - (-v * 30.0).exp())) * TAU).sin() * (-v * 17.0).exp()
                }
            };
            c(u) + 0.7 * c(u - 0.27)
        }),
        "s-vent" => rendu(4.5, |t, g| {
            let l = (t / 4.5 * std::f32::consts::PI).sin().max(0.0).powi(2);
            a.passe_bande(300.0 + 700.0 * l, 1.4);
            a.tic(g.b()) * l * 1.6
        }),
        "s-horloge" => {
            a.passe_bande(2300.0, 5.0);
            rendu(4.0, |t, g| {
                let k = (t * 2.0) as i32;
                let u = t % 0.5;
                let f = if k % 2 == 0 { 1.0 } else { 0.72 };
                a.tic(g.b() * (-u * 210.0).exp()) * 5.0
                    + partiels(u, 900.0 * f, &[(1.0, 0.3, 55.0), (2.3, 0.15, 80.0)])
            })
        }
        "s-cor" => {
            a.passe_bas(1500.0);
            rendu(3.2, |t, _| {
                let f = if t < 0.55 { 220.0 } else { 329.63 };
                e += 0.0009 * (f - e);
                if t < 0.001 {
                    e = 215.0
                }
                ph = (ph + e * (1.0 + 0.004 * (t * 5.2 * TAU).sin()) / FE).fract();
                a.tic((ph * 2.0 - 1.0) * 0.7 + (ph * TAU).sin() * 0.4)
                    * (t * 14.0).min(1.0)
                    * ((3.2 - t) * 2.2).min(1.0)
            })
        }
        "s-tambour" => {
            a.passe_bas(700.0);
            rendu(4.0, |t, g| {
                let n = a.tic(g.b());
                [0.0, 0.5, 0.75, 1.0, 2.0, 2.5, 2.75, 3.0, 3.25]
                    .iter()
                    .filter(|&&d| t >= d)
                    .map(|d| {
                        let v = t - d;
                        ((v * 62.0 + 1.1 * (1.0 - (-v * 22.0).exp())) * TAU).sin()
                            * (-v * 6.5).exp()
                            + n * (-v * 28.0).exp()
                    })
                    .sum::<f32>()
            })
        }
        "s-orgue" => rendu(5.0, |t, _| {
            [73.42, 146.83, 174.61, 220.0, 311.13]
                .iter()
                .map(|f| {
                    [1.0, 2.0, 3.0, 4.0, 6.0, 8.0]
                        .iter()
                        .enumerate()
                        .map(|(i, h)| (t * f * h * TAU).sin() / (i as f32 + 1.4))
                        .sum::<f32>()
                })
                .sum::<f32>()
                * 0.12
                * (t * 9.0).min(1.0)
                * ((5.0 - t) * 1.6).min(1.0)
        }),
        "s-hibou" => {
            a.passe_bande(420.0, 1.5);
            rendu(2.4, |t, g| {
                let mut s = 0.0;
                for (d, l) in [(0.0, 0.32), (0.55, 0.16), (0.8, 0.16), (1.1, 0.75)] {
                    let u = (t - d) / l;
                    if (0.0..1.0).contains(&u) {
                        let en = (u * std::f32::consts::PI).sin().powf(0.7);
                        ph += (372.0 + 26.0 * (u * std::f32::consts::PI).sin()) / FE;
                        s = (ph * TAU).sin() * en
                            + 0.18 * (ph * 2.0 * TAU).sin() * en
                            + a.tic(g.b()) * 0.25 * en
                    }
                }
                s
            })
        }
        "s-tension" => rendu(5.0, |t, g| {
            let u = t / 5.0;
            a.passe_bas(200.0 + 5000.0 * u * u);
            let mut s = 0.0;
            for k in 0..5 {
                s += ((t * (55.0 * (1.0 + 0.008 * k as f32)) + 27.5 * u * t).fract() * 2.0 - 1.0)
                    * 0.2
            }
            a.tic(s + g.b() * 0.35 * u) * (0.1 + u * u) * ((5.0 - t) * 25.0).min(1.0)
        }),
        _ => fichiers::ogg(id)
            .and_then(|d| decoder(Box::new(std::io::Cursor::new(d)), "ogg").ok())
            .unwrap_or_default(),
    };
    // Les sons secs reçoivent un peu de salle : ils sonnent enfin dans un château.
    let lieu = match id {
        "s-carillon" | "s-cor" | "s-tambour" | "s-orgue" | "s-hibou" | "s-impact" | "s-sort" => {
            "salle f=0.4 t=0.8"
        }
        "s-cloche" | "s-gong" | "s-vent" | "s-coeur" | "s-tension" | "s-transplanage"
        | "s-tonnerre" => "",
        i if i.starts_with("l-") => "",
        _ => "salle f=0.28 t=0.6 c=0.5 d=15",
    };
    if !lieu.is_empty() {
        s.extend(std::iter::repeat_n(0.0, (1.6 * FE) as usize));
        crate::effets::Chaine::new(&crate::noeuds::ecrite(lieu).unwrap_or_default()).traiter(&mut s)
    }
    normaliser(&mut s);
    s
}

/// Même volume ressenti pour tous les sons, sans jamais dépasser.
fn normaliser(s: &mut [f32]) {
    let pic = s.iter().fold(0f32, |m, x| m.max(x.abs()));
    if pic < 1e-5 {
        return;
    }
    let mut mieux = 0f32;
    for c in s.chunks(4800) {
        mieux = mieux.max((c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt())
    }
    let g = (0.22 / mieux.max(1e-5)).min(0.85 / pic);
    let n = s.len();
    for (i, x) in s.iter_mut().enumerate() {
        *x *= g * ((n - i) as f32 / 480.0).min(1.0)
    }
}

/// Lit un fichier son (mp3, wav, ogg, flac, m4a), en mono à 48 kHz, 3 minutes au plus.
pub fn charger(chemin: &Path) -> Result<Vec<f32>, String> {
    let f = std::fs::File::open(chemin).map_err(|_| "fichier introuvable".to_string())?;
    let mut s = decoder(
        Box::new(f),
        chemin.extension().and_then(|e| e.to_str()).unwrap_or(""),
    )?;
    normaliser(&mut s);
    Ok(s)
}
fn decoder(f: Box<dyn symphonia::core::io::MediaSource>, ext: &str) -> Result<Vec<f32>, String> {
    use symphonia::core::{
        codecs::audio::AudioDecoderOptions,
        errors::Error,
        formats::{TrackType, probe::Hint},
        io::MediaSourceStream,
    };
    let mut h = Hint::new();
    h.with_extension(ext);
    let mut fmt = symphonia::default::get_probe()
        .probe(
            &h,
            MediaSourceStream::new(f, Default::default()),
            Default::default(),
            Default::default(),
        )
        .map_err(|_| "format non reconnu".to_string())?;
    let piste = fmt
        .default_track(TrackType::Audio)
        .ok_or("aucun son dans ce fichier")?;
    let id = piste.id;
    let cp = piste
        .codec_params
        .as_ref()
        .and_then(|c| c.audio())
        .ok_or("aucun son dans ce fichier")?;
    let mut dec = symphonia::default::get_codecs()
        .make_audio_decoder(cp, &AudioDecoderOptions::default())
        .map_err(|_| "format non pris en charge".to_string())?;
    let (mut mono, mut tmp, mut fe) = (Vec::new(), Vec::<f32>::new(), 48000u32);
    while let Ok(Some(pq)) = fmt.next_packet() {
        if pq.track_id != id {
            continue;
        }
        match dec.decode(&pq) {
            Ok(b) => {
                fe = b.spec().rate();
                let c = b.spec().channels().count().max(1);
                tmp.resize(b.samples_interleaved(), 0.0);
                b.copy_to_slice_interleaved(&mut tmp);
                mono.extend(tmp.chunks(c).map(|x| x.iter().sum::<f32>() / c as f32));
                if mono.len() > fe as usize * 180 {
                    break;
                }
            }
            Err(Error::DecodeError(_)) => {}
            Err(_) => break,
        }
    }
    if mono.is_empty() {
        return Err("fichier vide ou abîmé".into());
    }
    Ok(if fe == 48000 {
        mono
    } else {
        let pas = fe as f64 / 48000.0;
        let n = (mono.len() as f64 / pas) as usize;
        (0..n)
            .map(|i| {
                let p = i as f64 * pas;
                let k = p as usize;
                let t = (p - k as f64) as f32;
                let a = mono[k.min(mono.len() - 1)];
                let b = mono[(k + 1).min(mono.len() - 1)];
                a + t * (b - a)
            })
            .collect()
    })
}
