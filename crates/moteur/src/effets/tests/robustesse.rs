//! Quoi qu'on règle et quoi qu'il entre, le son reste propre, fini et à l'heure.
use super::*;
use crate::{
    genres::{Genre, Unite},
    noeuds::{MODELES, Modele, Noeud, Recette},
    voix,
};
use std::time::Instant;

fn seul(noeud: Noeud) -> Recette {
    Recette {
        noeuds: vec![noeud],
        gain: 0.0,
    }
}

/// Un modèle par genre d'effet : les autres ne changent que les réglages.
fn un_par_genre() -> impl Iterator<Item = &'static Modele> {
    Genre::TOUS
        .iter()
        .map(|genre| MODELES.iter().find(|m| m.genre == *genre).unwrap())
}

#[test]
fn les_reglages_extremes_restent_finis_et_raisonnables() {
    for modele in un_par_genre() {
        for bout in 0..1 << modele.genre.reglages().len() {
            let mut noeud = Noeud::de(modele);
            for (i, reglage) in modele.genre.reglages().iter().enumerate() {
                noeud.valeurs[i] = if bout >> i & 1 == 1 {
                    reglage.max
                } else {
                    reglage.min
                };
            }
            let mut chaine = Chaine::new(&seul(noeud));
            let mut son = HOMME[..echantillons(0.4)].to_vec();
            son.chunks_mut(480).for_each(|bloc| chaine.traiter(bloc));
            let crete = son.iter().fold(0f32, |m, x| m.max(x.abs()));
            assert!(son.iter().all(|x| x.is_finite()), "{noeud:?}");
            assert!(crete < 30.0, "{noeud:?} monte à {crete}");
        }
    }
}

#[test]
fn une_entree_aberrante_ne_casse_rien() {
    let aberrations = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        1e30,
        -1e30,
        1e-40,
    ];
    for modele in MODELES.iter() {
        let mut chaine = Chaine::new(&seul(Noeud::de(modele)));
        let mut mauvais: Vec<f32> = aberrations.iter().copied().cycle().take(4800).collect();
        chaine.traiter(&mut mauvais);
        assert!(mauvais.iter().all(|x| x.is_finite()), "{}", modele.id);
        // Le micro doit marcher de nouveau tout de suite après.
        let mut son = FEMME[..echantillons(1.0)].to_vec();
        son.chunks_mut(480).for_each(|bloc| chaine.traiter(bloc));
        let perte = volume(&FEMME[..echantillons(1.0)]) - volume(&son);
        assert!(perte < 15.0, "{} perd {perte} dB", modele.id);
    }
}

#[test]
fn le_silence_reste_silencieux() {
    for modele in MODELES.iter().filter(|m| m.genre != Genre::Fond) {
        let mut chaine = Chaine::new(&seul(Noeud::de(modele)));
        let mut son = vec![0.0; echantillons(1.0)];
        son.chunks_mut(480).for_each(|bloc| chaine.traiter(bloc));
        assert!(volume(&son) < -80.0, "{}", modele.id);
    }
}

#[test]
fn les_blocs_de_toute_taille_donnent_le_meme_son() {
    let recette = ecrite("rauque | inverse | choeur | cathedrale | miroitement | echo").unwrap();
    let son = &FEMME[..echantillons(1.0)];
    let rendu = |taille: usize| {
        let mut chaine = Chaine::new(&recette);
        let mut son = son.to_vec();
        son.chunks_mut(taille).for_each(|bloc| chaine.traiter(bloc));
        son
    };
    let (petits, grands) = (rendu(441), rendu(9600));
    let ecart = petits
        .iter()
        .zip(&grands)
        .fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(ecart < 0.02, "{ecart}");
}

/// Tourne chaque bouton d'un bout à l'autre pendant une note tenue.
#[test]
fn tourner_un_bouton_ne_clique_pas() {
    let note = note(220.0, 1.0);
    let milieu = note.len() / 2;
    let mut clics = vec![];
    for modele in un_par_genre().filter(|m| !matches!(m.genre, Genre::Fond | Genre::Repos)) {
        for (i, reglage) in modele.genre.reglages().iter().enumerate() {
            if matches!(reglage.unite, Unite::Choix(_)) {
                continue;
            }
            let regle = |valeur| {
                let mut noeud = Noeud::de(modele);
                noeud.valeurs[i] = valeur;
                seul(noeud)
            };
            let fixe = |valeur| {
                let mut son = note.clone();
                Chaine::new(&regle(valeur)).traiter(&mut son);
                cassure(&son[milieu / 2..])
            };
            for (depart, arrivee) in [(reglage.min, reglage.max), (reglage.max, reglage.min)] {
                let mut son = note.clone();
                let mut chaine = Chaine::new(&regle(depart));
                chaine.traiter(&mut son[..milieu]);
                chaine.regler(&regle(arrivee));
                chaine.traiter(&mut son[milieu..]);
                let clic = cassure(&son[milieu - 100..]);
                let crete = son.iter().fold(0f32, |m, x| m.max(x.abs()));
                // Une cassure 24 dB sous la note se perd dans le changement lui-même.
                let permis = 1.5 * fixe(depart).max(fixe(arrivee)) + 0.06 * crete;
                if clic > permis {
                    let bouton = format!("{} {}", modele.id, reglage.nom);
                    clics.push(format!(
                        "{bouton} de {depart} à {arrivee} : {clic} > {permis}"
                    ));
                }
            }
        }
    }
    assert!(clics.is_empty(), "{}", clics.join("\n"));
}

#[test]
fn doser_un_effet_ou_changer_son_volume_ne_clique_pas() {
    let note = note(220.0, 1.0);
    for texte in ["sature", "filtre h=500", "hauteur h=5", "metal"] {
        let recette = |dosage, volume| {
            let mut recette = ecrite(texte).unwrap();
            recette.noeuds[0].dosage = dosage;
            recette.noeuds[0].volume = volume;
            recette
        };
        let mut fixe = note.clone();
        Chaine::new(&recette(1.0, 0.0)).traiter(&mut fixe);
        let mut son = note.clone();
        let mut chaine = Chaine::new(&recette(1.0, 0.0));
        for (morceau, (dosage, volume)) in
            son.chunks_mut(12_000)
                .zip([(1.0, 0.0), (0.0, 0.0), (0.0, 6.0), (1.0, 0.0)])
        {
            chaine.regler(&recette(dosage, volume));
            chaine.traiter(morceau);
        }
        let (clic, permis) = (cassure(&son[9000..]), 2.0 * cassure(&fixe[9000..]) + 0.004);
        assert!(clic < permis, "{texte} : {clic} > {permis}");
    }
}

#[test]
fn les_voix_livrees_sont_propres_et_legeres() {
    for voix in voix::livrees() {
        for son in [&*FEMME, &*HOMME] {
            let mut chaine = Chaine::new(&voix.recette);
            let mut son = son.clone();
            let duree = son.len() as f32 / FREQUENCE;
            let debut = Instant::now();
            son.chunks_mut(480).for_each(|bloc| chaine.traiter(bloc));
            let charge = debut.elapsed().as_secs_f32() / duree;
            assert!(son.iter().all(|x| x.is_finite()), "{}", voix.id);
            // 4 % d'un cœur au plus sur un PC courant ; large marge pour les machines d'essai.
            assert!(charge < 0.25, "{} prend {:.0} %", voix.id, charge * 100.0);
            let volume = volume(&son);
            assert!((-40.0..-8.0).contains(&volume), "{} : {volume}", voix.id);
        }
    }
}
