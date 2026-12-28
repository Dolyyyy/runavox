//! Table de bruitages : sons enregistrés (domaine public), sons calculés par l'appli et
//! fichiers ajoutés par l'utilisateur.
use crate::{
    effets::Chaine,
    noeuds::ecrite,
    unites::{Millisecondes, Secondes},
};
use std::{
    collections::HashMap,
    iter,
    path::Path,
    sync::{Arc, LazyLock, Mutex, PoisonError},
};

mod decodage;
mod liste;
mod synthese;

pub use decodage::{ErreurSon, lire};
pub use liste::{Bruit, CATEGORIES, LIVRES};

/// Un son prêt à jouer, en mono à 48 kHz, partagé sans copie avec le fil audio.
pub type Echantillon = Arc<Vec<f32>>;

/// Volume moyen des cris et des ambiances que les effets mélangent à la voix.
const VOLUME_MATIERE: f32 = 0.16;
/// Volume moyen du passage le plus fort d'un bruitage.
const VOLUME_BRUITAGE: f32 = 0.22;
/// Plus haute crête d'un bruitage.
const CRETE_MAX: f32 = 0.85;
/// En dessous, c'est du silence : l'amplifier ne donnerait que du souffle.
const SILENCE: f32 = 1e-5;

include!(concat!(env!("OUT_DIR"), "/sons.rs"));

/// Son embarqué, tel qu'il est enregistré. Un test vérifie que chacun se lit.
fn embarque(id: &str) -> Option<Vec<f32>> {
    let (_, octets) = SONS.iter().find(|(nom, _)| *nom == id)?;
    decodage::lire_ogg(octets).ok()
}

/// Son embarqué décodé une seule fois, pour les bêtes et les fonds. Jamais depuis le fil audio.
#[must_use]
pub fn matiere(id: &str) -> Echantillon {
    static DECODES: LazyLock<Mutex<HashMap<String, Echantillon>>> = LazyLock::new(Mutex::default);
    let decodes = || DECODES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(son) = decodes().get(id) {
        return son.clone();
    }
    // Le verrou est relâché pendant le décodage, qui dure : au pire, deux fils font le même.
    let mut son = embarque(id).unwrap_or_default();
    let gain = VOLUME_MATIERE / volume_moyen(&son).max(SILENCE);
    for echantillon in &mut son {
        *echantillon *= gain;
    }
    let son = Arc::new(son);
    decodes().insert(id.into(), son.clone());
    son
}

/// Prépare un bruitage livré : le calcule ou le décode, le place dans une salle et règle son
/// volume. Vide si l'identifiant est inconnu.
#[must_use]
pub fn fabriquer(id: &str) -> Vec<f32> {
    let Some(mut son) = synthese::calculer(id).or_else(|| embarque(id)) else {
        return Vec::new();
    };
    if let Some(salle) = salle(id) {
        let queue = Secondes(1.6).echantillons() as usize;
        son.extend(iter::repeat_n(0.0, queue));
        Chaine::new(&ecrite(salle).unwrap_or_default()).traiter(&mut son);
    }
    normaliser(&mut son);
    son
}

/// Les sons secs reçoivent un peu de salle : ils sonnent enfin dans un château.
fn salle(id: &str) -> Option<&'static str> {
    match id {
        "s-carillon" | "s-cor" | "s-tambour" | "s-orgue" | "s-hibou" | "s-impact" | "s-sort" => {
            Some("salle f=0.4 t=0.8")
        }
        // Ceux-là résonnent déjà, ou se passent dehors.
        "s-cloche" | "s-gong" | "s-vent" | "s-coeur" | "s-tension" | "s-transplanage"
        | "s-tonnerre" => None,
        ambiance if ambiance.starts_with("l-") => None,
        _ => Some("salle f=0.28 t=0.6 c=0.5 d=15"),
    }
}

/// Lit un fichier son (mp3, wav, ogg, flac, m4a), en mono à 48 kHz, 3 minutes au plus, au même
/// volume que les bruitages livrés.
///
/// # Errors
/// Quand le fichier n'existe pas ou ne contient pas de son lisible.
pub fn charger(chemin: &Path) -> Result<Vec<f32>, ErreurSon> {
    let mut son = lire(chemin)?;
    normaliser(&mut son);
    Ok(son)
}

/// Même volume ressenti pour tous les sons, sans jamais dépasser.
fn normaliser(son: &mut [f32]) {
    let crete = son.iter().fold(0f32, |max, x| max.max(x.abs()));
    if crete < SILENCE {
        return;
    }
    let passage = Millisecondes(100.0).echantillons() as usize;
    let plus_fort = son
        .chunks(passage)
        .map(volume_moyen)
        .fold(SILENCE, f32::max);
    let gain = (VOLUME_BRUITAGE / plus_fort).min(CRETE_MAX / crete);
    // La fin est adoucie : un son coupé net claque.
    let fondu = Millisecondes(10.0).echantillons();
    let longueur = son.len();
    for (place, echantillon) in son.iter_mut().enumerate() {
        *echantillon *= gain * ((longueur - place) as f32 / fondu).min(1.0);
    }
}

fn volume_moyen(son: &[f32]) -> f32 {
    (son.iter().map(|x| x * x).sum::<f32>() / son.len().max(1) as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_son_embarque_se_lit() {
        assert!(SONS.len() >= 50, "{} sons", SONS.len());
        for (id, _) in SONS {
            let son = embarque(id).unwrap_or_default();
            assert!(volume_moyen(&son) > SILENCE, "{id} est muet");
        }
    }

    #[test]
    fn chaque_bruitage_livre_est_fini_sans_crete_et_audible() {
        for bruit in LIVRES {
            let son = fabriquer(bruit.id);
            let crete = son.iter().fold(0f32, |max, x| max.max(x.abs()));
            assert!(son.iter().all(|x| x.is_finite()), "{}", bruit.id);
            assert!(crete <= CRETE_MAX + 1e-3, "{} : crête {crete}", bruit.id);
            assert!(crete > 0.1, "{} : crête {crete}", bruit.id);
            let fin = son.last().copied().unwrap_or_default();
            assert!(fin.abs() < 0.01, "{} finit sur {fin}", bruit.id);
        }
    }

    #[test]
    fn aucun_enregistrement_n_est_oublie() {
        for (id, _) in SONS.iter().filter(|(id, _)| !id.starts_with("b-")) {
            assert!(LIVRES.iter().any(|bruit| bruit.id == *id), "{id}");
        }
    }

    #[test]
    fn un_son_inconnu_est_vide() {
        assert!(fabriquer("licorne").is_empty());
        assert!(matiere("licorne").is_empty());
    }

    #[test]
    fn une_matiere_n_est_decodee_qu_une_fois() {
        assert!(Arc::ptr_eq(&matiere("b-loup"), &matiere("b-loup")));
        assert!((volume_moyen(&matiere("b-loup")) - VOLUME_MATIERE).abs() < 1e-3);
    }

    #[test]
    fn un_silence_reste_un_silence() {
        let mut son = vec![1e-6; 4800];
        normaliser(&mut son);
        assert_eq!(son, vec![1e-6; 4800]);
        normaliser(&mut []);
    }
}
