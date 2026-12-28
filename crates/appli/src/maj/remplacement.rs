//! Remplacer le programme pendant qu'il tourne. Windows refuse d'écraser un programme ouvert,
//! mais accepte de le renommer : l'ancien devient `Runavox.exe.ancien`, effacé au démarrage
//! suivant.
use super::{Annonce, DUREE_TELECHARGEMENT};
use crate::reseau::{Limites, Source};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

/// Donné à la nouvelle version pour qu'elle attende la fermeture de l'ancienne.
pub const APRES_MAJ: &str = "--apres-maj";

fn voisin(programme: &Path, fin: &str) -> PathBuf {
    let mut nom = programme.file_name().unwrap_or_default().to_os_string();
    nom.push(fin);
    programme.with_file_name(nom)
}
fn neuf(programme: &Path) -> PathBuf {
    voisin(programme, ".neuf")
}
fn ancien(programme: &Path) -> PathBuf {
    voisin(programme, ".ancien")
}

fn dossier_protege(erreur: io::Error) -> String {
    match erreur.kind() {
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
            "Runavox n'a pas le droit d'écrire dans son dossier. Déplace Runavox.exe ailleurs, \
             par exemple sur le Bureau, puis relance-le."
                .into()
        }
        io::ErrorKind::StorageFull => "Il n'y a plus de place sur le disque.".into(),
        _ => format!("Impossible d'écrire dans le dossier de Runavox ({erreur})."),
    }
}

/// Une version téléchargée et vérifiée, posée à côté du programme.
#[derive(Debug)]
pub struct Prete {
    programme: PathBuf,
}

/// Une version qui a pris la place du programme.
#[derive(Debug)]
pub struct Posee {
    programme: PathBuf,
}

/// Télécharge et vérifie la version annoncée. Si elle l'a déjà été, ne la redemande pas.
pub fn preparer(
    source: &impl Source,
    annonce: &Annonce,
    programme: &Path,
    suivi: impl Fn(u8),
) -> Result<Prete, String> {
    let adresse = annonce.adresse()?;
    let neuf = neuf(programme);
    let prete = Prete {
        programme: programme.into(),
    };
    if fs::read(&neuf).is_ok_and(|contenu| annonce.verifier(&contenu).is_ok()) {
        return Ok(prete);
    }
    // Avant de télécharger : si le dossier est protégé, autant le savoir tout de suite.
    let mut fichier = File::create(&neuf).map_err(dossier_protege)?;
    let limites = Limites {
        octets: annonce.taille,
        duree: DUREE_TELECHARGEMENT,
    };
    let pourcent = |octets: u64| suivi((octets * 100 / annonce.taille).min(100) as u8);
    let resultat = source
        .lire(&adresse, limites, &pourcent)
        .and_then(|contenu| {
            annonce.verifier(&contenu)?;
            fichier
                .write_all(&contenu)
                .and_then(|()| fichier.sync_all())
                .map_err(dossier_protege)
        });
    drop(fichier);
    if let Err(erreur) = resultat {
        let _ = fs::remove_file(&neuf);
        return Err(erreur);
    }
    Ok(prete)
}

impl Prete {
    /// Prend la place du programme en cours. En cas d'échec, rien n'a changé.
    pub fn poser(self) -> Result<Posee, String> {
        let programme = self.programme;
        let ancien = ancien(&programme);
        let _ = fs::remove_file(&ancien);
        fs::rename(&programme, &ancien).map_err(dossier_protege)?;
        if let Err(erreur) = fs::rename(neuf(&programme), &programme) {
            let _ = fs::rename(&ancien, &programme);
            return Err(dossier_protege(erreur));
        }
        Ok(Posee { programme })
    }
}

impl Posee {
    /// Lance la nouvelle version. Si Windows ou un antivirus la refuse, remet l'ancienne : la
    /// personne ne doit jamais se retrouver sans appli.
    pub fn relancer(self) -> Result<(), String> {
        let Err(erreur) = Command::new(&self.programme).arg(APRES_MAJ).spawn() else {
            return Ok(());
        };
        let _ = fs::remove_file(&self.programme);
        let _ = fs::rename(ancien(&self.programme), &self.programme);
        Err(format!(
            "Windows n'a pas voulu lancer la nouvelle version ({erreur}). L'ancienne est gardée."
        ))
    }
}

/// Efface l'ancien programme, qui peut mettre quelques secondes à se fermer.
pub fn nettoyer(programme: &Path) {
    let ancien = ancien(programme);
    for _ in 0..20 {
        if !ancien.exists() || fs::remove_file(&ancien).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        essais::{DossierProvisoire, FausseSource},
        maj::empreinte,
    };
    use std::cell::RefCell;

    const NEUF: &[u8] = b"MZ la nouvelle version";

    fn annonce(contenu: &[u8]) -> Annonce {
        Annonce {
            version: "1.2.3".into(),
            sha256: empreinte(contenu),
            taille: contenu.len() as u64,
        }
    }
    fn programme(dossier: &DossierProvisoire) -> PathBuf {
        let programme = dossier.chemin().join("Runavox.exe");
        fs::write(&programme, "MZ vieux").unwrap();
        programme
    }
    fn publiee() -> FausseSource {
        FausseSource::avec("v1.2.3/Runavox.exe", NEUF)
    }

    #[test]
    fn la_nouvelle_version_prend_la_place_et_l_ancienne_s_efface_ensuite() {
        let dossier = DossierProvisoire::new("maj");
        let programme = programme(&dossier);
        let suivi = RefCell::new(vec![]);
        let prete = preparer(&publiee(), &annonce(NEUF), &programme, |pourcent| {
            suivi.borrow_mut().push(pourcent);
        });
        assert_eq!(fs::read(&programme).unwrap(), b"MZ vieux", "pas encore");
        prete.unwrap().poser().unwrap();
        assert_eq!(suivi.into_inner(), [100]);
        assert_eq!(fs::read(&programme).unwrap(), NEUF);
        assert_eq!(fs::read(ancien(&programme)).unwrap(), b"MZ vieux");
        assert!(!neuf(&programme).exists());
        nettoyer(&programme);
        assert!(!ancien(&programme).exists());
        assert!(programme.exists());
    }

    #[test]
    fn un_telechargement_faux_ou_coupe_ne_touche_a_rien() {
        let dossier = DossierProvisoire::new("maj-fausse");
        let programme = programme(&dossier);
        let truquee = Annonce {
            sha256: empreinte(b"MZ autre chose de pareil"),
            ..annonce(NEUF)
        };
        let courte = Annonce {
            taille: 5,
            ..annonce(NEUF)
        };
        for (source, annonce) in [
            (publiee(), truquee),
            (publiee(), courte),
            (FausseSource::coupee(), annonce(NEUF)),
        ] {
            assert!(preparer(&source, &annonce, &programme, |_| {}).is_err());
            assert_eq!(fs::read(&programme).unwrap(), b"MZ vieux");
            assert!(!neuf(&programme).exists());
        }
    }

    #[test]
    fn une_version_deja_telechargee_n_est_pas_redemandee() {
        let dossier = DossierProvisoire::new("maj-gardee");
        let programme = programme(&dossier);
        preparer(&publiee(), &annonce(NEUF), &programme, |_| {}).unwrap();
        let sans_reseau = FausseSource::coupee();
        assert!(preparer(&sans_reseau, &annonce(NEUF), &programme, |_| {}).is_ok());
        // Abîmée entre-temps, elle ne passe plus.
        fs::write(neuf(&programme), "MZ abîmée").unwrap();
        assert!(preparer(&sans_reseau, &annonce(NEUF), &programme, |_| {}).is_err());
    }

    #[test]
    fn un_dossier_protege_donne_une_phrase_claire_sans_rien_telecharger() {
        let dossier = DossierProvisoire::new("maj-protegee");
        let programme = programme(&dossier);
        // Un dossier à la place du fichier : impossible d'écrire, même en administrateur.
        fs::create_dir(neuf(&programme)).unwrap();
        let source = publiee();
        assert!(preparer(&source, &annonce(NEUF), &programme, |_| {}).is_err());
        assert_eq!(source.demandes(), 0);
        assert!(programme.exists());
        let phrase = dossier_protege(io::ErrorKind::PermissionDenied.into());
        assert!(phrase.contains("Déplace Runavox.exe"), "{phrase}");
    }

    #[test]
    fn si_la_nouvelle_version_ne_se_lance_pas_l_ancienne_revient() {
        let dossier = DossierProvisoire::new("maj-refusee");
        let programme = programme(&dossier);
        let prete = preparer(&publiee(), &annonce(NEUF), &programme, |_| {}).unwrap();
        // Le fichier d'essai n'est pas un vrai programme : le système refuse de le lancer.
        let erreur = prete.poser().unwrap().relancer().unwrap_err();
        assert!(erreur.contains("L'ancienne est gardée"), "{erreur}");
        assert_eq!(fs::read(&programme).unwrap(), b"MZ vieux");
        assert!(!ancien(&programme).exists());
    }

    #[test]
    fn si_le_fichier_neuf_a_disparu_le_programme_reste_en_place() {
        let dossier = DossierProvisoire::new("maj-disparue");
        let programme = programme(&dossier);
        let prete = preparer(&publiee(), &annonce(NEUF), &programme, |_| {}).unwrap();
        fs::remove_file(neuf(&programme)).unwrap();
        assert!(prete.poser().is_err());
        assert_eq!(fs::read(&programme).unwrap(), b"MZ vieux");
    }
}
