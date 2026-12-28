//! Le dossier de données : `%APPDATA%\Runavox` sous Windows.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Dossier(PathBuf);

impl Dossier {
    /// Celui de la personne connectée. `RUNAVOX_DONNEES` le déplace, pour les essais.
    pub fn personnel() -> Self {
        let chemin = std::env::var_os("RUNAVOX_DONNEES")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("APPDATA").map(|donnees| PathBuf::from(donnees).join("Runavox"))
            })
            .unwrap_or_else(|| std::env::temp_dir().join("runavox"));
        Self::ouvrir(chemin)
    }

    /// Crée le dossier s'il manque. Un échec se verra au premier enregistrement.
    pub fn ouvrir(chemin: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(chemin.join("sons"));
        Self(chemin)
    }

    pub fn fichier(&self, nom: &str) -> PathBuf {
        self.0.join(nom)
    }
    pub fn reglages(&self) -> PathBuf {
        self.fichier("reglages.json")
    }
    /// Copie de réglages illisibles, pour pouvoir les récupérer à la main.
    pub fn reglages_abimes(&self) -> PathBuf {
        self.fichier("reglages-abimes.json")
    }
    pub fn phrase(&self) -> PathBuf {
        self.fichier("phrase.wav")
    }
    pub fn communaute(&self) -> PathBuf {
        self.fichier("communaute.json")
    }
    /// Dernière version que l'appli a installée toute seule.
    pub fn version_installee(&self) -> PathBuf {
        self.fichier("derniere-maj.txt")
    }
    pub fn son(&self, fichier: &str) -> PathBuf {
        self.0.join("sons").join(fichier)
    }
}

/// Écrit d'abord à côté, puis remplace : une coupure de courant ne laisse jamais un fichier
/// à moitié écrit.
pub fn ecrire_d_un_coup(fichier: &Path, contenu: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let provisoire = fichier.with_extension("tmp");
    let mut sortie = std::fs::File::create(&provisoire)?;
    sortie.write_all(contenu)?;
    sortie.sync_all()?;
    drop(sortie);
    std::fs::rename(&provisoire, fichier)
}
