//! Tickets GitHub par lesquels la communauté propose ses voix. N'importe qui peut en ouvrir un :
//! rien de ce qu'il contient n'est exécuté, et tout ce qui en sort est contrôlé.
use crate::voix::{self, Categorie, DESCRIPTION_MAX, Fiche, NOM_MAX};
use std::fmt;

/// Au-delà, ce n'est pas une voix qu'on nous propose.
const TICKET_MAX: usize = 100_000;
/// Ce que GitHub écrit quand un champ facultatif est resté vide.
const SANS_REPONSE: &str = "_No response_";

/// Une voix acceptée : son nom de fichier, sans extension, et sa fiche.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposition {
    pub nom_de_fichier: String,
    pub fiche: Fiche,
}

/// Pourquoi un ticket ne donne pas de voix. Le texte est publié en commentaire : il ne reprend
/// jamais ce que le ticket contient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurTicket {
    TropLong,
    AucunCode,
    CodeIllisible,
    AucunEffet,
    NomIllisible,
    Lien,
}

impl fmt::Display for ErreurTicket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TropLong => "ce ticket est trop long",
            Self::AucunCode => "aucun code de voix dans ce ticket",
            Self::CodeIllisible => "le code de voix est illisible, il manque peut-être la fin",
            Self::AucunEffet => "cette voix n'a aucun effet",
            Self::NomIllisible => "le nom doit contenir des lettres de A à Z ou des chiffres",
            Self::Lien => "le nom, la description et le pseudo ne peuvent pas contenir de lien",
        })
    }
}

impl std::error::Error for ErreurTicket {}

/// Transforme un ticket accepté en fiche de voix. `compte` est le compte GitHub qui l'a ouvert.
///
/// # Errors
/// Quand le ticket ne contient pas de voix utilisable.
pub fn recevoir(corps: &str, compte: &str) -> Result<Proposition, ErreurTicket> {
    if corps.len() > TICKET_MAX {
        return Err(ErreurTicket::TropLong);
    }
    let mut recue = voix::depuis_code(code(corps)?).ok_or(ErreurTicket::CodeIllisible)?;
    if recue.recette.noeuds.is_empty() {
        return Err(ErreurTicket::AucunEffet);
    }
    // Sans pseudo, c'est le compte GitHub du ticket : l'auteur écrit dans le code ne fait pas foi.
    recue.auteur = compte.into();
    for (titre, champ, max) in [
        ("Nom de la voix", &mut recue.nom, NOM_MAX),
        ("Description", &mut recue.description, DESCRIPTION_MAX),
        ("Ton pseudo", &mut recue.auteur, NOM_MAX),
    ] {
        let texte = reponse(corps, titre).unwrap_or_default();
        if contient_un_lien(texte) || contient_un_lien(champ) {
            return Err(ErreurTicket::Lien);
        }
        *champ = Some(texte_simple(texte, max))
            .filter(|texte| !texte.is_empty())
            .unwrap_or_else(|| texte_simple(champ, max));
    }
    let nom_de_fichier = voix::slug(&recue.nom);
    if nom_de_fichier.is_empty() {
        return Err(ErreurTicket::NomIllisible);
    }
    let categorie = reponse(corps, "Catégorie")
        .and_then(Categorie::depuis_nom)
        .unwrap_or(Categorie::Classiques);
    Ok(Proposition {
        nom_de_fichier,
        fiche: Fiche::de(&recue, categorie),
    })
}

fn code(corps: &str) -> Result<&str, ErreurTicket> {
    corps
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .find(|mot| mot.starts_with("RVX2-") || mot.starts_with("RVX1-"))
        .ok_or(ErreurTicket::AucunCode)
}

/// Lit une réponse dans le corps d'un ticket : GitHub écrit « ### Titre » puis la réponse.
fn reponse<'a>(corps: &'a str, titre: &str) -> Option<&'a str> {
    corps
        .lines()
        .map(str::trim)
        .skip_while(|ligne| ligne.strip_prefix("### ") != Some(titre))
        .skip(1)
        .find(|ligne| !ligne.is_empty())
        .filter(|ligne| *ligne != SANS_REPONSE && !ligne.starts_with("###"))
}

fn contient_un_lien(texte: &str) -> bool {
    let texte = texte.to_lowercase();
    texte.contains("://") || texte.contains("www.")
}

/// Garde les lettres, les chiffres et la ponctuation courante. Le reste devient une espace : ces
/// textes finissent dans un commentaire GitHub, où `@nom` prévient quelqu'un, où `#12` cite un
/// ticket et où `<`, `[` ou un accent grave changent la mise en page.
fn texte_simple(texte: &str, max: usize) -> String {
    let simple: String = texte
        .chars()
        .map(|c| {
            let accent = ('\u{300}'..='\u{36f}').contains(&c);
            if c.is_alphanumeric() || accent || "'’-,.!?…:;()+%«»°".contains(c) {
                c
            } else {
                ' '
            }
        })
        .collect();
    let mots: Vec<&str> = simple.split_whitespace().collect();
    voix::ligne(&mots.join(" "), max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voix_livree(id: &str) -> voix::Voix {
        voix::livrees().into_iter().find(|v| v.id == id).unwrap()
    }

    fn ticket(code: &str) -> String {
        format!(
            "### Nom de la voix\n\nOgre des caves\n\n### Catégorie\n\nCréatures\n\n### Description\n\nIl a faim\n\n### Ton pseudo\n\n_No response_\n\n### Code de la voix\n\n```text\n{code}\n```\n"
        )
    }

    fn bon_ticket() -> String {
        ticket(&voix::vers_code(&voix_livree("troll")))
    }

    #[test]
    fn un_ticket_devient_une_voix() {
        let troll = voix_livree("troll");
        let recue = recevoir(&bon_ticket(), "quelquun").unwrap();
        assert_eq!(recue.nom_de_fichier, "ogre-des-caves");
        assert_eq!(recue.fiche.nom, "Ogre des caves");
        assert_eq!(recue.fiche.description, "Il a faim");
        assert_eq!(recue.fiche.categorie, Categorie::Creatures);
        assert_eq!(recue.fiche.auteur, "quelquun");
        assert_eq!(recue.fiche.defauts(), [""; 0]);
        assert_eq!(
            recue.fiche.vers_voix("x").unwrap().recette.lignes(),
            troll.recette.lignes()
        );
    }

    #[test]
    fn un_ticket_venu_de_windows_se_lit_aussi() {
        let windows = bon_ticket().replace('\n', "\r\n");
        assert_eq!(
            recevoir(&windows, "quelquun"),
            recevoir(&bon_ticket(), "quelquun")
        );
    }

    #[test]
    fn les_champs_vides_ont_une_valeur() {
        let ticket = bon_ticket()
            .replace("Créatures", "Catégorie inventée")
            .replace("Il a faim", SANS_REPONSE)
            .replace("Ogre des caves\n", "");
        let fiche = recevoir(&ticket, "quelquun").unwrap().fiche;
        let troll = voix_livree("troll");
        assert_eq!(fiche.categorie, Categorie::Classiques);
        assert_eq!(
            (fiche.nom, fiche.description),
            (troll.nom, troll.description)
        );
    }

    #[test]
    fn un_ticket_sans_voix_est_refuse() {
        for (corps, erreur) in [
            (String::new(), ErreurTicket::AucunCode),
            (ticket("rien"), ErreurTicket::AucunCode),
            (ticket("RVX2-AAAA"), ErreurTicket::CodeIllisible),
            (
                ticket(&voix::vers_code(&voix::Voix::default())),
                ErreurTicket::AucunEffet,
            ),
            (
                bon_ticket().replace("Ogre des caves", "Привет"),
                ErreurTicket::NomIllisible,
            ),
            (
                bon_ticket().replace("Il a faim", "viens sur HTTPS://exemple.fr"),
                ErreurTicket::Lien,
            ),
            (
                bon_ticket() + &"a".repeat(TICKET_MAX),
                ErreurTicket::TropLong,
            ),
        ] {
            assert_eq!(recevoir(&corps, "a"), Err(erreur));
        }
    }

    #[test]
    fn un_texte_piege_ne_casse_ni_fichier_ni_commentaire() {
        for piege in [
            "../../../$(rm -rf)`",
            "``` @everyone <img src=x onerror=1>",
            "[clic](javascript:alert) #12 | a | b",
            "a\u{202e}b\u{200b}c\u{2028}### Titre",
            "%0A::set-output name=x::y",
            "CON",
        ] {
            let ticket = bon_ticket()
                .replace("Ogre des caves", piege)
                .replace("Il a faim", piege)
                .replace(SANS_REPONSE, piege);
            let recue = recevoir(&ticket, "a").unwrap();
            assert!(
                recue
                    .nom_de_fichier
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-'),
                "{recue:?}"
            );
            assert_ne!(recue.nom_de_fichier, "con");
            let fiche = &recue.fiche;
            for texte in [&fiche.nom, &fiche.description, &fiche.auteur] {
                assert!(
                    !texte.contains([
                        '`', '@', '<', '>', '[', ']', '#', '|', '$', '/', '\n', '\u{202e}'
                    ]),
                    "{texte:?}"
                );
            }
            assert_eq!(fiche.defauts(), [""; 0], "{fiche:?}");
        }
    }

    #[test]
    fn le_compte_est_nettoye_comme_le_reste() {
        let fiche = recevoir(&bon_ticket(), "robot[bot]\n@moi").unwrap().fiche;
        assert_eq!(fiche.auteur, "robot bot moi");
        let sans_lettre = bon_ticket().replace(SANS_REPONSE, "@@@");
        assert_eq!(
            recevoir(&sans_lettre, "quelquun").unwrap().fiche.auteur,
            "quelquun"
        );
    }
}
