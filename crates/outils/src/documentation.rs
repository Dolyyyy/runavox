//! `--documentation` : la liste des effets et de leurs réglages dans `voix/README.md`, tirée du
//! code. Le reste du fichier s'écrit à la main.
use crate::{Resultat, dossier};
use runavox_moteur::{
    genres::{Genre, Reglage, Unite},
    noeuds::{MODELES, Modele},
};
use std::path::Path;

pub const FICHIER: &str = "voix/README.md";
const DEBUT: &str = "<!-- effets : cette partie est faite par runavox-outils --documentation -->";
const FIN: &str = "<!-- fin des effets -->";

pub fn lancer(racine: &Path) -> Resultat {
    let chemin = racine.join(FICHIER);
    let refait = refaire(&lire(racine)?)?;
    dossier::ecrire(&chemin, refait)?;
    println!("{FICHIER} est à jour.");
    Ok(())
}

pub fn a_jour(racine: &Path) -> Resultat<bool> {
    let ecrit = lire(racine)?;
    Ok(refaire(&ecrit)? == ecrit)
}

/// Sous Windows, git peut mettre des `\r` que le code ne met pas.
fn lire(racine: &Path) -> Resultat<String> {
    let octets = dossier::lire(&racine.join(FICHIER))?;
    String::from_utf8(octets)
        .map(|texte| texte.replace("\r\n", "\n"))
        .map_err(|_| format!("{FICHIER} n'est pas du texte lisible"))
}

/// Le fichier avec sa liste refaite, le reste intact.
fn refaire(texte: &str) -> Resultat<String> {
    let (avant, suite) = texte
        .split_once(DEBUT)
        .ok_or_else(|| format!("{FICHIER} : il manque la ligne « {DEBUT} »"))?;
    let (_, apres) = suite
        .split_once(FIN)
        .ok_or_else(|| format!("{FICHIER} : il manque la ligne « {FIN} »"))?;
    Ok(format!("{avant}{DEBUT}\n\n{}{FIN}{apres}", liste()))
}

fn liste() -> String {
    Genre::TOUS.iter().map(|genre| chapitre(*genre)).collect()
}

fn chapitre(genre: Genre) -> String {
    let mut texte = format!(
        "### {}\n\n| Effet | Nom dans le Labo | Ce qu'il fait | Déjà réglé sur |\n| --- | --- | --- | --- |\n",
        genre.nom()
    );
    for modele in MODELES.iter().filter(|modele| modele.genre == genre) {
        texte += &format!(
            "| `{}` | {} | {} | {} |\n",
            modele.id,
            modele.nom,
            modele.description,
            deja_regle(modele)
        );
    }
    texte += "\n| Réglage | Ce qu'il change | Valeurs | Au départ |\n| --- | --- | --- | --- |\n";
    for reglage in genre.reglages() {
        texte += &format!(
            "| `{}` | {} | {} | `{}` |\n",
            reglage.cle,
            explication(reglage),
            valeurs(reglage),
            ecrire(reglage, reglage.defaut)
        );
    }
    texte + "\n"
}

/// Ce que l'effet change par rapport aux valeurs de départ, écrit comme dans une fiche.
fn deja_regle(modele: &Modele) -> String {
    let changes: Vec<String> = modele
        .genre
        .reglages()
        .iter()
        .zip(modele.valeurs)
        .filter(|(reglage, valeur)| reglage.defaut != *valeur)
        .map(|(reglage, valeur)| format!("{}={}", reglage.cle, ecrire(reglage, valeur)))
        .collect();
    if changes.is_empty() {
        String::new()
    } else {
        format!("`{}`", changes.join(" "))
    }
}

fn explication(reglage: &Reglage) -> String {
    if reglage.aide.is_empty() {
        reglage.nom.into()
    } else {
        format!("{}. {}", reglage.nom, reglage.aide)
    }
}

fn valeurs(reglage: &Reglage) -> String {
    let unite = match reglage.unite {
        Unite::Choix(noms) => {
            return noms
                .iter()
                .map(|nom| format!("`{}`", nom.replace(' ', "_")))
                .collect::<Vec<_>>()
                .join(", ");
        }
        Unite::Part | Unite::Nombre => "",
        Unite::DemiTons => " demi-tons",
        Unite::Hertz => " Hz",
        Unite::Millisecondes => " millisecondes",
        Unite::Decibels => " dB",
        Unite::Secondes => " secondes",
    };
    format!("de {} à {}{unite}", reglage.min, reglage.max)
}

fn ecrire(reglage: &Reglage, valeur: f32) -> String {
    reglage.coder(valeur).replace(' ', "_")
}

#[cfg(test)]
mod tests {
    use super::*;
    use runavox_moteur::noeuds::ecrite_stricte;

    #[test]
    fn la_liste_cite_chaque_effet_et_chaque_reglage() {
        let liste = liste();
        for modele in MODELES.iter() {
            assert!(
                liste.contains(&format!("| `{}` |", modele.id)),
                "{}",
                modele.id
            );
            let ligne = format!("{} {}", modele.id, deja_regle(modele).replace('`', ""));
            assert_eq!(
                ecrite_stricte(&ligne).unwrap().lignes(),
                [modele.id],
                "ce que dit la liste se recopie tel quel"
            );
        }
        for genre in Genre::TOUS {
            assert_eq!(liste.matches(&format!("### {}\n", genre.nom())).count(), 1);
        }
    }

    #[test]
    fn seule_la_partie_entre_les_reperes_change() {
        let ancien = format!("Bonjour\n\n{DEBUT}\n\nvieux\n{FIN}\n\nAu revoir\n");
        let neuf = refaire(&ancien).unwrap();
        assert!(neuf.starts_with("Bonjour\n\n<!--") && neuf.ends_with("-->\n\nAu revoir\n"));
        assert!(!neuf.contains("vieux"));
        assert_eq!(refaire(&neuf).unwrap(), neuf);
        assert!(refaire("rien").is_err());
        assert!(refaire(DEBUT).is_err());
    }
}
