//! Couleurs, polices et style de l'appli : nuit et or.
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    vec2,
};
use runavox_moteur::{sons::Rayon, voix::Categorie};
use std::sync::Arc;

pub const NUIT: Color32 = Color32::from_rgb(0x0c, 0x0e, 0x14);
pub const PANNEAU: Color32 = Color32::from_rgb(0x13, 0x16, 0x1f);
/// Fond du panneau de droite.
pub const FICHE: Color32 = Color32::from_rgb(0x10, 0x12, 0x1a);
/// Fond de la toile du Labo, et ses points.
pub const TOILE: Color32 = Color32::from_rgb(0x10, 0x13, 0x1b);
pub const POINTILLE: Color32 = Color32::from_rgb(0x23, 0x28, 0x35);
pub const CARTE: Color32 = Color32::from_rgb(0x1a, 0x1e, 0x29);
pub const CARTE_CLAIRE: Color32 = Color32::from_rgb(0x24, 0x29, 0x37);
pub const SURVOL: Color32 = Color32::from_rgb(0x31, 0x38, 0x4a);
pub const PRESSE: Color32 = Color32::from_rgb(0x3a, 0x42, 0x57);
pub const TRAIT: Color32 = Color32::from_rgb(0x2c, 0x31, 0x3f);
pub const OR: Color32 = Color32::from_rgb(0xd8, 0xb2, 0x6a);
pub const OR_CLAIR: Color32 = Color32::from_rgb(0xe8, 0xc6, 0x82);
pub const PARCHEMIN: Color32 = Color32::from_rgb(0xf0, 0xe6, 0xd0);
pub const GRIS: Color32 = Color32::from_rgb(0xa3, 0xa1, 0x9c);
pub const ARGENT: Color32 = Color32::from_rgb(0xb8, 0xb4, 0xaa);
pub const ROUGE: Color32 = Color32::from_rgb(0xe0, 0x7a, 0x6a);
pub const ROUGE_CLAIR: Color32 = Color32::from_rgb(0xee, 0x92, 0x84);
pub const VERT: Color32 = Color32::from_rgb(0x82, 0xc0, 0x94);
pub const BLEU: Color32 = Color32::from_rgb(0x8c, 0xb8, 0xe0);
pub const CUIVRE: Color32 = Color32::from_rgb(0xe3, 0x9a, 0x7c);
pub const VIOLET: Color32 = Color32::from_rgb(0xba, 0x98, 0xe0);
pub const TURQUOISE: Color32 = Color32::from_rgb(0x7f, 0xcb, 0xc4);
pub const ROSE: Color32 = Color32::from_rgb(0xe8, 0x9a, 0xb8);

pub fn couleur_categorie(categorie: Categorie) -> Color32 {
    match categorie {
        Categorie::Sorciers => OR,
        Categorie::Creatures => VERT,
        Categorie::Esprits => BLEU,
        Categorie::Narration => CUIVRE,
        Categorie::ObjetsEnchantes => VIOLET,
        Categorie::Classiques => ARGENT,
        Categorie::Communaute => TURQUOISE,
        Categorie::MesVoix => ROSE,
    }
}

pub fn couleur_rayon(rayon: Rayon) -> Color32 {
    match rayon {
        Rayon::Epouvante => ROUGE,
        Rayon::Rires => ROSE,
        Rayon::Creatures => VERT,
        Rayon::Magie => VIOLET,
        Rayon::Chateau => OR,
        Rayon::Combat => CUIVRE,
        Rayon::Tension => ARGENT,
        Rayon::Ambiances => BLEU,
    }
}

/// La même couleur, plus transparente.
pub fn voile(couleur: Color32, part: f32) -> Color32 {
    couleur.gamma_multiply(part)
}

pub fn titre(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Name("titre".into()))
}
pub fn gras(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Name("gras".into()))
}
pub fn texte(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Proportional)
}

pub fn installer(contexte: &egui::Context) {
    contexte.set_fonts(polices());
    contexte.set_theme(egui::Theme::Dark);
    contexte.global_style_mut(habiller);
}

fn polices() -> FontDefinitions {
    let mut polices = FontDefinitions::default();
    let secours = polices.families[&FontFamily::Proportional].clone();
    let livrees: [(&str, FontFamily, &'static [u8]); 3] = [
        (
            "corps",
            FontFamily::Proportional,
            include_bytes!("../../../../assets/polices/AlegreyaSans-Regular.ttf"),
        ),
        (
            "corps gras",
            FontFamily::Name("gras".into()),
            include_bytes!("../../../../assets/polices/AlegreyaSans-Bold.ttf"),
        ),
        (
            "cinzel",
            FontFamily::Name("titre".into()),
            include_bytes!("../../../../assets/polices/Cinzel.ttf"),
        ),
    ];
    for (nom, famille, octets) in livrees {
        polices
            .font_data
            .insert(nom.into(), Arc::new(FontData::from_static(octets)));
        let ordre = std::iter::once(nom.to_string()).chain(secours.clone());
        polices.families.insert(famille, ordre.collect());
    }
    polices
}

fn habiller(style: &mut egui::Style) {
    style.text_styles = [
        (TextStyle::Small, texte(13.5)),
        (TextStyle::Body, texte(16.0)),
        (TextStyle::Button, texte(16.0)),
        (TextStyle::Heading, titre(24.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    style.spacing.item_spacing = vec2(10.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    style.interaction.selectable_labels = false;
    let visuel = &mut style.visuals;
    visuel.override_text_color = Some(PARCHEMIN);
    visuel.panel_fill = NUIT;
    visuel.window_fill = PANNEAU;
    visuel.window_stroke = Stroke::new(1.0, TRAIT);
    visuel.extreme_bg_color = NUIT;
    visuel.selection.bg_fill = voile(OR, 0.35);
    visuel.selection.stroke = Stroke::new(1.0, OR);
    visuel.hyperlink_color = OR;
    for (etat, fond) in [
        (&mut visuel.widgets.inactive, CARTE_CLAIRE),
        (&mut visuel.widgets.hovered, SURVOL),
        (&mut visuel.widgets.active, PRESSE),
        (&mut visuel.widgets.open, CARTE_CLAIRE),
    ] {
        etat.bg_fill = fond;
        etat.weak_bg_fill = fond;
        etat.bg_stroke = Stroke::NONE;
        etat.corner_radius = CornerRadius::same(8);
        etat.expansion = 0.0;
    }
}
