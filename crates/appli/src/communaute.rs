//! Voix proposées par la communauté. L'appli lit un catalogue sur GitHub ; pour proposer une
//! voix, elle ouvre un ticket prérempli. Une fois acceptée, tout le monde la reçoit sans
//! attendre une nouvelle version.
use crate::{
    etat::{Dossier, ecrire_d_un_coup},
    maj::DEPOT,
    reseau::{Limites, Source},
    voix::{self, Voix},
};
use std::time::Duration;

const CATALOGUE: &str =
    "https://raw.githubusercontent.com/Dolyyyy/runavox/catalogue/catalogue.json";
const LIMITES: Limites = Limites {
    octets: 4 * 1024 * 1024,
    duree: Duration::from_secs(20),
};

/// Dernier catalogue reçu, pour marcher aussi sans connexion.
pub fn gardees(dossier: &Dossier) -> Vec<Voix> {
    std::fs::read(dossier.communaute())
        .map(|json| voix::catalogue(&json))
        .unwrap_or_default()
}

/// Une page d'erreur reçue à la place du catalogue ne doit pas effacer les voix déjà là.
pub fn telecharger(source: &impl Source, dossier: &Dossier) -> Result<Vec<Voix>, String> {
    let json = source.lire(CATALOGUE, LIMITES, &|_| {})?;
    serde_json::from_slice::<Vec<serde::de::IgnoredAny>>(&json)
        .map_err(|_| "Le catalogue est illisible.".to_string())?;
    // Sans copie sur le PC, les voix marchent quand même jusqu'à la fermeture.
    let _ = ecrire_d_un_coup(&dossier.communaute(), &json);
    Ok(voix::catalogue(&json))
}

/// Adresse d'un ticket GitHub déjà rempli avec la voix.
pub fn proposer(voix: &Voix, categorie: &str) -> String {
    let champs = [
        ("title", format!("Voix : {}", voix.nom)),
        ("nom", voix.nom.clone()),
        ("categorie", categorie.into()),
        ("description", voix.description.clone()),
        ("pseudo", voix.auteur.clone()),
        ("code", voix::vers_code(voix)),
    ];
    let mut adresse = format!("{DEPOT}/issues/new?template=voix.yml");
    for (nom, valeur) in champs {
        adresse += &format!("&{nom}={}", encoder(&valeur));
    }
    adresse
}

/// Encode un texte pour une adresse web.
fn encoder(texte: &str) -> String {
    texte
        .bytes()
        .map(|octet| {
            if octet.is_ascii_alphanumeric() || b"-_.~".contains(&octet) {
                char::from(octet).to_string()
            } else {
                format!("%{octet:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::essais::{DossierProvisoire, FausseSource};

    fn catalogue() -> Vec<u8> {
        let mut fiche = voix::Fiche::de(&voix::livrees()[0], voix::Categorie::Creatures);
        fiche.id = "essai".into();
        serde_json::to_vec(&[fiche]).unwrap()
    }

    #[test]
    fn l_adresse_du_ticket_est_bien_encodee() {
        let adresse = proposer(&voix::livrees()[0], "Créatures");
        assert!(adresse.is_ascii() && !adresse.contains(' '));
        assert!(adresse.contains("&categorie=Cr%C3%A9atures"));
        assert!(adresse.len() < 6000, "{} octets", adresse.len());
    }

    #[test]
    fn le_catalogue_recu_sert_ensuite_sans_connexion() {
        let provisoire = DossierProvisoire::new("catalogue");
        let dossier = provisoire.donnees();
        assert!(gardees(&dossier).is_empty());
        assert!(telecharger(&FausseSource::coupee(), &dossier).is_err());
        let source = FausseSource::avec("catalogue.json", &catalogue());
        assert_eq!(telecharger(&source, &dossier).unwrap().len(), 1);
        assert_eq!(gardees(&dossier)[0].id, "c-essai");
    }

    #[test]
    fn une_page_d_erreur_n_efface_pas_le_catalogue_garde() {
        let provisoire = DossierProvisoire::new("catalogue-page");
        let dossier = provisoire.donnees();
        let source = FausseSource::avec("catalogue.json", &catalogue());
        telecharger(&source, &dossier).unwrap();
        for faux in [&b"<html>Connexion au Wi-Fi</html>"[..], b"", b"{}"] {
            let page = FausseSource::avec("catalogue.json", faux);
            assert!(telecharger(&page, &dossier).is_err());
            assert_eq!(gardees(&dossier).len(), 1);
        }
    }
}
