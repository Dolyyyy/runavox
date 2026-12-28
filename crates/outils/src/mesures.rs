//! Faire passer un son dans une voix, et mesurer ce qui en sort.
use crate::{Resultat, dossier};
use runavox_moteur::{
    effets::{Biquad, Chaine, Limiteur},
    noeuds::Recette,
    psola::{self, Gorge, Psola},
    sons,
    unites::{Decibels, FREQUENCE, Hertz, Secondes},
};
use std::{path::Path, time::Instant};

/// Le son arrive par paquets de 10 ms, comme dans l'appli.
const PAQUET: usize = 480;

/// Lit un extrait de voix sans toucher à son volume.
pub fn lire(chemin: &Path) -> Resultat<Vec<f32>> {
    sons::lire(chemin).map_err(|erreur| format!("{} : {erreur}", chemin.display()))
}

pub fn ecrire(chemin: &Path, son: &[f32]) -> Resultat {
    let format = hound::WavSpec {
        channels: 1,
        sample_rate: FREQUENCE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let ecriture = || {
        let mut fichier = hound::WavWriter::create(chemin, format)?;
        for x in son {
            fichier.write_sample((x.clamp(-1.0, 1.0) * 32767.0) as i16)?;
        }
        fichier.finalize()
    };
    ecriture().map_err(|erreur| match erreur {
        hound::Error::IoError(cause) => dossier::erreur(chemin, &cause),
        autre => format!("{} : {autre}", chemin.display()),
    })
}

pub fn duree(son: &[f32]) -> Secondes {
    Secondes(son.len() as f32 / FREQUENCE)
}

/// Plus haute valeur du son. À partir de 1, il est écrêté.
pub fn crete(son: &[f32]) -> f32 {
    son.iter().fold(0.0, |max, x| max.max(x.abs()))
}

/// Volume pendant la parole seulement : la moitié la plus forte, pour ne pas compter les silences.
pub fn volume(son: &[f32]) -> Decibels {
    let mut energies: Vec<f32> = son
        .chunks(2400)
        .map(|c| c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32)
        .collect();
    energies.sort_by(|a, b| b.total_cmp(a));
    energies.truncate((energies.len() / 2).max(1));
    let moyenne = energies.iter().sum::<f32>() / energies.len().max(1) as f32;
    Decibels::depuis_gain(moyenne.sqrt())
}

/// Hauteur la plus courante de la voix, ou 0 Hz si personne ne parle.
pub fn hauteur(son: &[f32]) -> Hertz {
    // Comme à l'entrée d'une chaîne : un décalage du micro fausserait la mesure.
    let mut coupe_bas = Biquad::default();
    coupe_bas.passe_haut(70.0);
    let son: Vec<f32> = son.iter().map(|x| coupe_bas.tic(*x)).collect();
    let mut suivi = Psola::new();
    let neutre = Gorge::default();
    let mut notes = Vec::new();
    for paquet in son.chunks(240) {
        suivi.traiter(&mut paquet.to_vec(), &neutre);
        if suivi.f0 > 0.0 {
            notes.push(suivi.f0);
        }
    }
    notes.sort_by(f32::total_cmp);
    Hertz(notes.get(notes.len() / 2).copied().unwrap_or_default())
}

/// Le son transformé, et la part du temps réel que cela a pris, en pour cent.
///
/// `habituelle` est la hauteur de la personne qui parle : l'appli finit par la connaître, et la
/// fixer rend le résultat indépendant des voix passées avant.
/// Un seul `NaN` rend l'appli muette : c'est une erreur, pas une mesure.
pub fn passer(son: &[f32], habituelle: Hertz, recette: &Recette) -> Resultat<(Vec<f32>, f32)> {
    psola::fixer_habitude(habituelle.0);
    let mut chaine = Chaine::new(recette);
    let mut transforme = son.to_vec();
    let debut = Instant::now();
    for paquet in transforme.chunks_mut(PAQUET) {
        chaine.traiter(paquet);
    }
    let charge = debut.elapsed().as_secs_f32() / duree(son).0.max(f32::EPSILON) * 100.0;
    if transforme.iter().all(|x| x.is_finite()) {
        Ok((transforme, charge))
    } else {
        Err("la sortie contient des valeurs infinies".into())
    }
}

/// Ce que le jeu entend : l'appli finit toujours par ce limiteur.
pub fn limiter(son: &mut [f32]) {
    let mut limiteur = Limiteur::new();
    for x in son {
        *x = limiteur.tic(*x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dossier::DossierDEssai;
    use std::f32::consts::TAU;

    fn note(hertz: f32, force: f32) -> Vec<f32> {
        (0..48_000)
            .map(|i| (i as f32 / FREQUENCE * hertz * TAU).sin() * force)
            .collect()
    }

    #[test]
    fn le_volume_ne_compte_pas_les_silences() {
        let mut son = note(200.0, 0.5);
        let seul = volume(&son);
        assert!((seul.0 + 9.03).abs() < 0.1, "{seul:?}");
        son.extend(vec![0.0; 48_000]);
        assert!((volume(&son).0 - seul.0).abs() < 0.1);
        assert!(volume(&[]).0 < -100.0);
    }

    #[test]
    fn un_wav_ecrit_se_relit() {
        let essai = DossierDEssai::new("wav");
        let chemin = essai.0.join("note.wav");
        let son = note(200.0, 0.5);
        ecrire(&chemin, &son).unwrap();
        let relu = lire(&chemin).unwrap();
        assert_eq!(relu.len(), son.len());
        assert!(relu.iter().zip(&son).all(|(a, b)| (a - b).abs() < 1e-4));
    }

    #[test]
    fn un_chemin_impossible_donne_une_phrase() {
        let absent = Path::new("dossier-absent/son.wav");
        assert!(lire(absent).unwrap_err().contains("introuvable"));
        assert!(ecrire(absent, &[0.0]).unwrap_err().contains("introuvable"));
    }
}
