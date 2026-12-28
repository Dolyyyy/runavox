//! Tickets GitHub par lesquels la communauté propose ses voix.
use crate::voix;

/// Lit une valeur dans le corps d'un ticket : GitHub écrit « ### Titre » puis la réponse.
fn reponse(corps: &str, titre: &str) -> String {
    let mut l = corps
        .lines()
        .skip_while(|l| l.trim() != format!("### {titre}"))
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.is_empty());
    l.next()
        .filter(|x| *x != "_No response_" && !x.starts_with("###"))
        .unwrap_or("")
        .into()
}

/// Transforme un ticket accepté en fichier de voix. Le contenu du ticket n'est jamais exécuté :
/// il passe par les mêmes contrôles qu'un code collé dans l'appli.
pub fn recevoir(corps: &str, compte: &str) -> Result<(String, voix::Fiche), String> {
    let code = corps
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .find(|m| m.starts_with("RVX2-") || m.starts_with("RVX1-"))
        .ok_or("aucun code de voix dans ce ticket")?;
    let mut v = voix::depuis_code(code).ok_or("code de voix illisible")?;
    // Sans pseudo, c'est le compte GitHub du ticket : l'auteur écrit dans le code ne fait pas foi.
    v.auteur = compte.into();
    for (titre, champ) in [
        ("Nom de la voix", &mut v.nom),
        ("Description", &mut v.description),
        ("Ton pseudo", &mut v.auteur),
    ] {
        let x = reponse(corps, titre);
        if !x.is_empty() {
            *champ = x
        }
    }
    let v = voix::nettoyer(v);
    if v.recette.noeuds.is_empty() {
        return Err("cette voix n'a aucun effet".into());
    }
    let cat = reponse(corps, "Catégorie");
    let cat = if voix::CATEGORIES.contains(&cat.as_str()) {
        cat
    } else {
        "Classiques".into()
    };
    let id = voix::slug(&v.nom);
    if id.is_empty() {
        return Err("le nom doit contenir des lettres".into());
    }
    Ok((id, voix::Fiche::de(&v, &cat)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(code: &str) -> String {
        format!(
            "### Nom de la voix\n\nOgre des caves\n\n### Catégorie\n\nCréatures\n\n### Description\n\nIl a faim\n\n### Ton pseudo\n\n_No response_\n\n### Code de la voix\n\n```text\n{code}\n```\n"
        )
    }

    #[test]
    fn un_ticket_devient_une_voix() {
        let v = voix::livrees()
            .into_iter()
            .find(|v| v.id == "troll")
            .unwrap();
        let (id, f) = recevoir(&ticket(&voix::vers_code(&v)), "quelquun").unwrap();
        assert_eq!(
            (
                id.as_str(),
                f.nom.as_str(),
                f.categorie.as_str(),
                f.auteur.as_str()
            ),
            ("ogre-des-caves", "Ogre des caves", "Créatures", "quelquun")
        );
        assert_eq!(
            f.vers_voix("x").unwrap().recette.lignes(),
            v.recette.lignes()
        );
    }

    #[test]
    fn un_ticket_pieges_est_refuse_ou_nettoye() {
        assert!(recevoir("### Code de la voix\n\nrien", "a").is_err());
        assert!(recevoir(&ticket("RVX2-AAAA"), "a").is_err());
        let v = voix::livrees().remove(0);
        let t = ticket(&voix::vers_code(&v)).replace("Ogre des caves", "../../../$(rm -rf)`");
        let (id, _) = recevoir(&t, "a").unwrap();
        assert!(
            id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "{id}"
        );
    }
}
