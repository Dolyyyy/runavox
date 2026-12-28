//! Les seuls accès à Internet de l'appli : la version publiée et le catalogue de voix, tous
//! deux sur GitHub. Rien n'est jamais envoyé.
use std::{io::Read, time::Duration};

const ATTENTE_CONNEXION: Duration = Duration::from_secs(5);

/// Ce qu'on accepte de recevoir.
#[derive(Clone, Copy, Debug)]
pub struct Limites {
    pub octets: u64,
    pub duree: Duration,
}

/// D'où viennent les fichiers : GitHub, ou une fausse source dans les tests.
pub trait Source {
    /// `suivi` reçoit le nombre d'octets déjà arrivés.
    fn lire(&self, adresse: &str, limites: Limites, suivi: &dyn Fn(u64))
    -> Result<Vec<u8>, String>;
}

pub struct GitHub;

impl Source for GitHub {
    fn lire(
        &self,
        adresse: &str,
        limites: Limites,
        suivi: &dyn Fn(u64),
    ) -> Result<Vec<u8>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .https_only(true)
            .timeout_connect(Some(ATTENTE_CONNEXION))
            .timeout_global(Some(limites.duree))
            .user_agent("Runavox")
            .build()
            .into();
        let mut reponse = agent.get(adresse).call().map_err(|erreur| match erreur {
            ureq::Error::StatusCode(code) => format!("GitHub ne répond pas comme prévu ({code})."),
            _ => "Pas de connexion à GitHub.".to_string(),
        })?;
        recevoir(reponse.body_mut().as_reader(), limites.octets, suivi)
    }
}

fn recevoir(mut flux: impl Read, max: u64, suivi: &dyn Fn(u64)) -> Result<Vec<u8>, String> {
    let mut recu = Vec::new();
    let mut morceau = [0u8; 65536];
    loop {
        let lus = flux
            .read(&mut morceau)
            .map_err(|_| "La connexion s'est coupée.".to_string())?;
        if lus == 0 {
            return Ok(recu);
        }
        recu.extend_from_slice(&morceau[..lus]);
        if recu.len() as u64 > max {
            return Err("Le fichier est plus gros que prévu.".into());
        }
        suivi(recu.len() as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_fichier_trop_gros_est_abandonne_en_route() {
        let infini = std::io::repeat(7);
        assert!(recevoir(infini, 100_000, &|_| {}).is_err());
        let recu = recevoir(&[7u8; 1000][..], 1000, &|_| {});
        assert_eq!(recu.map(|r| r.len()), Ok(1000));
    }
}
