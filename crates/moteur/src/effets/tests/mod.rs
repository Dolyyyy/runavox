//! Tests des effets, et de quoi fabriquer et mesurer des sons.
mod promesses;
mod robustesse;

use super::Chaine;
use crate::{noeuds::ecrite, sons, unites::FREQUENCE};
use std::{f32::consts::TAU, path::Path, sync::LazyLock};

/// Extraits de voix parlée, du domaine public.
pub(crate) static FEMME: LazyLock<Vec<f32>> = LazyLock::new(|| extrait("femme.ogg"));
pub(crate) static HOMME: LazyLock<Vec<f32>> = LazyLock::new(|| extrait("homme.ogg"));

fn extrait(nom: &str) -> Vec<f32> {
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("essais");
    sons::charger(&dossier.join(nom)).unwrap()
}

pub(crate) fn echantillons(secondes: f32) -> usize {
    (secondes * FREQUENCE) as usize
}

pub(crate) fn note(frequence: f32, secondes: f32) -> Vec<f32> {
    (0..echantillons(secondes))
        .map(|i| 0.3 * (i as f32 * frequence / FREQUENCE * TAU).sin())
        .collect()
}

/// Passe un son, par blocs de 10 ms, dans une chaîne écrite comme dans les fichiers de voix.
pub(super) fn passer(chaine: &str, son: &[f32]) -> Vec<f32> {
    let mut chaine = Chaine::new(&ecrite(chaine).unwrap());
    let mut son = son.to_vec();
    son.chunks_mut(480).for_each(|bloc| chaine.traiter(bloc));
    son
}

/// Volume moyen, en décibels.
pub(crate) fn volume(son: &[f32]) -> f32 {
    let energie = son.iter().map(|x| x * x).sum::<f32>() / son.len() as f32;
    10.0 * energie.max(1e-20).log10()
}

/// Volume d'une seule fréquence, en décibels.
pub(crate) fn volume_a(son: &[f32], frequence: f32) -> f32 {
    let pas = f64::from(frequence / FREQUENCE) * std::f64::consts::TAU;
    let (mut reel, mut imaginaire) = (0.0f64, 0.0f64);
    for (i, x) in son.iter().enumerate() {
        // Fenêtre de Hann : les fréquences voisines ne débordent pas.
        let fenetre = 1.0 - (i as f64 / son.len() as f64 * std::f64::consts::TAU).cos();
        let (sinus, cosinus) = (i as f64 * pas).sin_cos();
        reel += f64::from(*x) * fenetre * cosinus;
        imaginaire += f64::from(*x) * fenetre * sinus;
    }
    let amplitude = 2.0 * reel.hypot(imaginaire) / son.len() as f64;
    20.0 * amplitude.max(1e-10).log10() as f32
}

/// Plus forte cassure d'un son : un clic y dépasse de loin tout ce que fait une voix.
pub(super) fn cassure(son: &[f32]) -> f32 {
    son.windows(4)
        .map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}
