//! Les vraies cartes son, par WASAPI.
use super::{Appareil, Choix, Entree, Frequences, Liste, Montage, Sortie, monter};
use crate::{
    coeur::{Partage, Reception},
    noeuds::Recette,
};
use cpal::{
    Device, ErrorKind, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig,
    SupportedStreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use runavox_moteur::unites::Hertz;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering::Relaxed},
};

pub struct Flux {
    /// Fermer un flux, c'est le lâcher.
    _flux: Vec<Stream>,
    /// Une carte a été débranchée : il faut tout rouvrir.
    pub panne: Arc<AtomicBool>,
    /// Ce qu'on y joue arrive bien au micro virtuel.
    pub jeu_ouvert: bool,
    /// Une sortie n'a pas voulu s'ouvrir, mais le reste marche.
    pub avis: Option<String>,
}

pub fn lister() -> Liste {
    let hote = cpal::default_host();
    let id = |appareil: Option<Device>| {
        appareil
            .and_then(|appareil| appareil.id().ok())
            .map(|id| id.to_string())
            .unwrap_or_default()
    };
    Liste {
        micros: hote.input_devices().map(decrire).unwrap_or_default(),
        sorties: hote.output_devices().map(decrire).unwrap_or_default(),
        micro_defaut: id(hote.default_input_device()),
        sortie_defaut: id(hote.default_output_device()),
    }
}

fn decrire(appareils: impl Iterator<Item = Device>) -> Vec<Appareil> {
    appareils
        .filter_map(|appareil| {
            Some(Appareil {
                id: appareil.id().ok()?.to_string(),
                nom: nommer(&appareil),
            })
        })
        .collect()
}

fn nommer(appareil: &Device) -> String {
    let Ok(description) = appareil.description() else {
        return "Appareil inconnu".into();
    };
    let nom = description.name();
    match description.driver() {
        Some(pilote) if !nom.contains(pilote) && !nom.contains('(') => format!("{nom} ({pilote})"),
        _ => nom.to_string(),
    }
}

fn trouver(id: &str) -> Option<Device> {
    if id.is_empty() {
        return None;
    }
    cpal::default_host().device_by_id(&id.parse().ok()?)
}

/// Une sortie et son format, si elle est là et utilisable.
fn trouver_sortie(id: &str) -> Option<(Device, SupportedStreamConfig)> {
    let appareil = trouver(id)?;
    let format = appareil.default_output_config().ok()?;
    Some((appareil, format))
}

/// Appelle une fonction générique avec le type d'échantillon de la carte.
macro_rules! selon_format {
    ($format:expr, $ouvrir:ident($($argument:expr),*)) => {
        match $format {
            SampleFormat::I8 => $ouvrir::<i8>($($argument),*),
            SampleFormat::I16 => $ouvrir::<i16>($($argument),*),
            SampleFormat::I32 => $ouvrir::<i32>($($argument),*),
            SampleFormat::U8 => $ouvrir::<u8>($($argument),*),
            SampleFormat::F64 => $ouvrir::<f64>($($argument),*),
            _ => $ouvrir::<f32>($($argument),*),
        }
    };
}

fn ouvrir_micro<T: SizedSample + Send + 'static>(
    appareil: &Device,
    format: StreamConfig,
    mut entree: Entree,
    panne: Arc<AtomicBool>,
) -> Result<Stream, cpal::Error>
where
    f32: FromSample<T>,
{
    let canaux = usize::from(format.channels);
    // Au-delà de la stéréo (table de mixage), un seul canal est branché : on ne divise pas.
    let diviseur = if canaux > 2 { 1.0 } else { canaux as f32 };
    let flux =
        appareil.build_input_stream(
            format,
            move |son: &[T], _: &_| {
                entree.recevoir(son.chunks(canaux).map(|trame| {
                    trame.iter().map(|x| f32::from_sample(*x)).sum::<f32>() / diviseur
                }));
            },
            move |erreur| noter(&erreur, &panne),
            None,
        )?;
    flux.play()?;
    Ok(flux)
}

fn ouvrir_sortie<T: SizedSample + FromSample<f32> + Send + 'static>(
    appareil: &Device,
    format: StreamConfig,
    mut sortie: Sortie,
    panne: Arc<AtomicBool>,
) -> Result<Stream, cpal::Error> {
    let canaux = usize::from(format.channels);
    let flux = appareil.build_output_stream(
        format,
        move |son: &mut [T], _: &_| {
            sortie.remplir(son.len() / canaux, |rang, x| {
                // À gauche et à droite seulement ; les autres enceintes se taisent.
                for (canal, place) in son[rang * canaux..][..canaux].iter_mut().enumerate() {
                    *place = T::from_sample(if canal < 2 { x } else { 0.0 });
                }
            });
        },
        move |erreur| noter(&erreur, &panne),
        None,
    )?;
    flux.play()?;
    Ok(flux)
}

/// Certaines erreurs sont passagères : seules les autres demandent de rouvrir les cartes.
fn noter(erreur: &cpal::Error, panne: &AtomicBool) {
    if !matches!(
        erreur.kind(),
        ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied
    ) {
        panne.store(true, Relaxed);
    }
}

fn expliquer(quoi: &str, erreur: &cpal::Error) -> String {
    match erreur.kind() {
        ErrorKind::DeviceBusy => format!("{quoi} est déjà pris par une autre application."),
        ErrorKind::PermissionDenied => {
            format!("{quoi} : accès refusé par Windows (Paramètres, Confidentialité, Microphone).")
        }
        _ => format!("{quoi} ne s'ouvre pas : {erreur}"),
    }
}

pub fn ouvrir(
    choix: &Choix,
    reception: Reception,
    partage: Arc<Partage>,
    recette: &Recette,
) -> Result<Flux, String> {
    let micro = trouver(&choix.micro)
        .ok_or("Aucun micro trouvé. Branche-en un, puis clique sur Actualiser.")?;
    let format_micro = micro.default_input_config().map_err(|_| {
        "Ce micro refuse de s'ouvrir. Vérifie que Windows autorise le micro (Paramètres, \
         Confidentialité, Microphone)."
    })?;
    let sortie_jeu = trouver_sortie(&choix.jeu);
    let sortie_casque = trouver_sortie(&choix.casque);

    let ordinaire = Frequences::default();
    let frequence = |sortie: &Option<(Device, SupportedStreamConfig)>, defaut: Hertz| {
        sortie
            .as_ref()
            .map_or(defaut, |(_, format)| Hertz(format.sample_rate() as f32))
    };
    let Montage {
        entree,
        jeu,
        casque,
    } = monter(
        reception,
        partage,
        recette,
        Frequences {
            micro: Hertz(format_micro.sample_rate() as f32),
            jeu: frequence(&sortie_jeu, ordinaire.jeu),
            casque: frequence(&sortie_casque, ordinaire.casque),
        },
    );

    let panne = Arc::new(AtomicBool::new(false));
    let mut flux = vec![];
    let mut avis = None;
    let mut jeu_ouvert = false;
    // Le micro virtuel en dernier : s'ils manquent tous les deux, c'est de lui qu'il faut parler.
    for (nom, trouvee, sortie, est_le_jeu) in [
        ("Le casque", sortie_casque, casque, false),
        ("Le micro virtuel", sortie_jeu, jeu, true),
    ] {
        let Some((appareil, format)) = trouvee else {
            continue;
        };
        match selon_format!(
            format.sample_format(),
            ouvrir_sortie(&appareil, format.into(), sortie, panne.clone())
        ) {
            Ok(ouverte) => {
                flux.push(ouverte);
                jeu_ouvert |= est_le_jeu;
            }
            Err(erreur) => avis = Some(expliquer(nom, &erreur)),
        }
    }
    let ouvert = selon_format!(
        format_micro.sample_format(),
        ouvrir_micro(&micro, format_micro.into(), entree, panne.clone())
    )
    .map_err(|erreur| expliquer("Le micro", &erreur))?;
    flux.push(ouvert);
    Ok(Flux {
        _flux: flux,
        panne,
        jeu_ouvert,
        avis,
    })
}
