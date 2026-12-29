//! Table de bruitages : de vrais enregistrements du domaine public, et les fichiers ajoutés par
//! l'utilisateur.
use crate::unites::{Decibels, Millisecondes};
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, LazyLock, Mutex, PoisonError},
};

mod decodage;
mod liste;

pub use decodage::{ErreurSon, lire};
pub use liste::{Bruit, LIVRES, Rayon};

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

/// Par rapport au plus fort d'un fichier, ce qu'on n'entend plus au début ni à la fin.
const PRESQUE_RIEN: Decibels = Decibels(-50.0);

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

/// Décode un bruitage livré et règle son volume. Vide si l'identifiant est inconnu.
#[must_use]
pub fn fabriquer(id: &str) -> Vec<f32> {
    let mut son = embarque(id).unwrap_or_default();
    normaliser(&mut son);
    if !est_ambiance(id) {
        adoucir_la_fin(&mut son);
    }
    son
}

/// Une ambiance tourne en boucle : sa fin s'enchaîne déjà avec son début.
#[must_use]
pub fn est_ambiance(id: &str) -> bool {
    id.starts_with("l-")
}

/// Lit un fichier son (mp3, wav, ogg, flac, m4a), en mono à 48 kHz, 3 minutes au plus, au même
/// volume que les bruitages livrés. Le silence du début et de la fin est enlevé : le son part au
/// moment du clic.
///
/// # Errors
/// Quand le fichier n'existe pas ou ne contient pas de son lisible.
pub fn charger(chemin: &Path) -> Result<Vec<f32>, ErreurSon> {
    let mut son = sans_silence(lire(chemin)?);
    normaliser(&mut son);
    adoucir_la_fin(&mut son);
    Ok(son)
}

fn sans_silence(mut son: Vec<f32>) -> Vec<f32> {
    let crete = son.iter().fold(0f32, |max, x| max.max(x.abs()));
    let audible = |x: &f32| x.abs() > (crete * PRESQUE_RIEN.gain()).max(SILENCE);
    let (Some(debut), Some(fin)) = (son.iter().position(audible), son.iter().rposition(audible))
    else {
        return son;
    };
    let marge = Millisecondes(10.0).echantillons() as usize;
    son.truncate(fin + marge);
    son.drain(..debut.saturating_sub(marge));
    son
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
    for echantillon in son {
        *echantillon *= gain;
    }
}

/// Un son coupé net claque.
fn adoucir_la_fin(son: &mut [f32]) {
    let fondu = Millisecondes(10.0).echantillons();
    for (reste, echantillon) in son.iter_mut().rev().enumerate().take(fondu as usize) {
        *echantillon *= reste as f32 / fondu;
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
            let douce = est_ambiance(bruit.id) || fin.abs() < 1e-3;
            assert!(douce, "{} finit sur {fin}", bruit.id);
        }
    }

    /// Le lecteur fond les 40 dernières millisecondes d'une boucle dans les 40 premières. Quand
    /// elles sont identiques, la reprise est inaudible.
    #[test]
    fn une_ambiance_finit_comme_elle_commence() {
        let raccord = Millisecondes(40.0).echantillons() as usize;
        for bruit in LIVRES.iter().filter(|bruit| est_ambiance(bruit.id)) {
            let son = fabriquer(bruit.id);
            let (debut, fin) = (&son[..raccord], &son[son.len() - raccord..]);
            let ecart: Vec<f32> = debut.iter().zip(fin).map(|(a, b)| a - b).collect();
            let part = volume_moyen(&ecart) / volume_moyen(debut).max(SILENCE);
            assert!(part < 0.5, "{} : écart {part}", bruit.id);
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
    fn un_son_ajoute_part_au_moment_du_clic() {
        let mut son = vec![0.0; 48_000];
        son.extend([0.5; 4_800]);
        son.extend([0.0; 48_000]);
        let coupe = sans_silence(son);
        assert!((4_800..=5_800).contains(&coupe.len()), "{}", coupe.len());
        assert_eq!(sans_silence(vec![0.0; 100]).len(), 100);
        assert!(sans_silence(vec![]).is_empty());
    }

    #[test]
    fn un_silence_reste_un_silence() {
        let mut son = vec![1e-6; 4800];
        normaliser(&mut son);
        assert_eq!(son, vec![1e-6; 4800]);
        normaliser(&mut []);
    }
}
