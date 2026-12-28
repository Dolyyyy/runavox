//! Voix proposées par la communauté. L'appli lit un catalogue sur GitHub ; pour proposer une
//! voix, elle ouvre un ticket prérempli. Une fois acceptée, tout le monde la reçoit sans
//! attendre une nouvelle version.
use crate::{
    etat,
    maj::DEPOT,
    reseau,
    voix::{self, Voix},
};

const CATALOGUE: &str =
    "https://raw.githubusercontent.com/Dolyyyy/runavox/catalogue/catalogue.json";
const MAX: u64 = 4 * 1024 * 1024;

fn cache() -> std::path::PathBuf {
    etat::dossier().join("communaute.json")
}

/// Dernier catalogue reçu, pour marcher aussi sans connexion.
pub fn gardees() -> Vec<Voix> {
    std::fs::read(cache())
        .map(|j| voix::catalogue(&j))
        .unwrap_or_default()
}

pub fn telecharger() -> Result<Vec<Voix>, String> {
    let j = reseau::lire(CATALOGUE, MAX, 20, |_| {})?;
    let l = voix::catalogue(&j);
    if !l.is_empty() {
        let _ = std::fs::write(cache(), &j);
    }
    Ok(l)
}

/// Adresse d'un ticket GitHub déjà rempli avec la voix.
pub fn proposer(v: &Voix, categorie: &str) -> String {
    let champ = |s: &str| {
        s.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect::<String>()
    };
    format!(
        "{DEPOT}/issues/new?template=voix.yml&title={}&nom={}&categorie={}&description={}&pseudo={}&code={}",
        champ(&format!("Voix : {}", v.nom)),
        champ(&v.nom),
        champ(categorie),
        champ(&v.description),
        champ(&v.auteur),
        champ(&voix::vers_code(v))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_adresse_du_ticket_est_bien_encodee() {
        let u = proposer(&voix::livrees()[0], "Créatures");
        assert!(
            u.is_ascii() && !u.contains(' ') && u.len() < 6000,
            "{} octets",
            u.len()
        );
    }
}
