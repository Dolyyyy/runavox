//! Lecture des fichiers son (mp3, wav, ogg, flac, m4a) : en sortie, du mono à 48 kHz.
use crate::unites::FREQUENCE;
use std::{fmt, fs::File, io::Cursor, path::Path};
use symphonia::core::{
    codecs::audio::AudioDecoderOptions,
    errors::Error,
    formats::{TrackType, probe::Hint},
    io::{MediaSource, MediaSourceStream},
};

/// Un fichier plus long est coupé : tout reste en mémoire.
const DUREE_MAX: usize = 3 * 60;

/// Pourquoi un fichier son ne se lit pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurSon {
    Introuvable,
    FormatInconnu,
    AucunSon,
    Abime,
}

impl fmt::Display for ErreurSon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Introuvable => "fichier introuvable",
            Self::FormatInconnu => "format non pris en charge",
            Self::AucunSon => "aucun son dans ce fichier",
            Self::Abime => "fichier vide ou abîmé",
        })
    }
}

impl std::error::Error for ErreurSon {}

/// Lit un fichier son sans toucher à son volume, trois minutes au plus.
///
/// # Errors
/// Quand le fichier n'existe pas ou ne contient pas de son lisible.
pub fn lire(chemin: &Path) -> Result<Vec<f32>, ErreurSon> {
    let fichier = File::open(chemin).map_err(|_| ErreurSon::Introuvable)?;
    let extension = chemin.extension().and_then(|e| e.to_str());
    decoder(Box::new(fichier), extension.unwrap_or_default())
}

/// Lit un son rangé dans le programme.
pub(super) fn lire_ogg(octets: &'static [u8]) -> Result<Vec<f32>, ErreurSon> {
    decoder(Box::new(Cursor::new(octets)), "ogg")
}

fn decoder(source: Box<dyn MediaSource>, extension: &str) -> Result<Vec<f32>, ErreurSon> {
    let mut indice = Hint::new();
    indice.with_extension(extension);
    let mut fichier = symphonia::default::get_probe()
        .probe(
            &indice,
            MediaSourceStream::new(source, Default::default()),
            Default::default(),
            Default::default(),
        )
        .map_err(|_| ErreurSon::FormatInconnu)?;
    let piste = fichier
        .default_track(TrackType::Audio)
        .ok_or(ErreurSon::AucunSon)?;
    let numero = piste.id;
    let codec = piste
        .codec_params
        .as_ref()
        .and_then(|codec| codec.audio())
        .ok_or(ErreurSon::AucunSon)?;
    let mut decodeur = symphonia::default::get_codecs()
        .make_audio_decoder(codec, &AudioDecoderOptions::default())
        .map_err(|_| ErreurSon::FormatInconnu)?;

    let mut mono = Vec::new();
    let mut entrelace = Vec::<f32>::new();
    let mut frequence = 0;
    while let Ok(Some(paquet)) = fichier.next_packet() {
        if paquet.track_id != numero {
            continue;
        }
        let bloc = match decodeur.decode(&paquet) {
            Ok(bloc) => bloc,
            // Un paquet abîmé fait un petit trou ; la suite est souvent bonne.
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        };
        frequence = bloc.spec().rate();
        let voies = bloc.spec().channels().count().max(1);
        entrelace.resize(bloc.samples_interleaved(), 0.0);
        bloc.copy_to_slice_interleaved(&mut entrelace);
        mono.extend(entrelace.chunks(voies).map(moyenne));
        let limite = frequence as usize * DUREE_MAX;
        if mono.len() >= limite {
            mono.truncate(limite);
            break;
        }
    }
    if mono.is_empty() {
        return Err(ErreurSon::Abime);
    }
    Ok(vers_48_khz(mono, frequence))
}

/// Toutes les voies en une. Un `NaN` ici rendrait muet tout ce qui suit.
fn moyenne(voies: &[f32]) -> f32 {
    let moyenne = voies.iter().sum::<f32>() / voies.len() as f32;
    if moyenne.is_finite() { moyenne } else { 0.0 }
}

/// Change la fréquence en tirant un trait droit entre deux échantillons voisins.
fn vers_48_khz(son: Vec<f32>, frequence: u32) -> Vec<f32> {
    if frequence == FREQUENCE as u32 {
        return son;
    }
    let pas = f64::from(frequence) / f64::from(FREQUENCE);
    let longueur = (son.len() as f64 / pas) as usize;
    let lire = |place: usize| son[place.min(son.len() - 1)];
    (0..longueur)
        .map(|i| {
            let position = i as f64 * pas;
            let place = position as usize;
            let reste = (position - place as f64) as f32;
            let (avant, apres) = (lire(place), lire(place + 1));
            avant + reste * (apres - avant)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const EXTRAIT: &[u8] = include_bytes!("../../essais/homme.ogg");

    fn lire_octets(octets: Vec<u8>, extension: &str) -> Result<Vec<f32>, ErreurSon> {
        decoder(Box::new(Cursor::new(octets)), extension)
    }

    /// Un fichier wav en flottants, écrit à la main pour pouvoir y mettre n'importe quoi.
    fn wav(frequence: u32, voies: u16, valeurs: &[f32]) -> Vec<u8> {
        let taille = valeurs.len() as u32 * 4;
        let mut octets = b"RIFF".to_vec();
        octets.extend((36 + taille).to_le_bytes());
        octets.extend(b"WAVEfmt \x10\0\0\0\x03\0");
        octets.extend(voies.to_le_bytes());
        octets.extend(frequence.to_le_bytes());
        octets.extend((frequence * u32::from(voies) * 4).to_le_bytes());
        octets.extend((voies * 4).to_le_bytes());
        octets.extend(b"\x20\0data");
        octets.extend(taille.to_le_bytes());
        octets.extend(valeurs.iter().flat_map(|valeur| valeur.to_le_bytes()));
        octets
    }

    #[test]
    fn un_wav_stereo_a_44_khz_garde_sa_note_et_sa_duree() {
        let note: Vec<f32> = (0..44_100)
            .map(|i| (i as f32 * 441.0 / 44_100.0 * TAU).sin() * 0.5)
            .flat_map(|x| [x, x])
            .collect();
        let son = lire_octets(wav(44_100, 2, &note), "wav").unwrap();
        assert!(son.len().abs_diff(48_000) < 10, "{}", son.len());
        let montees = son.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!((440..=442).contains(&montees), "{montees} Hz");
    }

    #[test]
    fn un_son_fou_reste_fini() {
        let valeurs = [f32::NAN, f32::INFINITY, f32::MAX, f32::MAX, 0.5, 0.5].repeat(500);
        let son = lire_octets(wav(48_000, 2, &valeurs), "wav").unwrap();
        assert!(son.iter().all(|x| x.is_finite()));
        assert!(son.contains(&0.5));
    }

    #[test]
    fn un_fichier_sans_son_est_refuse() {
        for (octets, extension) in [
            (vec![], "ogg"),
            (b"ceci n'est pas un son".to_vec(), "mp3"),
            (vec![0; 100_000], "wav"),
            (EXTRAIT[..200].to_vec(), "ogg"),
            (wav(48_000, 1, &[]), "wav"),
        ] {
            let taille = octets.len();
            assert!(
                lire_octets(octets, extension).is_err(),
                "{taille} octets en {extension}"
            );
        }
        assert_eq!(
            lire(Path::new("n-existe-pas.ogg")),
            Err(ErreurSon::Introuvable)
        );
    }

    /// En version publiée, une panique ferme l'appli. Un fichier abîmé ne doit jamais en causer.
    #[test]
    fn un_fichier_abime_ne_fait_jamais_planter() {
        let mut graine = 7u32;
        let mut hasard = |max: usize| {
            graine = graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (graine >> 8) as usize % max
        };
        let sain_wav = wav(44_100, 2, &[0.25; 4000]);
        for essai in 0..60 {
            let (mut octets, extension) = if essai % 2 == 0 {
                (EXTRAIT.to_vec(), "ogg")
            } else {
                (sain_wav.clone(), "wav")
            };
            // Un essai sur deux vise l'en-tête, là où sont les tailles et les fréquences.
            let zone = if essai % 4 < 2 { 64 } else { octets.len() };
            for _ in 0..8 {
                let place = hasard(zone);
                octets[place] = hasard(256) as u8;
            }
            octets.truncate(octets.len() - hasard(octets.len() / 2));
            if let Ok(son) = lire_octets(octets, extension) {
                assert!(son.iter().all(|x| x.is_finite()));
                assert!(son.len() <= DUREE_MAX * FREQUENCE as usize);
            }
        }
    }
}
