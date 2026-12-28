//! `--recevoir` : un ticket GitHub accepté devient `communaute/<nom>.json`.
//!
//! Le ticket est écrit par n'importe qui. Il arrive par des variables d'environnement, jamais
//! collé dans une commande, et seul le nom de fichier, simplifié, est affiché en retour.
use crate::{Resultat, dossier};
use runavox_moteur::{tickets, voix::Fiche};
use std::{env, fs::OpenOptions, io::Write, path::Path};

/// Personne ne propose cent voix du même nom : au-delà, quelque chose ne va pas.
const HOMONYMES_MAX: usize = 99;

pub fn lancer(dossier: &Path) -> Resultat {
    let nom = ranger(dossier, &variable("TICKET")?, &variable("COMPTE")?)?;
    println!("{nom}");
    Ok(())
}

fn variable(nom: &str) -> Resultat<String> {
    env::var(nom)
        .ok()
        .filter(|valeur| !valeur.trim().is_empty())
        .ok_or_else(|| format!("la variable {nom} est vide ou illisible"))
}

/// Écrit la voix sans jamais remplacer celle d'un autre, et rend son nom de fichier.
fn ranger(dossier: &Path, ticket: &str, compte: &str) -> Resultat<String> {
    let recue = tickets::recevoir(ticket, compte).map_err(|e| e.to_string())?;
    let base = &recue.nom_de_fichier;
    let noms = (1..=HOMONYMES_MAX).map(|rang| match rang {
        1 => base.clone(),
        _ => format!("{base}-{rang}"),
    });
    for nom in noms {
        let chemin = dossier.join(format!("{nom}.json"));
        if chemin.exists() {
            // Le même ticket accepté deux fois ne donne pas deux voix.
            if dossier::lire_fiche(&chemin).is_ok_and(|deja| deja == recue.fiche) {
                return Ok(nom);
            }
            continue;
        }
        creer(&chemin, &recue.fiche)?;
        return Ok(nom);
    }
    Err("trop de voix portent déjà ce nom".into())
}

fn creer(chemin: &Path, fiche: &Fiche) -> Resultat {
    let json = fiche.ecrire()?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(chemin)
        .and_then(|mut fichier| fichier.write_all(json.as_bytes()))
        .map_err(|e| dossier::erreur(chemin, &e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dossier::DossierDEssai, verifier};
    use runavox_moteur::voix;

    fn ticket(nom: &str, description: &str) -> String {
        let code = voix::vers_code(&voix::livrees()[0]);
        format!(
            "### Nom de la voix\n\n{nom}\n\n### Description\n\n{description}\n\n### Code de la voix\n\n{code}\n"
        )
    }

    #[test]
    fn deux_voix_du_meme_nom_ne_se_remplacent_pas() {
        let essai = DossierDEssai::new("recevoir");
        let ranger = |description| ranger(&essai.0, &ticket("Ogre", description), "quelquun");
        assert_eq!(ranger("Le premier").unwrap(), "ogre");
        assert_eq!(ranger("Le deuxième").unwrap(), "ogre-2");
        assert_eq!(ranger("Le premier").unwrap(), "ogre", "déjà rangé");
        assert_eq!(dossier::fiches(&essai.0).unwrap().len(), 2);
    }

    #[test]
    fn un_nom_piege_reste_dans_le_dossier() {
        let essai = DossierDEssai::new("recevoir-piege");
        let communaute = essai.0.join("communaute");
        std::fs::create_dir(&communaute).unwrap();
        for nom in [
            "../../evade",
            "CON",
            "/etc/passwd",
            "a`$(id)`",
            &"x".repeat(500),
        ] {
            ranger(&communaute, &ticket(nom, "@everyone <b>"), "quelquun").unwrap();
        }
        assert_eq!(
            dossier::contenu(&essai.0).unwrap(),
            std::slice::from_ref(&communaute)
        );
        assert_eq!(dossier::contenu(&communaute).unwrap().len(), 5);
        assert_eq!(verifier::defauts_du_dossier(&communaute).unwrap(), [""; 0]);
    }

    #[test]
    fn un_ticket_sans_voix_ne_cree_rien() {
        let essai = DossierDEssai::new("recevoir-vide");
        assert!(ranger(&essai.0, "bonjour", "quelquun").is_err());
        assert!(dossier::contenu(&essai.0).unwrap().is_empty());
        let absent = essai.0.join("absent");
        assert!(ranger(&absent, &ticket("Ogre", "x"), "quelquun").is_err());
    }
}
