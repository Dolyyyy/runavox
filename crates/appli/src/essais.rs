//! Ce dont plusieurs tests ont besoin.
use crate::{
    etat::Dossier,
    reseau::{Limites, Source},
};
use runavox_moteur::unites::FREQUENCE;
use std::{
    cell::Cell,
    path::{Path, PathBuf},
};

/// Dossier à part, effacé à la fin du test.
pub struct DossierProvisoire(PathBuf);

impl DossierProvisoire {
    pub fn new(nom: &str) -> Self {
        let chemin = std::env::temp_dir().join(format!("runavox-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&chemin);
        std::fs::create_dir_all(&chemin).unwrap();
        Self(chemin)
    }
    pub fn chemin(&self) -> &Path {
        &self.0
    }
    pub fn donnees(&self) -> Dossier {
        Dossier::ouvrir(self.0.clone())
    }
}

impl Drop for DossierProvisoire {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Un Internet avec un seul fichier, ou coupé.
pub struct FausseSource {
    fichier: Option<(String, Vec<u8>)>,
    demandes: Cell<u32>,
}

impl FausseSource {
    /// Répond aux adresses qui finissent par `fin`.
    pub fn avec(fin: &str, contenu: &[u8]) -> Self {
        Self {
            fichier: Some((fin.into(), contenu.into())),
            demandes: Cell::new(0),
        }
    }
    pub fn coupee() -> Self {
        Self {
            fichier: None,
            demandes: Cell::new(0),
        }
    }
    pub fn demandes(&self) -> u32 {
        self.demandes.get()
    }
}

impl Source for FausseSource {
    fn lire(
        &self,
        adresse: &str,
        limites: Limites,
        suivi: &dyn Fn(u64),
    ) -> Result<Vec<u8>, String> {
        self.demandes.set(self.demandes.get() + 1);
        match &self.fichier {
            Some((fin, contenu)) if adresse.ends_with(fin.as_str()) => {
                if contenu.len() as u64 > limites.octets {
                    return Err("Le fichier est plus gros que prévu.".into());
                }
                suivi(contenu.len() as u64);
                Ok(contenu.clone())
            }
            Some(_) => Err("GitHub ne répond pas comme prévu (404).".into()),
            None => Err("Pas de connexion à GitHub.".into()),
        }
    }
}

/// Compte ce que le fil courant demande à la mémoire, pour vérifier que le fil audio n'alloue
/// ni ne libère rien.
mod memoire {
    use std::{
        alloc::{GlobalAlloc, Layout, System},
        cell::Cell,
    };

    thread_local! {
        static APPELS: Cell<Option<u32>> = const { Cell::new(None) };
    }

    struct Compteur;

    fn compter() {
        // Pendant la fermeture d'un fil, le compteur n'existe plus : rien à compter.
        let _ = APPELS.try_with(|appels| appels.set(appels.get().map(|nombre| nombre + 1)));
    }

    // SAFETY: tout est confié tel quel à l'allocateur du système. Compter n'alloue pas : le
    // compteur est une simple cellule propre au fil, prête dès le départ.
    unsafe impl GlobalAlloc for Compteur {
        unsafe fn alloc(&self, place: Layout) -> *mut u8 {
            compter();
            // SAFETY: mêmes conditions que celles de l'appelant.
            unsafe { System.alloc(place) }
        }
        unsafe fn dealloc(&self, adresse: *mut u8, place: Layout) {
            compter();
            // SAFETY: mêmes conditions que celles de l'appelant.
            unsafe { System.dealloc(adresse, place) }
        }
        unsafe fn realloc(&self, adresse: *mut u8, place: Layout, taille: usize) -> *mut u8 {
            compter();
            // SAFETY: mêmes conditions que celles de l'appelant.
            unsafe { System.realloc(adresse, place, taille) }
        }
    }

    #[global_allocator]
    static COMPTEUR: Compteur = Compteur;

    pub fn appels_pendant(travail: impl FnOnce()) -> u32 {
        APPELS.set(Some(0));
        travail();
        APPELS.replace(None).unwrap_or(0)
    }
}
pub use memoire::appels_pendant;

/// Une note pure.
pub fn note(hertz: f32, amplitude: f32, secondes: f32) -> Vec<f32> {
    let pas = std::f32::consts::TAU * hertz / FREQUENCE;
    (0..(secondes * FREQUENCE) as usize)
        .map(|rang| (rang as f32 * pas).sin() * amplitude)
        .collect()
}

/// Niveau moyen (efficace).
pub fn niveau(son: &[f32]) -> f32 {
    (son.iter().map(|x| x * x).sum::<f32>() / son.len().max(1) as f32).sqrt()
}

/// Plus grand écart entre deux échantillons voisins : un clic en fait un énorme.
pub fn plus_grand_saut(son: &[f32]) -> f32 {
    son.windows(2)
        .map(|voisins| (voisins[1] - voisins[0]).abs())
        .fold(0.0, f32::max)
}
