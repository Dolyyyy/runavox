//! L'emblème de Runavox, un fantôme doré sur médaillon sombre : la fenêtre, l'exe et le README.
use super::icones::{self, dessiner, png};

const FOND: [f32; 3] = [20.0, 23.0, 34.0];
const DORE: [f32; 3] = [216.0, 178.0, 106.0];
/// Place du fantôme et bord intérieur de l'anneau, en part du rayon.
const FANTOME: f32 = 0.72;
const ANNEAU: f32 = 0.90;
/// Points calculés par pixel, en largeur : c'est ce qui lisse les bords.
const FINESSE: u32 = 4;

/// Tailles que Windows cherche dans l'icône d'un exe.
const TAILLES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
const COTE_DU_LOGO: u32 = 512;

/// L'emblème en RGBA, bords lissés.
pub fn icone_appli(cote: u32) -> Vec<u8> {
    let grand = cote * FINESSE;
    let points = calculer(grand);
    (0..cote * cote)
        .flat_map(|i| {
            let (colonne, ligne) = (i % cote * FINESSE, i / cote * FINESSE);
            let voisins = (0..FINESSE * FINESSE).map(|j| {
                let (x, y) = (colonne + j % FINESSE, ligne + j / FINESSE);
                points[(y * grand + x) as usize]
            });
            fondre(voisins)
        })
        .collect()
}

/// De chaque point, sa part d'or, ou rien hors du médaillon.
fn calculer(cote: u32) -> Vec<Option<f32>> {
    let rayon = cote as f32 / 2.0;
    let petit = (cote as f32 * FANTOME) as u32;
    let marge = (cote - petit) / 2;
    let fantome = dessiner(icones::FANTOME, petit).unwrap_or_default();
    let opacite = |x: u32, y: u32| {
        let (Some(x), Some(y)) = (x.checked_sub(marge), y.checked_sub(marge)) else {
            return 0.0;
        };
        if x >= petit || y >= petit {
            return 0.0;
        }
        let indice = ((y * petit + x) * 4 + 3) as usize;
        f32::from(fantome.get(indice).copied().unwrap_or(0)) / 255.0
    };
    (0..cote * cote)
        .map(|i| {
            let (x, y) = (i % cote, i / cote);
            let distance = (x as f32 + 0.5 - rayon).hypot(y as f32 + 0.5 - rayon);
            if distance > rayon {
                None
            } else if distance > rayon * ANNEAU {
                Some(1.0)
            } else {
                Some(opacite(x, y))
            }
        })
        .collect()
}

/// Moyenne de quelques points, en un pixel RGBA.
fn fondre(points: impl Iterator<Item = Option<f32>>) -> [u8; 4] {
    let (mut pleins, mut or) = (0.0_f32, 0.0);
    for part in points.flatten() {
        pleins += 1.0;
        or += part;
    }
    let part = or / pleins.max(1.0);
    let teinte = |k: usize| (FOND[k] + (DORE[k] - FOND[k]) * part).round() as u8;
    let opacite = pleins / (FINESSE * FINESSE) as f32;
    [teinte(0), teinte(1), teinte(2), (opacite * 255.0) as u8]
}

/// Le logo du README, en PNG.
pub fn logo() -> Option<Vec<u8>> {
    png(&icone_appli(COTE_DU_LOGO), COTE_DU_LOGO, COTE_DU_LOGO)
}

/// Le fichier `.ico` de l'exe : un en-tête, une fiche par taille, puis les images.
pub fn ico() -> Option<Vec<u8>> {
    const ENTETE: usize = 6;
    const FICHE: usize = 16;
    let images = TAILLES.map(image).into_iter().collect::<Option<Vec<_>>>()?;
    let mut fichier = vec![0, 0, 1, 0, TAILLES.len() as u8, 0];
    let mut debut = ENTETE + FICHE * images.len();
    for (cote, image) in TAILLES.into_iter().zip(&images) {
        // 256 s'écrit 0. Puis 1 plan, 32 bits par pixel.
        let cote = cote as u8;
        fichier.extend([cote, cote, 0, 0, 1, 0, 32, 0]);
        fichier.extend((image.len() as u32).to_le_bytes());
        fichier.extend((debut as u32).to_le_bytes());
        debut += image.len();
    }
    fichier.extend(images.into_iter().flatten());
    Some(fichier)
}

/// Windows lit la plus grande taille en PNG, et les autres partout en bitmap.
fn image(cote: u32) -> Option<Vec<u8>> {
    let pixels = icone_appli(cote);
    if cote >= 256 {
        png(&pixels, cote, cote)
    } else {
        Some(bitmap(&pixels, cote))
    }
}

/// Bitmap d'icône : lignes de bas en haut, en BGRA, puis un masque vide car l'opacité suffit.
fn bitmap(rgba: &[u8], cote: u32) -> Vec<u8> {
    const TAILLE_ENTETE: u32 = 40;
    let mut image = Vec::new();
    // La hauteur annoncée compte l'image et son masque.
    for valeur in [TAILLE_ENTETE, cote, cote * 2] {
        image.extend(valeur.to_le_bytes());
    }
    image.extend([1, 0, 32, 0]);
    image.extend([0; 24]);
    for ligne in rgba.chunks((cote * 4) as usize).rev() {
        image.extend(ligne.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
    }
    let masque = cote.div_ceil(32) * 4 * cote;
    image.resize(image.len() + masque as usize, 0);
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_embleme_est_un_disque_aux_bords_lisses() {
        let pixels = icone_appli(64);
        assert_eq!(pixels.len(), 64 * 64 * 4);
        assert_eq!(pixels[3], 0, "le coin est transparent");
        assert_eq!(pixels[(32 * 64 + 32) * 4 + 3], 255, "le centre est plein");
        let lisses = pixels.chunks(4).filter(|p| (1..255).contains(&p[3]));
        assert!(lisses.count() > 60);
    }

    #[test]
    fn l_ico_range_ses_tailles_sans_trou() {
        let ico = ico().unwrap();
        let nombre = |place: usize| {
            let octets = ico[place..place + 4].try_into().unwrap();
            u32::from_le_bytes(octets) as usize
        };
        let mut attendu = 6 + 16 * TAILLES.len();
        for (i, cote) in TAILLES.into_iter().enumerate() {
            let fiche = 6 + 16 * i;
            assert_eq!(ico[fiche], cote as u8);
            assert_eq!(nombre(fiche + 12), attendu);
            attendu += nombre(fiche + 8);
        }
        assert_eq!(attendu, ico.len());
        let (seize, grande) = (nombre(6 + 12), nombre(6 + 16 * 6 + 12));
        assert_eq!(nombre(seize), 40, "bitmap");
        assert_eq!(&ico[grande..grande + 4], b"\x89PNG");
    }
}
