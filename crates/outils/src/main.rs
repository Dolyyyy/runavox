//! Outils de développement, sans carte son ni fenêtre. À lancer depuis la racine du projet.
use std::{env, path::Path, process::ExitCode};

mod catalogue;
mod documentation;
mod dossier;
mod mesures;
mod niveaux;
mod pastilles;
mod recevoir;
mod rendre;
mod verifier;

/// Une erreur est une phrase, affichée telle quelle avant de quitter avec le code 1.
type Resultat<T = ()> = Result<T, String>;

const AIDE: &str = "\
Outils de Runavox, à lancer depuis la racine du projet.

  --rendre <extrait> <dossier> [nom]    écrit l'extrait transformé par chaque voix, et les
                                        bruitages. Avec un nom de voix, de bruitage ou de fichier
                                        de voix (communaute/ogre.json) : celui-là seulement
  --niveaux <extrait>...                règle le volume des fichiers de voix/ pour que toutes les
                                        voix soient aussi fortes que l'extrait
  --pastilles <extrait>                 essaie chaque effet de la palette, seul puis à fond
  --verifier                            contrôle voix/, communaute/ et leur documentation
  --documentation                       refait la liste des effets de voix/README.md
  --catalogue <dossier> <sortie.json>   rassemble un dossier de voix en un seul fichier
  --recevoir <dossier>                  range la voix d'un ticket GitHub, lu dans les variables
                                        TICKET (son texte) et COMPTE (qui l'a ouvert)

Un extrait est un fichier wav, ogg, mp3, flac ou m4a où quelqu'un parle.
Codes de sortie : 0 tout va bien, 1 quelque chose est à corriger, 2 commande mal écrite.";

/// Fait ce que demandent les arguments, ou rend `None` s'ils ne veulent rien dire.
fn lancer(arguments: &[&str]) -> Option<Resultat> {
    let racine = Path::new(".");
    Some(match arguments {
        ["--rendre", extrait, dossier] => {
            rendre::lancer(Path::new(extrait), Path::new(dossier), None)
        }
        ["--rendre", extrait, dossier, nom] => {
            rendre::lancer(Path::new(extrait), Path::new(dossier), Some(nom))
        }
        ["--niveaux", extraits @ ..] if !extraits.is_empty() => niveaux::lancer(racine, extraits),
        ["--pastilles", extrait] => pastilles::lancer(Path::new(extrait)),
        ["--verifier"] => verifier::lancer(racine),
        ["--documentation"] => documentation::lancer(racine),
        ["--catalogue", dossier, sortie] => {
            catalogue::lancer(Path::new(dossier), Path::new(sortie))
        }
        ["--recevoir", dossier] => recevoir::lancer(Path::new(dossier)),
        ["--aide" | "--help" | "-h"] => {
            println!("{AIDE}");
            Ok(())
        }
        _ => return None,
    })
}

fn main() -> ExitCode {
    // Un chemin peut contenir n'importe quoi : il est affiché de travers plutôt que de tout arrêter.
    let arguments: Vec<String> = env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match lancer(&arguments) {
        Some(Ok(())) => ExitCode::SUCCESS,
        Some(Err(erreur)) => {
            eprintln!("{erreur}");
            ExitCode::from(1)
        }
        None => {
            eprintln!("{AIDE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_commande_mal_ecrite_ne_lance_rien() {
        for arguments in [
            vec![],
            vec!["--rendre"],
            vec!["--rendre", "a.wav"],
            vec!["--niveaux"],
            vec!["--recevoir"],
            vec!["--catalogue", "communaute"],
            vec!["--licorne"],
        ] {
            assert!(lancer(&arguments).is_none(), "{arguments:?}");
        }
    }

    #[test]
    fn l_aide_cite_chaque_commande() {
        for commande in [
            "--rendre",
            "--niveaux",
            "--pastilles",
            "--verifier",
            "--documentation",
            "--catalogue",
            "--recevoir",
        ] {
            assert!(AIDE.contains(commande), "{commande}");
        }
        assert!(matches!(lancer(&["--aide"]), Some(Ok(()))));
    }
}
