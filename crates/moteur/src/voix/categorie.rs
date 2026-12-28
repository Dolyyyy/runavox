//! Les catégories où se rangent les voix.
use serde::{Deserialize, Serialize};
use std::{fmt, ops::Deref};

/// Catégorie d'une voix. L'ordre est celui de l'écran.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(try_from = "String", into = "&'static str")]
pub enum Categorie {
    Sorciers,
    Creatures,
    Esprits,
    Narration,
    ObjetsEnchantes,
    Classiques,
    /// Voix reçues du catalogue de la communauté.
    Communaute,
    /// Voix faites ou reçues par le joueur.
    #[default]
    MesVoix,
}

/// Noms des catégories qu'une fiche peut porter.
pub const CATEGORIES: [&str; 6] = [
    Categorie::Sorciers.nom(),
    Categorie::Creatures.nom(),
    Categorie::Esprits.nom(),
    Categorie::Narration.nom(),
    Categorie::ObjetsEnchantes.nom(),
    Categorie::Classiques.nom(),
];
pub const COMMUNAUTE: &str = Categorie::Communaute.nom();
pub const MES_VOIX: &str = Categorie::MesVoix.nom();

impl Categorie {
    /// Celles qu'une fiche peut porter. Les autres sont posées par l'appli.
    pub const DES_FICHES: [Self; 6] = [
        Self::Sorciers,
        Self::Creatures,
        Self::Esprits,
        Self::Narration,
        Self::ObjetsEnchantes,
        Self::Classiques,
    ];

    #[must_use]
    pub const fn nom(self) -> &'static str {
        match self {
            Self::Sorciers => "Sorciers",
            Self::Creatures => "Créatures",
            Self::Esprits => "Esprits",
            Self::Narration => "Narration",
            Self::ObjetsEnchantes => "Objets enchantés",
            Self::Classiques => "Classiques",
            Self::Communaute => "Communauté",
            Self::MesVoix => "Mes voix",
        }
    }

    /// La catégorie de ce nom, parmi celles qu'une fiche peut porter.
    #[must_use]
    pub fn depuis_nom(nom: &str) -> Option<Self> {
        Self::DES_FICHES
            .into_iter()
            .find(|categorie| categorie.nom() == nom)
    }
}

/// L'interface affiche et compare les catégories par leur nom.
impl Deref for Categorie {
    type Target = str;
    fn deref(&self) -> &str {
        self.nom()
    }
}

impl PartialEq<&str> for Categorie {
    fn eq(&self, nom: &&str) -> bool {
        self.nom() == *nom
    }
}

impl fmt::Display for Categorie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.nom())
    }
}

impl From<Categorie> for &'static str {
    fn from(categorie: Categorie) -> Self {
        categorie.nom()
    }
}

impl TryFrom<String> for Categorie {
    type Error = String;
    fn try_from(nom: String) -> Result<Self, Self::Error> {
        Self::depuis_nom(&nom).ok_or_else(|| {
            format!(
                "catégorie inconnue : « {nom} » (au choix : {})",
                CATEGORIES.join(", ")
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_fiche_ne_porte_que_ses_propres_categories() {
        for (categorie, nom) in Categorie::DES_FICHES.into_iter().zip(CATEGORIES) {
            let json = format!("{nom:?}");
            assert_eq!(serde_json::to_string(&categorie).unwrap(), json);
            assert_eq!(serde_json::from_str::<Categorie>(&json).unwrap(), categorie);
        }
        for refusee in [COMMUNAUTE, MES_VOIX, "sorciers", ""] {
            let erreur = serde_json::from_str::<Categorie>(&format!("{refusee:?}")).unwrap_err();
            assert!(
                erreur.to_string().contains("catégorie inconnue"),
                "{erreur}"
            );
        }
    }
}
