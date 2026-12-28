//! Les textes venus d'ailleurs : noms, descriptions, noms de fichiers.

/// Longueurs maximales, en caractères.
pub const NOM_MAX: usize = 32;
pub const DESCRIPTION_MAX: usize = 90;
/// Longueur d'un nom de fichier, sans l'extension.
const SLUG_MAX: usize = 40;

/// Noms que Windows réserve. Un fichier `con.json` dans le dépôt empêcherait de le télécharger.
const RESERVES: [&str; 22] = [
    "aux", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "con", "lpt1",
    "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9", "nul", "prn",
];

/// Une ligne de texte propre : sans caractère de contrôle ni caractère invisible, coupée à `max`.
#[must_use]
pub fn ligne(texte: &str, max: usize) -> String {
    let propre: String = texte.chars().filter(|c| !invisible(*c)).collect();
    let coupe: String = propre.trim().chars().take(max).collect();
    coupe.trim_end().to_owned()
}

/// Caractères qui ne se voient pas. Certains retournent le sens de lecture : ils servent à faire
/// passer un nom pour un autre.
fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(c,
            '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{feff}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{e0000}'..='\u{e007f}')
}

/// Nom simplifié, sûr comme nom de fichier partout. Vide si le texte n'a ni lettre latine ni
/// chiffre.
#[must_use]
pub fn slug(texte: &str) -> String {
    let mut slug = String::new();
    for c in texte.chars().flat_map(char::to_lowercase) {
        let simple = sans_accent(c);
        if !simple.is_empty() {
            slug.push_str(simple);
        } else if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !accent_seul(c) && !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.truncate(SLUG_MAX);
    let mut slug = slug.trim_end_matches('-').to_owned();
    if RESERVES.contains(&slug.as_str()) {
        slug.push_str("-voix");
    }
    slug
}

/// Lettre sans son accent, ou rien si elle n'en a pas.
fn sans_accent(c: char) -> &'static str {
    match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' => "a",
        'ç' => "c",
        'é' | 'è' | 'ê' | 'ë' => "e",
        'î' | 'ï' | 'í' => "i",
        'ñ' => "n",
        'ô' | 'ö' | 'ó' | 'õ' => "o",
        'û' | 'ù' | 'ü' | 'ú' => "u",
        'ÿ' => "y",
        'œ' => "oe",
        'æ' => "ae",
        _ => "",
    }
}

/// Un accent écrit à part de sa lettre, comme le font les Mac.
fn accent_seul(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_slug_est_toujours_un_nom_de_fichier_sur() {
        for (texte, attendu) in [
            ("Vieux chapeau", "vieux-chapeau"),
            ("  L'Élève n° 2 !", "l-eleve-n-2"),
            ("Cœur de chêne", "coeur-de-chene"),
            ("e\u{301}le\u{300}ve", "eleve"),
            ("../../etc/passwd", "etc-passwd"),
            ("C:\\Windows\\nul", "c-windows-nul"),
            ("NUL", "nul-voix"),
            ("con", "con-voix"),
            ("Привет", ""),
            ("---", ""),
            ("", ""),
        ] {
            assert_eq!(slug(texte), attendu, "{texte:?}");
        }
    }

    #[test]
    fn un_slug_ne_change_plus_quand_on_le_refait() {
        for texte in ["con", "Éa".repeat(60).as_str(), &"a-".repeat(60), "ß ŝ İ"] {
            let fait = slug(texte);
            assert!(fait.len() <= SLUG_MAX, "{fait}");
            assert_eq!(slug(&fait), fait);
            assert!(
                fait.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            );
        }
    }

    #[test]
    fn une_ligne_perd_ce_qui_ne_se_voit_pas() {
        assert_eq!(
            ligne(" Troll\n\u{202e}des\u{200b}\0 bois ", 32),
            "Trolldes bois"
        );
        assert_eq!(ligne("abc def", 4), "abc");
        assert_eq!(ligne(&"é".repeat(99), NOM_MAX).chars().count(), NOM_MAX);
    }
}
