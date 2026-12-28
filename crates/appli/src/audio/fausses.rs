//! Hors Windows : fausses cartes son, alimentées par un fichier (`MICRO=voix.wav`) ou du
//! silence. Servent à l'interface et aux essais. `SANS_CABLE=1` cache le micro virtuel.
use super::{Appareil, Choix, Frequences, Liste, Montage, monter};
use crate::{
    coeur::{Partage, Reception},
    noeuds::Recette,
};
use runavox_moteur::unites::FREQUENCE;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};

const CADENCE: Duration = Duration::from_millis(10);
const TRAME: usize = FREQUENCE as usize / 100;
const CABLE_MICRO: &str = "CABLE Output (VB-Audio Virtual Cable)";
const CABLE_SORTIE: &str = "CABLE Input (VB-Audio Virtual Cable)";
const CABLE_SEIZE: &str = "CABLE In 16ch (VB-Audio Virtual Cable)";

#[cfg(test)]
thread_local! {
    /// Sorties déjà prises par un autre programme.
    pub static PRISES: std::cell::Cell<&'static [&'static str]> = const { std::cell::Cell::new(&[]) };
}

fn prise(_id: &str) -> bool {
    #[cfg(test)]
    return PRISES.get().iter().any(|prise| _id.contains(prise));
    #[cfg(not(test))]
    false
}

pub struct Flux {
    fin: Arc<AtomicBool>,
    pub panne: Arc<AtomicBool>,
    pub jeu_ouvert: bool,
    pub avis: Option<String>,
}

impl Drop for Flux {
    fn drop(&mut self) {
        self.fin.store(true, Relaxed);
    }
}

pub fn lister() -> Liste {
    let appareils = |noms: &[&str]| {
        noms.iter()
            .map(|nom| Appareil {
                id: (*nom).into(),
                nom: (*nom).into(),
            })
            .collect::<Vec<_>>()
    };
    let mut sorties = appareils(&["Casque (essai)", "Haut-parleurs (essai)"]);
    if std::env::var_os("SANS_CABLE").is_none() {
        sorties.extend(appareils(&[CABLE_SEIZE, CABLE_SORTIE]));
    }
    Liste {
        micros: appareils(&[CABLE_MICRO, "Microphone (essai)"]),
        sorties,
        micro_defaut: CABLE_MICRO.into(),
        sortie_defaut: "Casque (essai)".into(),
    }
}

pub fn ouvrir(
    choix: &Choix,
    reception: Reception,
    partage: Arc<Partage>,
    recette: &Recette,
) -> Result<Flux, String> {
    if choix.micro.is_empty() {
        return Err("Aucun micro trouvé.".into());
    }
    let Montage {
        mut entree,
        mut jeu,
        mut casque,
    } = monter(reception, partage, recette, Frequences::default());
    let fin = Arc::new(AtomicBool::new(false));
    let arret = fin.clone();
    let voix = lire_micro();
    std::thread::spawn(move || {
        let mut micro = voix.iter().copied().cycle();
        while !arret.load(Relaxed) {
            entree.recevoir(micro.by_ref().take(TRAME));
            jeu.remplir(TRAME, |_, _| {});
            casque.remplir(TRAME, |_, _| {});
            std::thread::sleep(CADENCE);
        }
    });
    Ok(Flux {
        fin,
        panne: Arc::default(),
        jeu_ouvert: !choix.jeu.is_empty() && !prise(&choix.jeu),
        avis: prise(&choix.jeu).then(|| "Le micro virtuel est déjà pris.".into()),
    })
}

fn lire_micro() -> Vec<f32> {
    std::env::var_os("MICRO")
        .and_then(|fichier| hound::WavReader::open(fichier).ok())
        .map(|mut lecteur| {
            lecteur
                .samples::<i16>()
                .map(|x| f32::from(x.unwrap_or(0)) / 32768.0)
                .collect()
        })
        .filter(|voix: &Vec<f32>| !voix.is_empty())
        .unwrap_or_else(|| vec![0.0; FREQUENCE as usize])
}
