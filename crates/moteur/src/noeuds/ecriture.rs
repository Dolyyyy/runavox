//! L'écriture courte d'une chaîne, celle des fichiers de voix : `geant h=-6 | b-troll f=0.7 |
//! cachot`. Un choix s'écrit par son nom, avec `_` à la place des espaces.
use super::{MAX_NOEUDS, Noeud, Recette, VOLUME_MAX, VOLUME_MIN, borner_volume, modele};
use std::fmt;

/// Mots réservés, communs à tous les effets.
const DOSAGE: &str = "mix";
const VOLUME: &str = "vol";
const COUPE: &str = "coupe";

/// Ce qui empêche de lire une chaîne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErreurChaine {
    EffetInconnu(String),
    /// Le mot n'est pas de la forme `réglage=valeur`.
    MotIncompris {
        effet: String,
        mot: String,
    },
    ReglageInconnu {
        effet: String,
        cle: String,
    },
    ValeurInconnue {
        effet: String,
        mot: String,
    },
    HorsBornes {
        effet: String,
        mot: String,
        bornes: String,
    },
    TropLongue,
}

impl fmt::Display for ErreurChaine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EffetInconnu(effet) => write!(f, "effet inconnu : {effet}"),
            Self::MotIncompris { effet, mot } => {
                write!(f, "{effet} : « {mot} » devrait s'écrire réglage=valeur")
            }
            Self::ReglageInconnu { effet, cle } => {
                write!(f, "{effet} n'a pas de réglage « {cle} »")
            }
            Self::ValeurInconnue { effet, mot } => {
                write!(f, "{effet} : valeur inconnue dans « {mot} »")
            }
            Self::HorsBornes { effet, mot, bornes } => {
                write!(f, "{effet} : « {mot} » est hors des bornes ({bornes})")
            }
            Self::TropLongue => write!(f, "{MAX_NOEUDS} effets au maximum"),
        }
    }
}

impl std::error::Error for ErreurChaine {}

/// Que faire d'une valeur hors des bornes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bornes {
    Ramener,
    Refuser,
}

/// Lit une chaîne. Une valeur trop grande ou trop petite est ramenée à la borne : une voix écrite
/// pour une autre version de Runavox reste utilisable.
///
/// # Errors
/// Quand un effet ou un réglage n'existe pas, ou que la chaîne est trop longue.
pub fn ecrite(texte: &str) -> Result<Recette, ErreurChaine> {
    lire(texte, Bornes::Ramener)
}

/// Lit une chaîne sans rien corriger, pour relire le travail d'un contributeur.
///
/// # Errors
/// Comme [`ecrite`], et aussi quand une valeur est hors de ses bornes.
pub fn ecrite_stricte(texte: &str) -> Result<Recette, ErreurChaine> {
    lire(texte, Bornes::Refuser)
}

fn lire(texte: &str, bornes: Bornes) -> Result<Recette, ErreurChaine> {
    let noeuds = texte
        .split('|')
        .map(str::trim)
        .filter(|effet| !effet.is_empty())
        .map(|effet| lire_noeud(effet, bornes))
        .collect::<Result<Vec<_>, _>>()?;
    if noeuds.len() > MAX_NOEUDS {
        return Err(ErreurChaine::TropLongue);
    }
    Ok(Recette { noeuds, gain: 0.0 })
}

fn lire_noeud(texte: &str, bornes: Bornes) -> Result<Noeud, ErreurChaine> {
    let mut mots = texte.split_whitespace();
    let effet = mots.next().unwrap_or_default();
    let modele = modele(effet).ok_or_else(|| ErreurChaine::EffetInconnu(effet.into()))?;
    let mut noeud = Noeud::de(modele);
    for mot in mots {
        if mot == COUPE {
            noeud.actif = false;
        } else {
            regler(&mut noeud, mot, bornes)?;
        }
    }
    Ok(noeud)
}

/// Applique un mot `réglage=valeur`.
fn regler(noeud: &mut Noeud, mot: &str, bornes: Bornes) -> Result<(), ErreurChaine> {
    let modele = noeud.modele;
    let effet = || modele.id.to_owned();
    let (cle, texte) = mot
        .split_once('=')
        .ok_or_else(|| ErreurChaine::MotIncompris {
            effet: effet(),
            mot: mot.into(),
        })?;
    let nombre = || texte.parse::<f32>().ok().filter(|n| n.is_finite());
    let (destination, lue, min, max) = match cle {
        DOSAGE => (&mut noeud.dosage, nombre(), 0.0, 1.0),
        VOLUME => (&mut noeud.volume, nombre(), VOLUME_MIN.0, VOLUME_MAX.0),
        _ => {
            let (place, reglage) =
                modele
                    .genre
                    .reglage(cle)
                    .ok_or_else(|| ErreurChaine::ReglageInconnu {
                        effet: effet(),
                        cle: cle.into(),
                    })?;
            let lue = reglage.lire_brut(&texte.replace('_', " "));
            (&mut noeud.valeurs[place], lue, reglage.min, reglage.max)
        }
    };
    let valeur = lue.ok_or_else(|| ErreurChaine::ValeurInconnue {
        effet: effet(),
        mot: mot.into(),
    })?;
    if bornes == Bornes::Refuser && !(min..=max).contains(&valeur) {
        return Err(ErreurChaine::HorsBornes {
            effet: effet(),
            mot: mot.into(),
            bornes: format!("{min} à {max}"),
        });
    }
    *destination = valeur.clamp(min, max);
    Ok(())
}

impl Recette {
    /// Contraire de [`ecrite`] : une ligne par effet, sans ce que la pastille règle déjà.
    #[must_use]
    pub fn lignes(&self) -> Vec<String> {
        self.noeuds.iter().map(Noeud::ligne).collect()
    }
}

impl Noeud {
    fn ligne(&self) -> String {
        let mut ligne = self.modele.id.to_owned();
        let mut ajouter = |cle: &str, valeur: &str| {
            ligne.push(' ');
            ligne.push_str(cle);
            ligne.push('=');
            ligne.push_str(valeur);
        };
        for (reglage, valeur) in self.reglages_changes() {
            ajouter(
                reglage.cle,
                &reglage.coder(arrondir(valeur)).replace(' ', "_"),
            );
        }
        if self.dosage != self.modele.dosage {
            ajouter(DOSAGE, &arrondir(self.dosage).to_string());
        }
        if self.volume != 0.0 {
            ajouter(VOLUME, &arrondir(borner_volume(self.volume)).to_string());
        }
        if !self.actif {
            ligne.push(' ');
            ligne.push_str(COUPE);
        }
        ligne
    }
}

/// Au millième : assez fin pour l'oreille, assez court pour l'œil.
fn arrondir(valeur: f32) -> f32 {
    (valeur * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genres::Unite;
    use crate::noeuds::MODELES;

    #[test]
    fn lit_une_chaine_complete() {
        let recette = ecrite("geant h=-6 mix=0.5 | r-grogne q=tout_le_temps vol=-3 coupe").unwrap();
        let [geant, grogne] = recette.noeuds.as_slice() else {
            panic!("{recette:?}")
        };
        assert_eq!((geant.valeurs[0], geant.dosage), (-6.0, 0.5));
        assert!(geant.actif && !grogne.actif);
        assert_eq!((grogne.valeurs[3], grogne.volume), (1.0, -3.0));
    }

    #[test]
    fn chaque_pastille_fait_l_aller_retour() {
        for modele in MODELES.iter() {
            assert_eq!(
                Noeud::de(modele).ligne(),
                modele.id,
                "rien à écrire sans retouche"
            );
            let mut noeud = Noeud::de(modele);
            noeud.actif = false;
            noeud.dosage = 0.25;
            noeud.volume = -6.5;
            for (place, reglage) in modele.genre.reglages().iter().enumerate() {
                noeud.valeurs[place] = match reglage.unite {
                    Unite::Choix(noms) => (noms.len() - 1) as f32,
                    _ => arrondir(reglage.valeur(0.37)),
                };
            }
            let relu = ecrite_stricte(&noeud.ligne()).unwrap();
            assert_eq!(relu.noeuds, [noeud], "{}", noeud.ligne());
        }
    }

    #[test]
    fn explique_chaque_faute() {
        for (texte, phrase) in [
            ("licorne", "effet inconnu : licorne"),
            ("geant h", "geant : « h » devrait s'écrire réglage=valeur"),
            ("geant z=1", "geant n'a pas de réglage « z »"),
            ("geant h=NaN", "geant : valeur inconnue dans « h=NaN »"),
            ("geant vol=inf", "geant : valeur inconnue dans « vol=inf »"),
            (
                "geant h=-99",
                "geant : « h=-99 » est hors des bornes (-24 à 24)",
            ),
            (
                "geant mix=2",
                "geant : « mix=2 » est hors des bornes (0 à 1)",
            ),
        ] {
            assert_eq!(
                ecrite_stricte(texte).unwrap_err().to_string(),
                phrase,
                "{texte}"
            );
        }
        let longue = vec!["volume"; MAX_NOEUDS + 1].join("|");
        assert_eq!(ecrite(&longue), Err(ErreurChaine::TropLongue));
    }

    #[test]
    fn une_valeur_trop_grande_est_ramenee_a_sa_borne() {
        let recette = ecrite("geant h=-1e30 mix=9 vol=1e20").unwrap();
        let noeud = recette.noeuds[0];
        assert_eq!(
            (noeud.valeurs[0], noeud.dosage, noeud.volume),
            (-24.0, 1.0, 24.0)
        );
    }
}
