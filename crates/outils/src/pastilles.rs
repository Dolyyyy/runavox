//! `--pastilles` : chaque effet de la palette, seul, en service puis réglé aux deux bouts.
use crate::{Resultat, mesures};
use runavox_moteur::{
    genres::Reglage,
    noeuds::{MODELES, Modele, Noeud, Recette},
    unites::{Hertz, Secondes},
};
use std::path::Path;

pub fn lancer(extrait: &Path) -> Resultat {
    let extrait = mesures::lire(extrait)?;
    let hauteur = mesures::hauteur(&extrait);
    let court = |secondes: Secondes| {
        let longueur = secondes.echantillons() as usize;
        &extrait[..extrait.len().min(longueur)]
    };
    for modele in MODELES.iter() {
        essayer(modele, hauteur, court(Secondes(3.0)), court(Secondes(1.0)))
            .map_err(|erreur| format!("{} : {erreur}", modele.id))?;
    }
    Ok(())
}

fn essayer(modele: &'static Modele, hauteur: Hertz, extrait: &[f32], bref: &[f32]) -> Resultat {
    let passer = |noeud: Noeud, son: &[f32]| {
        let noeuds = vec![noeud];
        mesures::passer(son, hauteur, &Recette { noeuds, gain: 0.0 })
    };
    let (son, charge) = passer(Noeud::de(modele), extrait)?;
    let au_bout = |bout: fn(&Reglage) -> f32| {
        let mut noeud = Noeud::de(modele);
        for (valeur, reglage) in noeud.valeurs.iter_mut().zip(modele.genre.reglages()) {
            *valeur = bout(reglage);
        }
        passer(noeud, bref).map(|(son, _)| mesures::crete(&son))
    };
    let pire = au_bout(|reglage| reglage.min)?.max(au_bout(|reglage| reglage.max)?);
    println!(
        "{:<14} volume {:>6.1} (origine {:.1})  crete {:.2}  cpu {charge:.2} %  crete aux bornes {pire:.2}",
        modele.id,
        mesures::volume(&son).0,
        mesures::volume(extrait).0,
        mesures::crete(&son),
    );
    Ok(())
}
