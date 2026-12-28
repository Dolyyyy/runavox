//! Ce qu'on va chercher sur GitHub : les nouvelles versions et les voix de la communauté.
//!
//! Au démarrage, une nouvelle version s'installe toute seule. Ensuite elle est seulement
//! proposée : on ne coupe jamais la voix de quelqu'un en pleine partie.
use super::{Etat, ecrire_d_un_coup};
use crate::{
    coeur::verrou,
    communaute,
    maj::{self, Annonce, Etape},
    reseau::{GitHub, Source},
};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

const ENTRE_DEUX_REGARDS: Duration = Duration::from_secs(3600);
const APRES_UN_ECHEC: Duration = Duration::from_secs(300);
/// Passé ce délai, la personne s'est mise à parler : on ne redémarre plus sans demander.
const DEMARRAGE: Duration = Duration::from_secs(45);

/// Ce qu'on fait d'une version plus récente.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Decision {
    Installer,
    Proposer,
}

/// Une version que l'appli a déjà installée toute seule et qui se dit toujours plus récente est
/// mal publiée : la réinstaller à chaque ouverture tournerait en rond.
fn decider(annonce: &Annonce, automatique: bool, deja_installee: Option<&str>) -> Decision {
    if automatique && deja_installee.map(str::trim) != Some(annonce.version.trim()) {
        Decision::Installer
    } else {
        Decision::Proposer
    }
}

impl Etat {
    pub(super) fn suivre_github(self: Arc<Self>, apres_maj: bool) {
        let ouverture = Instant::now();
        let programme = std::env::current_exe().ok().filter(|_| maj::active());
        if let Some(programme) = &programme {
            maj::nettoyer(programme);
        }
        let mut au_demarrage = !apres_maj;
        let mut proposee = None;
        loop {
            let mut joint = true;
            if let Some(programme) = &programme {
                let automatique = au_demarrage && self.r().maj_auto;
                let encore_temps = || ouverture.elapsed() < DEMARRAGE;
                match maj::chercher(&GitHub) {
                    Ok(Some(annonce)) => {
                        self.accueillir(&annonce, automatique, programme, encore_temps, &proposee);
                        proposee = Some(annonce);
                    }
                    Ok(None) => {}
                    Err(_) => joint = false,
                }
            }
            au_demarrage = false;
            joint &= self.actualiser_communaute(&GitHub);
            std::thread::sleep(if joint {
                ENTRE_DEUX_REGARDS
            } else {
                APRES_UN_ECHEC
            });
        }
    }

    /// Installe ou propose une version plus récente.
    fn accueillir(
        &self,
        annonce: &Annonce,
        automatique: bool,
        programme: &Path,
        encore_temps: impl Fn() -> bool,
        deja_proposee: &Option<Annonce>,
    ) {
        let installee = std::fs::read_to_string(self.dossier.version_installee()).ok();
        match decider(annonce, automatique, installee.as_deref()) {
            Decision::Installer => self.mettre_a_jour(&GitHub, annonce, programme, encore_temps),
            Decision::Proposer => self.proposer(annonce, deja_proposee.as_ref()),
        }
    }

    /// Garde les voix déjà reçues si le catalogue est inaccessible ou illisible.
    pub(super) fn actualiser_communaute(&self, source: &impl Source) -> bool {
        let Ok(voix) = communaute::telecharger(source, &self.dossier) else {
            return false;
        };
        *verrou(&self.communaute) = voix;
        self.repeindre();
        true
    }

    /// Propose une version, sauf si on a déjà répondu « plus tard » pour celle-ci.
    fn proposer(&self, annonce: &Annonce, deja_proposee: Option<&Annonce>) {
        let mut etape = verrou(&self.maj);
        let refusee = *etape == Etape::Rien && deja_proposee == Some(annonce);
        if !refusee && !matches!(*etape, Etape::Telecharge(..)) {
            *etape = Etape::Disponible(annonce.clone());
        }
        drop(etape);
        self.repeindre();
    }

    /// Installe à la demande de la personne.
    pub fn lancer_maj(self: &Arc<Self>, annonce: Annonce) {
        let etat = self.clone();
        std::thread::spawn(move || match std::env::current_exe() {
            Ok(programme) => etat.mettre_a_jour(&GitHub, &annonce, &programme, || true),
            Err(_) => etat.noter_echec("Runavox ne retrouve pas son propre fichier.".into()),
        });
    }

    /// Télécharge, puis se remplace et se relance si `encore_temps`. Sinon la version, déjà
    /// téléchargée, est proposée.
    fn mettre_a_jour(
        &self,
        source: &impl Source,
        annonce: &Annonce,
        programme: &Path,
        encore_temps: impl Fn() -> bool,
    ) {
        let suivi = |pourcent| {
            *verrou(&self.maj) = Etape::Telecharge(annonce.version.clone(), pourcent);
            self.repeindre();
        };
        {
            let mut etape = verrou(&self.maj);
            if matches!(*etape, Etape::Telecharge(..)) {
                return;
            }
            *etape = Etape::Telecharge(annonce.version.clone(), 0);
        }
        let pret = match maj::preparer(source, annonce, programme, suivi) {
            Ok(pret) => pret,
            Err(erreur) => return self.noter_echec(erreur),
        };
        if !encore_temps() {
            *verrou(&self.maj) = Etape::Disponible(annonce.clone());
            self.repeindre();
            return;
        }
        self.sauver();
        self.ecrire();
        let version = annonce.version.trim().as_bytes();
        let notee = ecrire_d_un_coup(&self.dossier.version_installee(), version);
        if notee.is_err() {
            return self
                .noter_echec("Impossible d'écrire dans le dossier de données de Runavox.".into());
        }
        // En cas de réussite, on ne revient pas : la nouvelle version a pris la suite.
        match pret.poser().and_then(|posee| posee.relancer()) {
            Ok(()) => std::process::exit(0),
            Err(erreur) => self.noter_echec(erreur),
        }
    }

    fn noter_echec(&self, erreur: String) {
        *verrou(&self.maj) = Etape::Echec(erreur);
        self.repeindre();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        essais::{DossierProvisoire, FausseSource},
        maj::empreinte,
    };
    use std::{fs, path::PathBuf};

    const NEUF: &[u8] = b"MZ la nouvelle version";

    fn annonce(version: &str) -> Annonce {
        Annonce {
            version: version.into(),
            sha256: empreinte(NEUF),
            taille: NEUF.len() as u64,
        }
    }

    /// Une appli installée dans un dossier d'essai, et une version 1.2.0 publiée.
    struct Banc {
        etat: Etat,
        programme: PathBuf,
        source: FausseSource,
        _provisoire: DossierProvisoire,
    }

    impl Banc {
        fn new(nom: &str) -> Self {
            let provisoire = DossierProvisoire::new(nom);
            let programme = provisoire.chemin().join("Runavox.exe");
            fs::write(&programme, "MZ vieux").unwrap();
            Self {
                etat: Etat::nouveau(provisoire.donnees()),
                programme,
                source: FausseSource::avec("v1.2.0/Runavox.exe", NEUF),
                _provisoire: provisoire,
            }
        }
        fn mettre_a_jour(&self, encore_temps: bool) -> Etape {
            let nouvelle = annonce("1.2.0");
            self.etat
                .mettre_a_jour(&self.source, &nouvelle, &self.programme, || encore_temps);
            assert_eq!(fs::read(&self.programme).unwrap(), b"MZ vieux");
            self.etat.lire(&self.etat.maj)
        }
    }

    #[test]
    fn une_version_ne_s_installe_toute_seule_qu_une_fois() {
        let nouvelle = annonce("1.2.0");
        assert_eq!(decider(&nouvelle, true, None), Decision::Installer);
        assert_eq!(decider(&nouvelle, true, Some("1.1.0")), Decision::Installer);
        assert_eq!(
            decider(&nouvelle, true, Some("1.2.0\n")),
            Decision::Proposer
        );
        assert_eq!(decider(&nouvelle, false, None), Decision::Proposer);
    }

    #[test]
    fn un_telechargement_trop_long_ne_redemarre_pas_l_appli() {
        let banc = Banc::new("version-lente");
        assert_eq!(
            banc.mettre_a_jour(false),
            Etape::Disponible(annonce("1.2.0"))
        );
        assert!(!banc.etat.dossier.version_installee().exists());
        // Quand la personne accepte, tout est déjà là.
        assert_eq!(banc.source.demandes(), 1);
        banc.mettre_a_jour(true);
        assert_eq!(banc.source.demandes(), 1);
    }

    #[test]
    fn une_version_qui_ne_se_lance_pas_n_est_pas_retentee_toute_seule() {
        let banc = Banc::new("version-refusee");
        // Le fichier d'essai n'est pas un vrai programme : le lancement échoue.
        assert!(matches!(banc.mettre_a_jour(true), Etape::Echec(_)));
        let deja = fs::read_to_string(banc.etat.dossier.version_installee()).unwrap();
        assert_eq!(
            decider(&annonce("1.2.0"), true, Some(&deja)),
            Decision::Proposer
        );
    }

    #[test]
    fn sans_reseau_l_echec_est_dit_et_rien_ne_change() {
        let mut banc = Banc::new("version-coupee");
        banc.source = FausseSource::coupee();
        assert!(matches!(banc.mettre_a_jour(true), Etape::Echec(_)));
    }

    #[test]
    fn deux_mises_a_jour_ne_se_croisent_pas() {
        let banc = Banc::new("version-double");
        let en_cours = Etape::Telecharge("1.2.0".into(), 40);
        *verrou(&banc.etat.maj) = en_cours.clone();
        assert_eq!(banc.mettre_a_jour(true), en_cours);
        assert_eq!(banc.source.demandes(), 0);
        banc.etat.proposer(&annonce("1.2.0"), None);
        assert_eq!(banc.etat.lire(&banc.etat.maj), en_cours);
    }

    #[test]
    fn plus_tard_vaut_jusqu_a_la_version_suivante() {
        let banc = Banc::new("version-plus-tard");
        let etat = &banc.etat;
        let premiere = annonce("1.2.0");
        etat.proposer(&premiere, None);
        assert_eq!(etat.lire(&etat.maj), Etape::Disponible(premiere.clone()));
        *verrou(&etat.maj) = Etape::Rien;
        etat.proposer(&premiere, Some(&premiere));
        assert_eq!(etat.lire(&etat.maj), Etape::Rien);
        etat.proposer(&annonce("1.3.0"), Some(&premiere));
        assert!(matches!(etat.lire(&etat.maj), Etape::Disponible(_)));
    }
}
