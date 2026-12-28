//! Une seule appli ouverte à la fois. Deux se disputeraient le micro virtuel, les réglages et
//! les mises à jour. La seconde montre la fenêtre de la première et s'arrête.
use super::Dossier;
use std::{
    fs::{File, TryLockError},
    time::{Duration, Instant},
};

const VERROU: &str = "ouverte.verrou";
const APPEL: &str = "montrer";

/// À garder tant que l'appli est ouverte. Windows rend le verrou même si elle plante.
pub struct Instance {
    _verrou: Option<File>,
}

impl Instance {
    /// Rien si l'appli est déjà ouverte. `patience` laisse à l'ancienne le temps de se fermer,
    /// après une mise à jour.
    pub fn prendre(dossier: &Dossier, patience: Duration) -> Option<Self> {
        let debut = Instant::now();
        let Ok(verrou) = File::create(dossier.fichier(VERROU)) else {
            // Dossier protégé : mieux vaut ouvrir l'appli que la bloquer.
            return Some(Self { _verrou: None });
        };
        loop {
            match verrou.try_lock() {
                Ok(()) => {
                    let _ = std::fs::remove_file(dossier.fichier(APPEL));
                    return Some(Self {
                        _verrou: Some(verrou),
                    });
                }
                Err(TryLockError::Error(_)) => return Some(Self { _verrou: None }),
                Err(TryLockError::WouldBlock) if debut.elapsed() < patience => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(TryLockError::WouldBlock) => {
                    let _ = File::create(dossier.fichier(APPEL));
                    return None;
                }
            }
        }
    }
}

/// Vrai une fois si quelqu'un vient de vouloir ouvrir l'appli une seconde fois.
pub(super) fn appelee(dossier: &Dossier) -> bool {
    std::fs::remove_file(dossier.fichier(APPEL)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::essais::DossierProvisoire;

    #[test]
    fn la_seconde_appli_appelle_la_premiere_et_renonce() {
        let provisoire = DossierProvisoire::new("instance");
        let dossier = provisoire.donnees();
        let premiere = Instance::prendre(&dossier, Duration::ZERO);
        assert!(premiere.is_some());
        assert!(!appelee(&dossier));
        assert!(Instance::prendre(&dossier, Duration::ZERO).is_none());
        assert!(appelee(&dossier));
        assert!(!appelee(&dossier), "un seul appel par ouverture");
        drop(premiere);
        assert!(Instance::prendre(&dossier, Duration::ZERO).is_some());
    }

    #[test]
    fn apres_une_mise_a_jour_on_attend_que_l_ancienne_se_ferme() {
        let provisoire = DossierProvisoire::new("instance-attente");
        let dossier = provisoire.donnees();
        let ancienne = Instance::prendre(&dossier, Duration::ZERO);
        let fermeture = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(ancienne);
        });
        assert!(Instance::prendre(&dossier, Duration::from_secs(10)).is_some());
        fermeture.join().unwrap();
    }
}
