//! Retrouver une voix ou un effet : filtres et recherche sans accents.
use runavox_moteur::voix::{Categorie, Voix};

/// Texte en minuscules et sans accents, pour comparer ce que les gens tapent vraiment.
pub fn simplifier(texte: &str) -> String {
    let mut simple = String::with_capacity(texte.len());
    for lettre in texte.trim().to_lowercase().chars() {
        match lettre {
            'é' | 'è' | 'ê' | 'ë' => simple.push('e'),
            'à' | 'â' | 'ä' => simple.push('a'),
            'î' | 'ï' => simple.push('i'),
            'ô' | 'ö' => simple.push('o'),
            'û' | 'ù' | 'ü' => simple.push('u'),
            'ç' => simple.push('c'),
            'œ' => simple.push_str("oe"),
            '’' => simple.push('\''),
            autre => simple.push(autre),
        }
    }
    simple
}

/// Vrai si l'un des textes contient ce qui est cherché. Une recherche vide accepte tout.
pub fn correspond(recherche: &str, textes: &[&str]) -> bool {
    let cherche = simplifier(recherche);
    cherche.is_empty() || textes.iter().any(|t| simplifier(t).contains(&cherche))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Filtre {
    #[default]
    Toutes,
    Favoris,
    Categorie(Categorie),
}

impl Filtre {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Toutes => "Toutes",
            Self::Favoris => "Favoris",
            Self::Categorie(categorie) => categorie.nom(),
        }
    }

    /// Une recherche regarde dans toutes les voix, quel que soit le filtre choisi.
    pub fn garde(self, voix: &Voix, recherche: &str, favoris: &[String]) -> bool {
        if !recherche.trim().is_empty() {
            return correspond(recherche, &[&voix.nom, &voix.description, &voix.auteur]);
        }
        match self {
            Self::Toutes => true,
            Self::Favoris => favoris.contains(&voix.id),
            Self::Categorie(categorie) => voix.categorie == categorie,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voix(nom: &str, categorie: Categorie) -> Voix {
        Voix {
            id: simplifier(nom),
            nom: nom.into(),
            categorie,
            ..Voix::default()
        }
    }

    #[test]
    fn la_recherche_ignore_accents_et_majuscules() {
        for (cherche, texte) in [
            ("araignee", "Araignée géante"),
            ("CHŒUR", "Chœur des morts"),
            ("choeur", "Chœur des morts"),
            ("  coeur ", "Battement de cœur"),
            ("", "n'importe quoi"),
        ] {
            assert!(correspond(cherche, &[texte]), "{cherche} dans {texte}");
        }
        assert!(!correspond("dragon", &["Araignée géante", "Cliquetante"]));
    }

    #[test]
    fn une_recherche_passe_outre_le_filtre() {
        let troll = voix("Troll", Categorie::Creatures);
        let filtre = Filtre::Categorie(Categorie::Sorciers);
        assert!(!filtre.garde(&troll, "", &[]));
        assert!(filtre.garde(&troll, "tro", &[]));
    }

    #[test]
    fn les_filtres_gardent_ce_qu_ils_annoncent() {
        let troll = voix("Troll", Categorie::Creatures);
        assert!(Filtre::Toutes.garde(&troll, "", &[]));
        assert!(Filtre::Categorie(Categorie::Creatures).garde(&troll, "", &[]));
        assert!(!Filtre::Favoris.garde(&troll, "", &[]));
        assert!(Filtre::Favoris.garde(&troll, "", &["troll".into()]));
    }
}
