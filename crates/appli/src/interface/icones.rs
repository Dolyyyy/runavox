//! Icônes SVG, dessinées une fois en blanc puis teintées à l'affichage.
use eframe::egui::{
    Color32, ColorImage, Painter, Rect, TextureFilter, TextureHandle, TextureOptions, pos2,
};
use resvg::{tiny_skia, usvg};
use std::{cell::RefCell, collections::HashMap};

mod fichiers {
    include!(concat!(env!("OUT_DIR"), "/icones.rs"));
}

macro_rules! icones {
    ($($nom:ident = $fichier:literal)*) => {
        $(pub const $nom: &str = $fichier;)*
        #[cfg(test)]
        const CITEES: &[&str] = &[$($fichier),*];
    };
}
// Les icônes de l'interface. Celles des voix, des effets et des bruitages viennent du moteur.
icones! {
    ANNULER = "anticlockwise-rotation"
    CHAUDRON = "cauldron"
    CORBEILLE = "trash-can"
    CURSEURS = "settings-knobs"
    DE = "perspective-dice-six-faces-random"
    ENREGISTRER = "save"
    ENGRENAGES = "gears"
    ETOILE = "star"
    FANTOME = "ghost"
    GROUPE = "three-friends"
    LOUPE = "magnifying-glass"
    MAGIE = "magic-swirl"
    MICRO = "microphone"
    NOTES = "musical-notes"
    ONDES = "sound-waves"
    OREILLE = "human-ear"
    PARTAGER = "share"
    REFAIRE = "clockwise-rotation"
    TELECHARGER = "cloud-download"
    VOIX = "sing"
}

/// Côté d'une icône en mémoire, en pixels.
const COTE: u32 = 128;

/// Les icônes déjà dessinées, gardées par la carte graphique.
#[derive(Default)]
pub struct Icones {
    textures: RefCell<HashMap<String, Option<TextureHandle>>>,
}

impl Icones {
    /// Peint une icône. Un nom inconnu ne dessine rien : une voix reçue peut citer n'importe quoi.
    pub fn peindre(&self, peintre: &Painter, nom: &str, cadre: Rect, couleur: Color32) {
        let mut textures = self.textures.borrow_mut();
        if !textures.contains_key(nom) {
            textures.insert(nom.into(), charger(peintre, nom));
        }
        if let Some(Some(texture)) = textures.get(nom) {
            let entiere = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            peintre.image(texture.id(), cadre, entiere, couleur);
        }
    }
}

fn charger(peintre: &Painter, nom: &str) -> Option<TextureHandle> {
    let pixels = dessiner(nom, COTE)?;
    let cote = COTE as usize;
    Some(peintre.ctx().load_texture(
        nom,
        ColorImage::from_rgba_unmultiplied([cote, cote], &pixels),
        TextureOptions {
            mipmap_mode: Some(TextureFilter::Linear),
            ..TextureOptions::LINEAR
        },
    ))
}

/// Dessine une icône en blanc sur fond transparent, en RGBA.
fn dessiner(nom: &str, cote: u32) -> Option<Vec<u8>> {
    let source = std::str::from_utf8(fichiers::svg(nom)?).ok()?;
    // Les icônes de game-icons.net ont un carré de fond, qu'on enlève.
    let source = source.replacen("<path d=\"M0 0h512v512H0z\"/>", "", 1);
    let options = usvg::Options::default();
    let arbre = usvg::Tree::from_str(&source, &options, &Default::default()).ok()?;
    let mut image = tiny_skia::Pixmap::new(cote, cote)?;
    let echelle = cote as f32 / arbre.size().width();
    resvg::render(
        &arbre,
        tiny_skia::Transform::from_scale(echelle, echelle),
        &mut image.as_mut(),
    );
    let blanc = image
        .data()
        .chunks(4)
        .flat_map(|pixel| [255, 255, 255, pixel[3]]);
    Some(blanc.collect())
}

/// Encode une image RGBA en PNG.
pub fn png(rgba: &[u8], largeur: u32, hauteur: u32) -> Option<Vec<u8>> {
    let mut image = tiny_skia::Pixmap::new(largeur, hauteur)?;
    for (vers, depuis) in image.pixels_mut().iter_mut().zip(rgba.chunks(4)) {
        let [r, v, b, a] = [depuis[0], depuis[1], depuis[2], depuis[3]];
        *vers = tiny_skia::ColorU8::from_rgba(r, v, b, a).premultiply();
    }
    image.encode_png().ok()
}

/// Icône de l'appli : fantôme doré sur médaillon sombre, en RGBA.
pub fn icone_appli(cote: u32) -> Vec<u8> {
    const FOND: [f32; 3] = [20.0, 23.0, 34.0];
    const DORE: [f32; 3] = [216.0, 178.0, 106.0];
    // Place du fantôme et bord intérieur de l'anneau, en part du rayon.
    const FANTOME: f32 = 0.72;
    const ANNEAU: f32 = 0.90;
    let fantome = dessiner(self::FANTOME, cote).unwrap_or_default();
    let rayon = cote as f32 / 2.0;
    let opacite = |x: f32, y: f32| {
        if x.abs() >= rayon * FANTOME || y.abs() >= rayon * FANTOME {
            return 0.0;
        }
        let place = |v: f32| ((v / FANTOME + rayon) as u32).min(cote - 1);
        let indice = (place(y) * cote + place(x)) * 4 + 3;
        f32::from(fantome.get(indice as usize).copied().unwrap_or(0)) / 255.0
    };
    (0..cote * cote)
        .flat_map(|i| {
            let x = (i % cote) as f32 + 0.5 - rayon;
            let y = (i / cote) as f32 + 0.5 - rayon;
            let distance = x.hypot(y);
            let dorure = if distance > rayon * ANNEAU {
                1.0
            } else {
                opacite(x, y)
            };
            let teinte = |k: usize| (FOND[k] + (DORE[k] - FOND[k]) * dorure) as u8;
            let bord = (rayon - distance).clamp(0.0, 1.0);
            [teinte(0), teinte(1), teinte(2), (bord * 255.0) as u8]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use runavox_moteur::{
        noeuds::{FAMILLES, MODELES},
        sons, voix,
    };

    #[test]
    fn toutes_les_icones_citees_existent() {
        let voix = voix::livrees();
        let toutes = CITEES
            .iter()
            .copied()
            .chain(FAMILLES.iter().map(|famille| famille.icone()))
            .chain(MODELES.iter().map(|modele| modele.icone))
            .chain(sons::LIVRES.iter().map(|bruit| bruit.icone))
            .chain(voix.iter().map(|voix| voix.icone.as_str()));
        for nom in toutes {
            let pixels = dessiner(nom, 32).unwrap_or_else(|| panic!("icône absente : {nom}"));
            assert!(pixels.chunks(4).any(|p| p[3] > 128), "icône vide : {nom}");
        }
    }

    #[test]
    fn une_icone_inconnue_ne_dessine_rien() {
        assert!(dessiner("n-existe-pas", 32).is_none());
    }

    #[test]
    fn l_icone_de_l_appli_est_un_disque() {
        let pixels = icone_appli(64);
        assert_eq!(pixels.len(), 64 * 64 * 4);
        assert_eq!(pixels[3], 0, "le coin est transparent");
        assert_eq!(pixels[(32 * 64 + 32) * 4 + 3], 255, "le centre est plein");
        assert!(png(&pixels, 64, 64).is_some());
    }
}
