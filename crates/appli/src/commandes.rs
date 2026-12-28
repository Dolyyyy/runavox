//! Commandes sans fenêtre : diagnostic et vérifications de l'exe.
use crate::{
    audio::{self, Choix, Liste},
    coeur::{Partage, liaison},
    etat::Dossier,
    maj, ui, voix,
};
use runavox_moteur::unites::FREQUENCE;
use std::{
    fmt::Write,
    path::{Path, PathBuf},
    sync::atomic::Ordering::Relaxed,
    time::Duration,
};

const ECOUTE: Duration = Duration::from_secs(3);

enum Commande {
    /// Ouvre les vraies cartes son trois secondes et note ce qui se passe.
    Diagnostic,
    /// Installe VB-CABLE et remet le casque par défaut.
    #[cfg(windows)]
    Installer,
    /// Vérifie le paquet VB-CABLE embarqué, sans rien installer.
    #[cfg(windows)]
    Deballage,
    /// Écrit l'icône de l'exe (`.ico`) ou le logo (`.png`).
    Icone(PathBuf),
}

fn lire(arguments: &[String]) -> Option<Commande> {
    match arguments.first()?.as_str() {
        "--diagnostic" => Some(Commande::Diagnostic),
        #[cfg(windows)]
        "--installer" => Some(Commande::Installer),
        #[cfg(windows)]
        "--deballage" => Some(Commande::Deballage),
        "--icone" => arguments.get(1).map(|f| Commande::Icone(f.into())),
        _ => None,
    }
}

/// Vrai si une commande a été reconnue : l'appli n'a alors pas à s'ouvrir.
pub fn lancer(arguments: &[String]) -> bool {
    let Some(commande) = lire(arguments) else {
        return false;
    };
    match commande {
        Commande::Diagnostic => rendre_compte("diagnostic.txt", &diagnostic()),
        #[cfg(windows)]
        Commande::Installer => rendre_compte("installation.txt", &installation()),
        #[cfg(windows)]
        Commande::Deballage => rendre_compte("deballage.txt", &deballage()),
        Commande::Icone(fichier) => {
            if let Err(erreur) = ecrire_icone(&fichier) {
                eprintln!("{erreur}");
                std::process::exit(1);
            }
        }
    }
    true
}

/// Sous Windows l'appli n'a pas de console : le compte rendu va aussi dans un fichier.
fn rendre_compte(fichier: &str, texte: &str) {
    println!("{texte}");
    if std::fs::write(Dossier::personnel().fichier(fichier), texte).is_err() {
        eprintln!("Impossible d'écrire {fichier}");
    }
}

fn diagnostic() -> String {
    let liste = audio::lister();
    let choix = Choix::parmi(&liste, &Choix::default());
    let mut lignes = vec![format!("Runavox {}", maj::VERSION)];
    lignes.extend(decrire(&liste, &choix));
    lignes.push(essayer(&choix));
    lignes.join("\r\n") + "\r\n"
}

fn decrire(liste: &Liste, choix: &Choix) -> Vec<String> {
    let mut lignes = vec![];
    for (genre, appareils, choisis) in [
        ("Micro", &liste.micros, vec![&choix.micro]),
        ("Sortie", &liste.sorties, vec![&choix.casque, &choix.jeu]),
    ] {
        for appareil in appareils {
            let mut ligne = format!("{genre} : {}", appareil.nom);
            if choisis.contains(&&appareil.id) {
                ligne += "  <- choisi";
            }
            lignes.push(ligne);
        }
    }
    let present = if choix.jeu.is_empty() {
        "absent"
    } else {
        "présent"
    };
    lignes.push(format!("Micro virtuel : {present}"));
    lignes
}

fn essayer(choix: &Choix) -> String {
    let (_commande, reception) = liaison();
    let partage = Partage::new();
    let recette = voix::livrees()
        .first()
        .map(|voix| voix.recette.clone())
        .unwrap_or_default();
    let flux = match audio::ouvrir(choix, reception, partage.clone(), &recette) {
        Ok(flux) => flux,
        Err(erreur) => return format!("ERREUR : {erreur}"),
    };
    std::thread::sleep(ECOUTE);
    let mut ligne = String::new();
    let _ = write!(
        ligne,
        "Son reçu : {:.2} s sur {}, charge {:.1} %, avis : {}, panne : {}",
        partage.recus.load(Relaxed) as f32 / FREQUENCE,
        ECOUTE.as_secs(),
        partage.charge.load(Relaxed) as f32 / 10.0,
        flux.avis.as_deref().unwrap_or("aucun"),
        if flux.panne.load(Relaxed) {
            "oui"
        } else {
            "non"
        },
    );
    ligne
}

#[cfg(windows)]
fn installation() -> String {
    let pose = crate::cable::installer(false);
    let liste = audio::lister();
    let remis = crate::cable::mettre_par_defaut(&liste.casque_normal());
    format!(
        "{pose:?}, câble {:?}, remise du casque {remis}",
        liste.cable()
    )
}

#[cfg(windows)]
fn deballage() -> String {
    match crate::cable::deballer() {
        Err(erreur) => erreur,
        Ok(dossier) => {
            let fichiers = std::fs::read_dir(&dossier).map_or(0, Iterator::count);
            let taille = std::fs::metadata(dossier.join("VBCABLE_Setup_x64.exe"))
                .map_or(0, |fichier| fichier.len());
            let _ = std::fs::remove_dir_all(&dossier);
            format!("{fichiers} fichiers, installeur de {taille} octets")
        }
    }
}

/// L'icône de l'exe, ou le logo du README si le fichier demandé est un PNG.
fn ecrire_icone(fichier: &Path) -> Result<(), String> {
    let logo = fichier.extension().is_some_and(|e| e == "png");
    let image = if logo { ui::logo() } else { ui::ico() };
    std::fs::write(fichier, image.ok_or("icône illisible")?)
        .map_err(|erreur| format!("impossible d'écrire {} ({erreur})", fichier.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::essais::DossierProvisoire;

    #[test]
    fn un_argument_inconnu_laisse_l_appli_s_ouvrir() {
        assert!(!lancer(&[]));
        assert!(!lancer(&[maj::APRES_MAJ.into()]));
        assert!(!lancer(&["--icone".into()]), "sans fichier");
    }

    #[test]
    fn l_extension_choisit_entre_l_icone_et_le_logo() {
        let dossier = DossierProvisoire::new("icone");
        for (nom, debut) in [("app.ico", &[0, 0, 1, 0]), ("logo.png", b"\x89PNG")] {
            let fichier = dossier.chemin().join(nom);
            ecrire_icone(&fichier).unwrap();
            assert!(std::fs::read(&fichier).unwrap().starts_with(debut), "{nom}");
        }
    }
}
