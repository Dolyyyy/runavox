//! L'interface.
use crate::{
    cable::Pose,
    coeur::Ordre,
    communaute,
    etat::{Action, Etat},
    maj::{self, Etape},
    phrase::Etape as Phrase,
    sons,
    voix::{self, CATEGORIES, COMMUNAUTE, MES_VOIX, Voix},
};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Id, Layout, Margin,
    Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2, pos2, vec2,
};
use std::{
    collections::HashMap,
    sync::{Arc, atomic::Ordering::Relaxed},
    time::Duration,
};

#[path = "labo.rs"]
mod labo;
mod icones {
    include!(concat!(env!("OUT_DIR"), "/icones.rs"));
}

const NUIT: Color32 = Color32::from_rgb(0x0c, 0x0e, 0x14);
const PANNEAU: Color32 = Color32::from_rgb(0x13, 0x16, 0x1f);
const CARTE: Color32 = Color32::from_rgb(0x1a, 0x1e, 0x29);
const CARTE2: Color32 = Color32::from_rgb(0x24, 0x29, 0x37);
const TRAIT: Color32 = Color32::from_rgb(0x2c, 0x31, 0x3f);
const OR: Color32 = Color32::from_rgb(0xd8, 0xb2, 0x6a);
const PARCHEMIN: Color32 = Color32::from_rgb(0xf0, 0xe6, 0xd0);
const GRIS: Color32 = Color32::from_rgb(0xa3, 0xa1, 0x9c);
const ROUGE: Color32 = Color32::from_rgb(0xe0, 0x7a, 0x6a);
const VERT: Color32 = Color32::from_rgb(0x82, 0xc0, 0x94);

fn couleur(cat: &str) -> Color32 {
    match cat {
        "Sorciers" => OR,
        "Créatures" => VERT,
        "Esprits" => Color32::from_rgb(0x8c, 0xb8, 0xe0),
        "Narration" => Color32::from_rgb(0xe3, 0x9a, 0x7c),
        "Objets enchantés" => Color32::from_rgb(0xba, 0x98, 0xe0),
        "Communauté" => Color32::from_rgb(0x7f, 0xcb, 0xc4),
        "Classiques" => Color32::from_rgb(0xb8, 0xb4, 0xaa),
        _ => Color32::from_rgb(0xe8, 0x9a, 0xb8),
    }
}
fn titre(t: f32) -> FontId {
    FontId::new(t, FontFamily::Name("titre".into()))
}
fn gras(t: f32) -> FontId {
    FontId::new(t, FontFamily::Name("gras".into()))
}
fn texte(t: f32) -> FontId {
    FontId::new(t, FontFamily::Proportional)
}
fn voile(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a)
}

/// Dessine une icône SVG en blanc, à teinter à l'affichage.
pub fn dessiner(nom: &str, t: u32) -> Option<Vec<u8>> {
    let s = std::str::from_utf8(icones::svg(nom)?).ok()?.replacen(
        "<path d=\"M0 0h512v512H0z\"/>",
        "",
        1,
    );
    let arbre = resvg::usvg::Tree::from_str(&s, &Default::default(), &Default::default()).ok()?;
    let mut px = resvg::tiny_skia::Pixmap::new(t, t)?;
    let e = t as f32 / arbre.size().width();
    resvg::render(
        &arbre,
        resvg::tiny_skia::Transform::from_scale(e, e),
        &mut px.as_mut(),
    );
    Some(
        px.data()
            .chunks(4)
            .flat_map(|p| [255, 255, 255, p[3]])
            .collect(),
    )
}
pub fn png(rgba: &[u8], l: u32, h: u32) -> Option<Vec<u8>> {
    let mut p = resvg::tiny_skia::Pixmap::new(l, h)?;
    for (d, s) in p.pixels_mut().iter_mut().zip(rgba.chunks(4)) {
        *d = resvg::tiny_skia::ColorU8::from_rgba(s[0], s[1], s[2], s[3]).premultiply()
    }
    p.encode_png().ok()
}
/// Icône de l'appli : fantôme doré sur médaillon sombre.
pub fn icone_appli(t: u32) -> Vec<u8> {
    let i = dessiner("ghost", t).unwrap_or_default();
    let c = t as f32 / 2.0;
    (0..t * t)
        .flat_map(|k| {
            let (x, y) = ((k % t) as f32 + 0.5 - c, (k / t) as f32 + 0.5 - c);
            let d = (x * x + y * y).sqrt();
            let bord = (c - d).clamp(0.0, 1.0);
            let anneau = d > c * 0.90;
            let (u, v) = (
                ((x / 0.72 + c) as i32).clamp(0, t as i32 - 1),
                ((y / 0.72 + c) as i32).clamp(0, t as i32 - 1),
            );
            let a = if x.abs() < c * 0.72 && y.abs() < c * 0.72 {
                i[((v as u32 * t + u as u32) * 4 + 3) as usize] as f32 / 255.0
            } else {
                0.0
            };
            let a = if anneau { 1.0 } else { a };
            let m = |f: f32, o: f32| (f + (o - f) * a) as u8;
            [
                m(20.0, 216.0),
                m(23.0, 178.0),
                m(34.0, 106.0),
                (bord * 255.0) as u8,
            ]
        })
        .collect()
}

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Voix,
    Bruitages,
    Labo,
    Reglages,
}
enum Fenetre {
    Rien,
    Coller(String),
    Renommer(String, String),
    Supprimer(String, String, bool),
    Proposer(String, String, usize),
}

pub struct App {
    e: Arc<Etat>,
    page: Page,
    filtre: String,
    cherche: String,
    tex: HashMap<String, Option<TextureHandle>>,
    fen: Fenetre,
    niv: (f32, f32),
    labo: labo::Labo,
    bruits: String,
    #[cfg(not(windows))]
    prise: Option<Prise>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, e: Arc<Etat>) -> Self {
        let mut f = egui::FontDefinitions::default();
        let aj = |f: &mut egui::FontDefinitions, n: &str, d: &'static [u8]| {
            f.font_data
                .insert(n.into(), Arc::new(egui::FontData::from_static(d)));
        };
        aj(
            &mut f,
            "corps",
            include_bytes!("../../../assets/polices/AlegreyaSans-Regular.ttf"),
        );
        aj(
            &mut f,
            "corpsgras",
            include_bytes!("../../../assets/polices/AlegreyaSans-Bold.ttf"),
        );
        aj(
            &mut f,
            "cinzel",
            include_bytes!("../../../assets/polices/Cinzel.ttf"),
        );
        let sec = f.families[&FontFamily::Proportional].clone();
        let avec = |n: &str| {
            let mut v = vec![n.to_string()];
            v.extend(sec.clone());
            v
        };
        f.families
            .insert(FontFamily::Name("titre".into()), avec("cinzel"));
        f.families
            .insert(FontFamily::Name("gras".into()), avec("corpsgras"));
        f.families.insert(FontFamily::Proportional, avec("corps"));
        cc.egui_ctx.set_fonts(f);
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.global_style_mut(|s| {
            use egui::TextStyle::*;
            s.text_styles = [
                (Small, texte(13.5)),
                (Body, texte(16.0)),
                (Button, texte(16.0)),
                (Heading, titre(24.0)),
                (Monospace, FontId::monospace(13.0)),
            ]
            .into();
            s.spacing.item_spacing = vec2(10.0, 8.0);
            s.spacing.button_padding = vec2(12.0, 6.0);
            s.spacing.interact_size.y = 28.0;
            s.interaction.selectable_labels = false;
            let v = &mut s.visuals;
            v.override_text_color = Some(PARCHEMIN);
            v.panel_fill = NUIT;
            v.window_fill = PANNEAU;
            v.window_stroke = Stroke::new(1.0, TRAIT);
            v.extreme_bg_color = NUIT;
            v.selection.bg_fill = voile(OR, 0.35);
            v.selection.stroke = Stroke::new(1.0, OR);
            v.hyperlink_color = OR;
            for (w, c) in [
                (&mut v.widgets.inactive, CARTE2),
                (&mut v.widgets.hovered, Color32::from_rgb(0x31, 0x38, 0x4a)),
                (&mut v.widgets.active, Color32::from_rgb(0x3a, 0x42, 0x57)),
                (&mut v.widgets.open, CARTE2),
            ] {
                w.bg_fill = c;
                w.weak_bg_fill = c;
                w.bg_stroke = Stroke::NONE;
                w.corner_radius = CornerRadius::same(8);
                w.expansion = 0.0
            }
        });
        let _ = e.ctx.set(cc.egui_ctx.clone());
        Self {
            e,
            page: Page::Voix,
            filtre: "Toutes".into(),
            cherche: String::new(),
            tex: HashMap::new(),
            fen: Fenetre::Rien,
            niv: (0.0, 0.0),
            labo: Default::default(),
            bruits: "Tous".into(),
            #[cfg(not(windows))]
            prise: Prise::nouvelle(),
        }
    }

    fn icone(&mut self, ui: &Ui, nom: &str, r: Rect, c: Color32) {
        let p = ui.painter().clone();
        self.icone_p(ui, &p, nom, r, c)
    }
    fn icone_p(&mut self, ui: &Ui, p: &egui::Painter, nom: &str, r: Rect, c: Color32) {
        let t = self.tex.entry(nom.into()).or_insert_with(|| {
            dessiner(nom, 128).map(|d| {
                ui.ctx().load_texture(
                    nom,
                    egui::ColorImage::from_rgba_unmultiplied([128, 128], &d),
                    egui::TextureOptions {
                        mipmap_mode: Some(egui::TextureFilter::Linear),
                        ..egui::TextureOptions::LINEAR
                    },
                )
            })
        });
        if let Some(t) = t {
            p.image(
                t.id(),
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                c,
            );
        }
    }
    fn bouton(&mut self, ui: &mut Ui, ic: &str, t: &str, fort: bool) -> Response {
        let g = ui.painter().layout_no_wrap(t.into(), gras(15.0), PARCHEMIN);
        let l = g.size().x + if ic.is_empty() { 26.0 } else { 50.0 };
        let (r, re) = ui.allocate_exact_size(vec2(l, 34.0), Sense::click());
        let re = re.on_hover_cursor(egui::CursorIcon::PointingHand);
        let (f, c) = if fort {
            (
                if re.hovered() {
                    Color32::from_rgb(0xe8, 0xc6, 0x82)
                } else {
                    OR
                },
                NUIT,
            )
        } else {
            (
                if re.hovered() {
                    Color32::from_rgb(0x31, 0x38, 0x4a)
                } else {
                    CARTE2
                },
                PARCHEMIN,
            )
        };
        ui.painter().rect_filled(r, 9.0, f);
        let mut x = r.left() + 13.0;
        if !ic.is_empty() {
            self.icone(
                ui,
                ic,
                Rect::from_center_size(pos2(x + 9.0, r.center().y), Vec2::splat(18.0)),
                c,
            );
            x += 25.0
        }
        ui.painter().galley_with_override_text_color(
            pos2(x, r.center().y - g.size().y / 2.0),
            g,
            c,
        );
        re
    }
    /// Bouton de raccourci : un clic, puis la touche voulue.
    fn raccourci(&mut self, ui: &mut Ui, a: Action) {
        let att = self.e.capture.lock().is_ok_and(|c| c.as_ref() == Some(&a));
        let t = self.e.raccourci(&a);
        let s = if att {
            "Appuie sur une touche…".into()
        } else {
            t.map_or("Ajouter un raccourci".into(), |t| t.nom())
        };
        let r = ui.add(egui::Button::new(RichText::new(s).font(texte(14.5)).color(if att { NUIT } else if t.is_some() { OR } else { GRIS })).fill(if att { OR } else { CARTE2 })).on_hover_text("Clique, puis appuie sur la touche ou le bouton de souris. Échap ou Suppr pour l'enlever.");
        if r.clicked()
            && let Ok(mut c) = self.e.capture.lock()
        {
            *c = if att { None } else { Some(a) }
        }
    }

    fn rail(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        self.icone(
            ui,
            "ghost",
            Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), Vec2::splat(32.0)),
            OR,
        );
        ui.painter().text(
            pos2(r.left() + 45.0, r.center().y),
            Align2::LEFT_CENTER,
            "Runavox",
            titre(24.0),
            PARCHEMIN,
        );
        ui.add_space(16.0);
        for (p, n, i) in [
            (Page::Voix, "Voix", "sing"),
            (Page::Bruitages, "Bruitages", "musical-notes"),
            (Page::Labo, "Labo", "cauldron"),
            (Page::Reglages, "Réglages", "gears"),
        ] {
            let (r, re) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
            let re = re.on_hover_cursor(egui::CursorIcon::PointingHand);
            let ici = self.page == p;
            if ici || re.hovered() {
                ui.painter()
                    .rect_filled(r, 10.0, if ici { voile(OR, 0.16) } else { CARTE });
            }
            let c = if ici { OR } else { GRIS };
            self.icone(
                ui,
                i,
                Rect::from_center_size(pos2(r.left() + 24.0, r.center().y), Vec2::splat(22.0)),
                c,
            );
            ui.painter().text(
                pos2(r.left() + 46.0, r.center().y),
                Align2::LEFT_CENTER,
                n,
                gras(17.0),
                if ici { OR } else { PARCHEMIN },
            );
            if re.clicked() {
                self.page = p
            }
        }
        egui::Panel::bottom("statut")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new())
            .show(ui, |ui| {
                self.annonce(ui);
                let a = self.e.lire(&self.e.audio);
                let (c, t, s) = if !a.marche {
                    (
                        ROUGE,
                        "Son arrêté",
                        a.erreur.clone().unwrap_or("Ouverture du micro…".into()),
                    )
                } else if !a.cable {
                    (
                        OR,
                        "Micro virtuel absent",
                        "Le jeu ne t'entend pas encore transformé.".into(),
                    )
                } else {
                    (
                        VERT,
                        "Prêt",
                        "Dans le jeu, choisis le micro « CABLE Output ».".into(),
                    )
                };
                Frame::new()
                    .fill(CARTE)
                    .corner_radius(10)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.horizontal(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                                ui.painter().circle_filled(r.center(), 5.0, c);
                                ui.label(RichText::new(t).font(gras(15.0)))
                            });
                            ui.label(RichText::new(s).font(texte(14.0)).color(GRIS))
                        })
                    });
            });
    }

    /// Nouvelle version sortie pendant qu'on s'en sert : on propose, on n'impose pas.
    fn annonce(&mut self, ui: &mut Ui) {
        let m = self.e.lire(&self.e.maj);
        if matches!(m, Etape::Rien) {
            return;
        }
        let e = self.e.clone();
        Frame::new()
            .fill(voile(OR, 0.14))
            .stroke(Stroke::new(1.0, voile(OR, 0.5)))
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| match m {
                    Etape::Disponible(a) => {
                        ui.label(
                            RichText::new(format!("Version {} disponible", a.version))
                                .font(gras(15.0)),
                        );
                        ui.label(
                            RichText::new("Runavox se ferme et se rouvre, tes voix restent.")
                                .font(texte(14.0))
                                .color(GRIS),
                        );
                        ui.horizontal(|ui| {
                            if self.bouton(ui, "", "Installer", true).clicked() {
                                e.lancer_maj(a)
                            }
                            if ui.link("Plus tard").clicked()
                                && let Ok(mut m) = e.maj.lock()
                            {
                                *m = Etape::Rien
                            }
                        });
                    }
                    Etape::Telecharge(v, p) => {
                        ui.label(RichText::new(format!("Mise à jour {v}")).font(gras(15.0)));
                        ui.add(
                            egui::ProgressBar::new(p as f32 / 100.0)
                                .fill(OR)
                                .desired_height(6.0),
                        );
                    }
                    Etape::Echec(s) => {
                        ui.label(RichText::new("Mise à jour impossible").font(gras(15.0)));
                        ui.label(RichText::new(s).font(texte(14.0)).color(GRIS));
                        ui.hyperlink_to(
                            "La télécharger à la main",
                            format!("{}/releases/latest", maj::DEPOT),
                        );
                    }
                    Etape::Rien => {}
                })
            });
        ui.add_space(8.0);
    }

    /// Enregistrer une phrase une fois, puis l'entendre dans toutes les voix.
    fn phrase(&mut self, ui: &mut egui::Ui) {
        let etape = self.e.etape_phrase();
        let n = self.e.partage.phrase_position.load(Relaxed) as f32 / 48000.0;
        let prete = self.e.lire(&self.e.phrase).is_some();
        let (texte, aide) = match etape {
            Phrase::Enregistre => (format!("J'écoute… {n:.0} s"), "Clique quand tu as fini"),
            Phrase::Joue => ("Arrêter".into(), "Coupe la phrase témoin"),
            Phrase::Repos if prete => (
                "Rejouer ma phrase".into(),
                "Clique sur une voix : elle dira ta phrase, dans ton casque seulement",
            ),
            Phrase::Repos => (
                "Enregistrer une phrase".into(),
                "Dis-la une fois, puis écoute-la dans toutes les voix",
            ),
        };
        if self
            .bouton(ui, "sound-waves", &texte, etape == Phrase::Enregistre)
            .on_hover_text(aide)
            .clicked()
        {
            match etape {
                Phrase::Enregistre => self.e.ordre(Ordre::FinEnregistrer),
                Phrase::Joue => self.e.ordre(Ordre::CouperPhrase),
                Phrase::Repos if prete => self.e.jouer_phrase(),
                Phrase::Repos => self.e.enregistrer_phrase(),
            }
        }
        if prete
            && etape == Phrase::Repos
            && self
                .bouton(ui, "microphone", "", false)
                .on_hover_text("Enregistrer une autre phrase")
                .clicked()
        {
            self.e.enregistrer_phrase()
        }
    }
    fn interrupteur(
        &mut self,
        ui: &mut Ui,
        on: bool,
        ic: &str,
        t: &str,
        c: Color32,
        aide: &str,
    ) -> bool {
        let g = ui.painter().layout_no_wrap(t.into(), gras(15.5), PARCHEMIN);
        let (r, re) = ui.allocate_exact_size(vec2(g.size().x + 98.0, 42.0), Sense::click());
        let re = re
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(aide);
        ui.painter().rect_filled(
            r,
            12.0,
            if on {
                voile(c, 0.18)
            } else if re.hovered() {
                CARTE2
            } else {
                CARTE
            },
        );
        self.icone(
            ui,
            ic,
            Rect::from_center_size(pos2(r.left() + 22.0, r.center().y), Vec2::splat(22.0)),
            if on { c } else { GRIS },
        );
        ui.painter().galley(
            pos2(r.left() + 41.0, r.center().y - g.size().y / 2.0),
            g,
            PARCHEMIN,
        );
        let k = ui.ctx().animate_bool(re.id, on);
        let b = Rect::from_center_size(pos2(r.right() - 28.0, r.center().y), vec2(34.0, 18.0));
        ui.painter().rect_filled(b, 9.0, if on { c } else { TRAIT });
        ui.painter().circle_filled(
            pos2(b.left() + 9.0 + 16.0 * k, b.center().y),
            6.5,
            if on { NUIT } else { GRIS },
        );
        re.clicked()
    }
    fn barre(&mut self, ui: &mut Ui) {
        let p = self.e.partage.clone();
        self.niv.0 = p.niv_e().max(self.niv.0 * 0.88);
        self.niv.1 = p.niv_s().max(self.niv.1 * 0.88);
        ui.horizontal_centered(|ui| {
            let (actif, ecoute) = {
                let r = self.e.r();
                (r.actif, r.ecoute)
            };
            let muet = p.muet.load(Relaxed);
            if self.interrupteur(
                ui,
                actif,
                "magic-swirl",
                "Transformer ma voix",
                OR,
                "Coupé, le jeu entend ta vraie voix",
            ) {
                self.e.faire(&Action::Transformer, true)
            }
            if self.interrupteur(
                ui,
                ecoute,
                "human-ear",
                "M'écouter",
                VERT,
                "Entends ta voix transformée dans ton casque. Avec des haut-parleurs, ça siffle !",
            ) {
                self.e.faire(&Action::Ecouter, true)
            }
            if self.interrupteur(
                ui,
                muet,
                "microphone",
                "Micro coupé",
                ROUGE,
                "Plus personne ne t'entend. Les bruitages passent toujours.",
            ) {
                self.e.faire(&Action::Muet, true)
            }
            self.phrase(ui);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let l = ui.available_width().clamp(60.0, 190.0);
                let (r, _) = ui.allocate_exact_size(vec2(l, 40.0), Sense::hover());
                for (k, (n, v, c)) in [("Micro", self.niv.0, GRIS), ("Sortie", self.niv.1, OR)]
                    .into_iter()
                    .enumerate()
                {
                    let y = r.top() + 11.0 + 18.0 * k as f32;
                    ui.painter()
                        .text(pos2(r.left(), y), Align2::LEFT_CENTER, n, texte(13.0), GRIS);
                    let b = Rect::from_min_max(
                        pos2(r.left() + 44.0, y - 3.0),
                        pos2(r.right(), y + 3.0),
                    );
                    ui.painter().rect_filled(b, 3.0, TRAIT);
                    let x = ((20.0 * v.max(1e-5).log10() + 54.0) / 54.0).clamp(0.0, 1.0);
                    ui.painter().rect_filled(
                        Rect::from_min_size(b.min, vec2(b.width() * x, 6.0)),
                        3.0,
                        if v > 0.93 { ROUGE } else { c },
                    );
                }
            });
        });
    }

    fn bandeau(&mut self, ui: &mut Ui) {
        let a = self.e.lire(&self.e.audio);
        if a.marche && a.cable && a.erreur.is_none() {
            return;
        }
        if self.page == Page::Labo && a.marche && !a.cable {
            ui.horizontal(|ui| {
                let enc = self.e.lire(&self.e.pose) == Pose::EnCours;
                ui.label(
                    RichText::new(
                        "Micro virtuel absent : le jeu n'entend pas encore ta voix transformée.",
                    )
                    .color(OR),
                );
                if enc {
                    ui.add(egui::Spinner::new().color(OR).size(18.0));
                } else if ui
                    .link(RichText::new("L'installer").font(gras(15.5)))
                    .clicked()
                {
                    self.page = Page::Voix
                }
            });
            return;
        }
        Frame::new().fill(voile(if a.marche { OR } else { ROUGE }, 0.13)).stroke(Stroke::new(1.0, voile(if a.marche { OR } else { ROUGE }, 0.5))).corner_radius(12).inner_margin(Margin::same(14)).show(ui, |ui| { ui.set_width(ui.available_width());
            if let Some(e) = &a.erreur { ui.label(RichText::new(e).font(gras(16.0))); }
            if a.marche && !a.cable { let pose = self.e.lire(&self.e.pose); let (t, s) = match &pose {
                    Pose::Rien => ("Dernière étape : installer le micro virtuel", "Un clic et Runavox s'en occupe. Windows te demandera une autorisation : accepte. Tu peux déjà essayer les voix avec « M'écouter ».".to_string()),
                    Pose::EnCours => ("Installation en cours…", "Accepte la demande de Windows. Ça prend moins d'une minute.".into()),
                    Pose::Redemarrer => ("Redémarre ton PC pour finir", "Si rien ne change après le redémarrage, lance l'installeur de VB-Audio et clique sur « Install Driver ».".into()),
                    Pose::Refuse => ("Autorisation refusée", "Sans l'accord de Windows, le micro virtuel ne peut pas s'installer. Tu peux réessayer.".into()),
                    Pose::Rate(e) => ("L'installation n'a pas marché", format!("{e} Essaie avec l'installeur de VB-Audio.")) };
                ui.horizontal(|ui| { ui.vertical(|ui| { ui.set_width((ui.available_width() - 270.0).max(200.0)); ui.label(RichText::new(t).font(gras(17.0))); ui.label(RichText::new(s).color(GRIS));
                        ui.horizontal_wrapped(|ui| { ui.spacing_mut().item_spacing.x = 4.0; ui.label(RichText::new("Micro virtuel : VB-CABLE, donationware de VB-Audio. Toute participation est la bienvenue :").font(texte(13.5)).color(GRIS)); ui.hyperlink_to(RichText::new("www.vb-cable.com").font(texte(13.5)), "https://www.vb-cable.com"); }); });
                    match pose { Pose::EnCours => { ui.add(egui::Spinner::new().color(OR).size(28.0)); } Pose::Redemarrer | Pose::Rate(_) => if self.bouton(ui, "microphone", "Installeur VB-Audio", true).clicked() { self.e.installer_cable(true) }, _ => if self.bouton(ui, "microphone", "Installer le micro virtuel", true).clicked() { self.e.installer_cable(false) } } }); }
        });
        ui.add_space(8.0);
    }

    fn page_voix(&mut self, ui: &mut Ui) {
        let (l, fav, id) = {
            let r = self.e.r();
            (self.e.toutes(&r), r.favoris.clone(), r.voix.clone())
        };
        let actif = self.e.r().actif;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Voix").font(titre(28.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self
                    .bouton(ui, "", "Coller un code", false)
                    .on_hover_text("Ajoute une voix envoyée par un autre animateur")
                    .clicked()
                {
                    self.fen = Fenetre::Coller(String::new())
                }
                if self.bouton(ui, "", "Au hasard", false).clicked() {
                    self.e.faire(&Action::Hasard, true)
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.cherche)
                        .background_color(CARTE)
                        .hint_text("Chercher une voix")
                        .desired_width(190.0)
                        .margin(Margin::symmetric(12, 8)),
                );
            })
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for c in ["Toutes", "Favoris"]
                .into_iter()
                .chain(CATEGORIES)
                .chain([COMMUNAUTE, MES_VOIX])
            {
                let ici = self.filtre == c;
                let k = if matches!(c, "Toutes" | "Favoris") {
                    OR
                } else {
                    couleur(c)
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(c).font(gras(15.0)).color(if ici {
                            NUIT
                        } else {
                            PARCHEMIN
                        }))
                        .fill(if ici { k } else { CARTE })
                        .corner_radius(16),
                    )
                    .clicked()
                {
                    self.filtre = c.into()
                }
            }
        });
        ui.add_space(4.0);
        let q = plat(&self.cherche);
        let l: Vec<Voix> = l
            .into_iter()
            .filter(|v| {
                (q.is_empty() || plat(&v.nom).contains(&q) || plat(&v.description).contains(&q))
                    && (!q.is_empty()
                        || match self.filtre.as_str() {
                            "Toutes" => true,
                            "Favoris" => fav.contains(&v.id),
                            c => v.categorie == c,
                        })
            })
            .collect();
        if l.is_empty() {
            ui.add_space(50.0);
            ui.vertical_centered(|ui| ui.label(RichText::new(if !q.is_empty() { "Aucune voix ne correspond." } else if self.filtre == "Favoris" { "Pas encore de favori : clique sur l'étoile d'une voix." } else if self.filtre == COMMUNAUTE { "Aucune voix reçue pour l'instant. Crées-en une dans le Labo, puis « Proposer à tous »." } else { "Pas encore de voix à toi : crée-la dans le Labo ou colle un code reçu." }).color(GRIS)));
        }
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let dispo = ui.available_width() - 8.0;
                let n = ((dispo + 12.0) / 162.0).floor().max(1.0);
                let w = (dispo - 12.0 * (n - 1.0)) / n;
                for rang in l.chunks(n as usize) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        for v in rang {
                            self.carte(ui, v, w, v.id == id, actif, fav.contains(&v.id))
                        }
                    });
                    ui.add_space(4.0)
                }
            });
    }
    fn carte(&mut self, ui: &mut Ui, v: &Voix, w: f32, ici: bool, actif: bool, fav: bool) {
        let (r, re) = ui.allocate_exact_size(vec2(w, 148.0), Sense::click());
        if !ui.is_rect_visible(r) {
            return;
        }
        let re = re
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&v.description);
        let c = couleur(&v.categorie);
        let k = ui.ctx().animate_bool(re.id, re.hovered() || ici);
        let p = ui.painter().clone();
        p.rect_filled(r, 14.0, if ici { CARTE2 } else { CARTE });
        if ici {
            p.rect_stroke(
                r,
                14.0,
                Stroke::new(2.0, if actif { c } else { GRIS }),
                StrokeKind::Inside,
            );
        }
        let m = pos2(r.center().x, r.top() + 60.0);
        for i in (0..6).rev() {
            p.circle_filled(m, 36.0 + 4.0 * i as f32 * k, voile(c, 0.035 + 0.02 * k));
        }
        p.circle_filled(m, 36.0, voile(c, 0.14 + 0.10 * k));
        self.icone(
            ui,
            &v.icone,
            Rect::from_center_size(m, Vec2::splat(46.0 + 4.0 * k)),
            c,
        );
        let g = p.layout(v.nom.clone(), gras(15.5), PARCHEMIN, w - 14.0);
        let mut y = r.bottom() - 27.0 - g.size().y / 2.0;
        if g.rows.len() > 1 {
            y -= 0.0
        }
        p.galley(pos2(r.center().x - g.size().x / 2.0, y), g, PARCHEMIN);
        if let Some(t) = self.e.raccourci(&Action::Voix(v.id.clone())) {
            p.text(
                pos2(r.left() + 10.0, r.top() + 8.0),
                Align2::LEFT_TOP,
                t.nom(),
                gras(12.5),
                OR,
            );
        }
        let e = Rect::from_center_size(pos2(r.right() - 17.0, r.top() + 17.0), Vec2::splat(26.0));
        let mut etoile = false;
        if fav || re.hovered() {
            let s = ui
                .interact(e, re.id.with("fav"), Sense::click())
                .on_hover_text(if fav {
                    "Retirer des favoris"
                } else {
                    "Ajouter aux favoris"
                });
            etoiler(
                &p,
                e.center(),
                8.0,
                if fav {
                    OR
                } else if s.hovered() {
                    PARCHEMIN
                } else {
                    GRIS
                },
                fav,
            );
            if s.clicked() {
                etoile = true;
                let mut r = self.e.r();
                if fav {
                    r.favoris.retain(|x| *x != v.id)
                } else {
                    r.favoris.push(v.id.clone())
                }
                drop(r);
                self.e.sauver()
            }
        }
        if re.clicked() && !etoile {
            self.e.essayer(&v.id)
        }
    }
    fn fiche(&mut self, ui: &mut Ui) {
        let v = self.e.courante();
        let c = couleur(&v.categorie);
        let mienne = v.categorie == MES_VOIX;
        let retouchee = self.e.r().reglees.contains_key(&v.id);
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| { ui.set_width(ui.available_width() - 6.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 128.0), Sense::hover()); let t = ui.input(|i| i.time) as f32; let n = self.niv.1; for i in 0..4 { ui.painter().circle_filled(r.center(), 46.0 + (i as f32 * 6.0 + 2.0 * (t * 2.0 + i as f32).sin()) * (0.35 + n * 1.6), voile(c, 0.06)); } ui.painter().circle_filled(r.center(), 46.0, voile(c, 0.2)); self.icone(ui, &v.icone, Rect::from_center_size(r.center(), Vec2::splat(64.0)), c);
            ui.vertical_centered(|ui| { ui.label(RichText::new(&v.nom).font(titre(21.0))); ui.label(RichText::new(&v.description).color(GRIS)); if v.categorie == COMMUNAUTE && !v.auteur.is_empty() { ui.label(RichText::new(format!("par {}", v.auteur)).font(gras(14.5)).color(c)); } }); ui.add_space(8.0);
            let mut r = v.recette.clone(); self.boutons_rapides(ui, &mut r); curseur(ui, "Volume", &mut r.gain, -24.0..=24.0, "dB", 0.0, ""); if r != v.recette { self.e.retoucher(r) }
            ui.add_space(6.0); ui.label(RichText::new("Raccourci").color(GRIS)); self.raccourci(ui, Action::Voix(v.id.clone())); ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| { if self.bouton(ui, "cauldron", "Ouvrir dans le Labo", true).clicked() { self.page = Page::Labo }
                if self.bouton(ui, "", "Copier le code", false).on_hover_text("À coller dans Discord : l'autre fait « Coller un code »").clicked() { ui.ctx().copy_text(voix::vers_code(&v)); self.e.dire("Code copié, colle-le dans Discord") }
                if retouchee && self.bouton(ui, "", "Rétablir", false).clicked() { self.e.retablir() } if mienne && self.bouton(ui, "", "Proposer à tous", false).on_hover_text("Envoie ta voix à la communauté : elle arrive chez tout le monde une fois acceptée").clicked() { self.fen = self.proposer(&v) } if mienne && self.bouton(ui, "", "Renommer", false).clicked() { self.fen = Fenetre::Renommer(v.id.clone(), v.nom.clone()) } if mienne && self.bouton(ui, "", "Supprimer", false).clicked() { self.fen = Fenetre::Supprimer(v.id.clone(), v.nom.clone(), true) } });
        });
    }

    fn proposer(&self, v: &Voix) -> Fenetre {
        Fenetre::Proposer(v.id.clone(), self.e.r().pseudo.clone(), 1)
    }
    fn page_sons(&mut self, ui: &mut Ui) {
        let (miens, vols, boucles) = {
            let r = self.e.r();
            (r.sons.clone(), r.vol_son.clone(), r.boucles.clone())
        };
        let jouent = self.e.lire(&self.e.partage.jouent);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Bruitages").font(titre(28.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.bouton(ui, "", "Ajouter des sons", true).clicked() {
                    parcourir(self.e.clone())
                }
                if self.bouton(ui, "", "Tout arrêter", false).clicked() {
                    self.e.faire(&Action::StopSons, true)
                }
            })
        });
        ui.label(RichText::new("Clique pour jouer : le jeu et toi l'entendez. Glisse tes mp3, wav, ogg, flac ou m4a dans la fenêtre pour les ajouter.").color(GRIS));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for c in ["Tous", "Mes sons"].into_iter().chain(sons::CATEGORIES) {
                let ici = self.bruits == c;
                if ui
                    .add(
                        egui::Button::new(RichText::new(c).font(gras(15.0)).color(if ici {
                            NUIT
                        } else {
                            PARCHEMIN
                        }))
                        .fill(if ici { OR } else { CARTE })
                        .corner_radius(16),
                    )
                    .clicked()
                {
                    self.bruits = c.into()
                }
            }
        });
        ui.add_space(4.0);
        let l: Vec<(String, String, String, bool)> = miens
            .into_iter()
            .map(|s| (s.id, s.nom, "musical-notes".into(), true))
            .chain(
                sons::LIVRES
                    .iter()
                    .filter(|b| self.bruits == "Tous" || b.cat == self.bruits)
                    .map(|b| {
                        (
                            b.id.to_string(),
                            b.nom.to_string(),
                            b.icone.to_string(),
                            false,
                        )
                    }),
            )
            .filter(|x| self.bruits == "Tous" || x.3 == (self.bruits == "Mes sons"))
            .collect();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| { let dispo = ui.available_width() - 8.0; let n = ((dispo + 12.0) / 262.0).floor().max(1.0); let w = (dispo - 12.0 * (n - 1.0)) / n;
            for rang in l.chunks(n as usize) { ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 12.0; for (id, nom, ic, mien) in rang {
                let (r, _) = ui.allocate_exact_size(vec2(w, 112.0), Sense::hover()); let av = jouent.iter().find(|(j, _)| j == id).map(|(_, a)| *a); let haut = Rect::from_min_size(r.min, vec2(w, 62.0)); let re = ui.interact(haut, Id::unique(("son", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand); let c = if av.is_some() { OR } else { Color32::from_rgb(0xba, 0x98, 0xe0) };
                ui.painter().rect_filled(r, 12.0, if re.hovered() || av.is_some() { CARTE2 } else { CARTE }); if let Some(a) = av { ui.painter().rect_filled(Rect::from_min_size(pos2(r.left() + 12.0, haut.bottom() - 4.0), vec2((w - 24.0) * a, 3.0)), 2.0, OR); }
                ui.painter().circle_filled(pos2(r.left() + 34.0, haut.center().y), 21.0, voile(c, 0.16)); self.icone(ui, ic, Rect::from_center_size(pos2(r.left() + 34.0, haut.center().y), Vec2::splat(26.0)), c); let g = ui.painter().layout(nom.clone(), gras(16.0), PARCHEMIN, w - 78.0); ui.painter().galley(pos2(r.left() + 64.0, haut.center().y - g.size().y / 2.0), g, PARCHEMIN); if re.clicked() { self.e.jouer(id) }
                let bas = Rect::from_min_max(pos2(r.left() + 12.0, haut.bottom() + 6.0), pos2(r.right() - 10.0, r.bottom() - 8.0)); let mut enfant = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(bas).layout(Layout::left_to_right(Align::Center))); { let ui = &mut enfant; ui.spacing_mut().item_spacing.x = 5.0; ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                    let b = boucles.contains(id) != id.starts_with("l-"); if ui.add(egui::Button::new(RichText::new("Boucle").font(texte(14.0)).color(if b { NUIT } else { GRIS })).fill(if b { OR } else { CARTE2 })).on_hover_text("Tourne jusqu'au prochain clic").clicked() { let mut r = self.e.r(); if r.boucles.contains(id) { r.boucles.retain(|x| x != id) } else { r.boucles.push(id.clone()) } drop(r); if b { self.e.ordre(Ordre::Arreter(Some(id.clone()))) } self.e.sauver() }
                    let a = Action::Son(id.clone()); let att = self.e.capture.lock().is_ok_and(|c| c.as_ref() == Some(&a)); let t = self.e.raccourci(&a); if ui.add(egui::Button::new(RichText::new(if att { "Touche ?".into() } else { t.map_or("Raccourci".into(), |t| t.nom()) }).font(texte(14.0)).color(if att { NUIT } else if t.is_some() { OR } else { GRIS })).fill(if att { OR } else { CARTE2 })).on_hover_text("Clique, puis appuie sur la touche. Échap ou Suppr pour l'enlever.").clicked() && let Ok(mut c) = self.e.capture.lock() { *c = if att { None } else { Some(a) } }
                    if *mien && ui.add(egui::Button::new(RichText::new("×").font(gras(15.0)).color(GRIS)).fill(CARTE2)).on_hover_text("Supprimer ce son").clicked() { self.fen = Fenetre::Supprimer(id.clone(), nom.clone(), false) }
                    let mut v = vols.get(id).copied().unwrap_or(1.0); let l = ui.available_width(); if l > 30.0 && glissiere(ui, l, &mut v, 0.0..=1.5, 1.0).on_hover_text("Volume de ce son").changed() { self.e.r().vol_son.insert(id.clone(), v); self.e.ordre(Ordre::Volume { id: id.clone(), volume: v }); self.e.sauver() } }
            } }); ui.add_space(4.0) } });
    }

    fn page_reglages(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Réglages").font(titre(28.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self
                    .bouton(ui, "", "Actualiser les appareils", false)
                    .clicked()
                {
                    self.e.relancer.store(true, Relaxed)
                }
            })
        });
        let a = self.e.lire(&self.e.audio);
        let av = self.e.r().clone();
        let mut r = av.clone();
        let mut app = false;
        let mut rel = false;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| ui.columns(2, |c| {
            bloc(&mut c[0], "Appareils", |ui| { let mut choix = |ui: &mut Ui, t: &str, aide: &str, l: &[crate::audio::Appareil], v: &mut String, auto: &str| { ui.label(RichText::new(t).font(gras(15.5))); let s = l.iter().find(|x| x.id == *v).map_or(auto.to_string(), |x| x.nom.clone()); egui::ComboBox::from_id_salt(t).width(ui.available_width() - 6.0).selected_text(s).show_ui(ui, |ui| { rel |= ui.selectable_value(v, String::new(), auto).changed(); for x in l { rel |= ui.selectable_value(v, x.id.clone(), &x.nom).changed() } }); ui.label(RichText::new(aide).font(texte(14.0)).color(GRIS)); ui.add_space(6.0) };
                choix(ui, "Ton micro", "Celui dans lequel tu parles.", &a.liste.micros, &mut r.micro, "Celui de Windows"); choix(ui, "Ton casque", "Là où tu t'entends et où sortent les bruitages.", &a.liste.sorties, &mut r.casque, "Celui de Windows");
                let cab: Vec<_> = a.liste.sorties.iter().filter(|x| crate::audio::est_cable(&x.nom)).cloned().collect(); choix(ui, "Micro virtuel", "Ce que le jeu entend. Dans le jeu et sur Discord, choisis « CABLE Output » comme micro.", &cab, &mut r.jeu, if cab.is_empty() { "Pas installé" } else { "Automatique" }); });
            bloc(&mut c[0], "Son", |ui| { app |= curseur(ui, "Volume du micro", &mut r.vol_micro, 0.0..=3.0, "%", 1.0, ""); app |= curseur(ui, "Volume dans le casque", &mut r.vol_ecoute, 0.0..=1.5, "%", 0.8, ""); app |= curseur(ui, "Volume des bruitages", &mut r.vol_sons, 0.0..=1.5, "%", 0.7, ""); app |= curseur(ui, "Silence sous", &mut r.porte_db, -80.0..=-20.0, "dB", -50.0, "Coupe le micro quand tu ne parles pas. Baisse-le si tes fins de phrases sautent."); app |= ui.checkbox(&mut r.anti_bruit, "Enlever le bruit de fond (clavier, ventilateur)").changed(); app |= ui.checkbox(&mut r.sons_micro, "Envoyer les bruitages dans le jeu").changed(); app |= ui.checkbox(&mut r.maj_auto, "Me mettre à jour tout seul au démarrage").changed() });
            bloc(&mut c[1], "Raccourcis", |ui| { ui.label(RichText::new("Ils marchent pendant le jeu, fenêtre réduite comprise. Si le jeu est lancé en administrateur, lance aussi Runavox en administrateur.").font(texte(14.0)).color(GRIS)); for (n, x) in [("Transformer / voix normale", Action::Transformer), ("Transformer tant que je maintiens", Action::Maintenir), ("M'écouter", Action::Ecouter), ("Couper le micro", Action::Muet), ("Arrêter les bruitages", Action::StopSons), ("Voix au hasard", Action::Hasard)] { ui.horizontal(|ui| { ui.label(n); ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.raccourci(ui, x)) }); } });
            bloc(&mut c[1], "À propos", |ui| { ui.label(RichText::new(format!("Runavox {}. Ta voix reste sur ton PC : l'appli ne va sur Internet que pour lire les mises à jour et les voix de la communauté, sur GitHub.", maj::VERSION)).color(GRIS)); ui.hyperlink_to("Le projet est libre et ouvert à tous : github.com/Dolyyyy/runavox", maj::DEPOT); ui.label(RichText::new("Icônes : game-icons.net (Lorc, Delapouite, Skoll et autres), licence CC BY 3.0. Polices : Cinzel et Alegreya Sans, licence OFL. Cris de bêtes et bruitages enregistrés : OpenGameArt, domaine public (CC0), par rubberduck, starninjas, iletzy, darsycho, qubodup et d'autres. Micro virtuel : VB-CABLE, de VB-Audio, à soutenir par un don sur vb-cable.com.").font(texte(14.0)).color(GRIS)); ui.label(RichText::new(format!("Charge audio : {:.1} %", self.e.partage.charge.load(Relaxed) as f32 / 10.0)).font(texte(14.0)).color(GRIS)); });
        }));
        // On ne recopie que ce que cette page modifie : un raccourci a pu changer le reste entre-temps.
        if app || rel {
            {
                let mut z = self.e.r();
                z.micro = r.micro;
                z.jeu = r.jeu;
                z.casque = r.casque;
                z.vol_micro = r.vol_micro;
                z.vol_ecoute = r.vol_ecoute;
                z.vol_sons = r.vol_sons;
                z.porte_db = r.porte_db;
                z.anti_bruit = r.anti_bruit;
                z.sons_micro = r.sons_micro;
                z.maj_auto = r.maj_auto
            }
            self.e.appliquer();
            if rel {
                self.e.relancer.store(true, Relaxed)
            }
        }
    }

    fn fenetre(&mut self, ctx: &egui::Context) {
        let mut f = std::mem::replace(&mut self.fen, Fenetre::Rien);
        if matches!(f, Fenetre::Rien) {
            return;
        }
        let mut fini = false;
        let m = egui::Modal::new(Id::unique("fen")).frame(Frame::new().fill(PANNEAU).stroke(Stroke::new(1.0, TRAIT)).corner_radius(16).inner_margin(Margin::same(22))).show(ctx, |ui| { ui.set_width(440.0); match &mut f {
            Fenetre::Coller(s) => { ui.label(RichText::new("Ajouter une voix reçue").font(titre(20.0))); ui.label(RichText::new("Colle ici le code qui commence par RVX2- (ou RVX1-).").color(GRIS)); ui.add(egui::TextEdit::multiline(s).desired_rows(4).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace)).request_focus(); let v = voix::depuis_code(s); if !s.trim().is_empty() { match &v { Some(v) => ui.label(RichText::new(format!("Voix trouvée : {}", v.nom)).color(VERT)), None => ui.label(RichText::new("Ce code n'est pas valable. Vérifie qu'il est copié en entier.").color(ROUGE)) }; } ui.horizontal(|ui| { if self.bouton(ui, "", "Ajouter", true).clicked() && let Some(v) = v { self.e.dire(format!("{} ajoutée à tes voix", v.nom)); self.e.ajouter_voix(v); fini = true } if self.bouton(ui, "", "Annuler", false).clicked() { fini = true } }); }
            Fenetre::Renommer(id, n) => { ui.label(RichText::new("Nom de la voix").font(titre(20.0))); let t = ui.add(egui::TextEdit::singleline(n).char_limit(32).desired_width(f32::INFINITY).margin(Margin::symmetric(12, 8))); let ok = t.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)); if !ok { t.request_focus() } ui.horizontal(|ui| { if (self.bouton(ui, "", "Enregistrer", true).clicked() || ok) && !n.trim().is_empty() { if let Some(v) = self.e.r().mes_voix.iter_mut().find(|v| v.id == *id) { v.nom = n.trim().into() } self.e.sauver(); fini = true } if self.bouton(ui, "", "Annuler", false).clicked() { fini = true } }); }
            Fenetre::Proposer(id, pseudo, cat) => { ui.label(RichText::new("Proposer à la communauté").font(titre(20.0))); ui.label(RichText::new("Une page GitHub s'ouvre, déjà remplie : vérifie, puis envoie. Il faut un compte GitHub gratuit. Ta voix sera publique.").color(GRIS));
                ui.label("Ton pseudo, affiché avec la voix"); ui.add(egui::TextEdit::singleline(pseudo).char_limit(32).desired_width(f32::INFINITY).margin(Margin::symmetric(12, 8))); ui.label("Catégorie"); egui::ComboBox::from_id_salt("cat").width(200.0).selected_text(CATEGORIES[*cat]).show_ui(ui, |ui| for (i, c) in CATEGORIES.iter().enumerate() { ui.selectable_value(cat, i, *c); });
                ui.horizontal(|ui| { if self.bouton(ui, "share", "Ouvrir GitHub", true).clicked() { self.e.r().pseudo = pseudo.trim().into(); self.e.sauver(); let v = self.e.r().mes_voix.iter().find(|v| v.id == *id).cloned(); if let Some(mut v) = v { v.auteur = pseudo.trim().into(); ui.ctx().open_url(egui::OpenUrl::new_tab(communaute::proposer(&v, CATEGORIES[*cat]))) } fini = true } if self.bouton(ui, "", "Annuler", false).clicked() { fini = true } }); }
            Fenetre::Supprimer(id, n, voix) => { ui.label(RichText::new(format!("Supprimer « {n} » ?")).font(titre(20.0))); ui.label(RichText::new("On ne pourra pas revenir en arrière.").color(GRIS)); ui.horizontal(|ui| { if self.bouton(ui, "", "Supprimer", true).clicked() { if *voix { self.e.supprimer_voix(id) } else { self.e.supprimer_son(id) } fini = true } if self.bouton(ui, "", "Garder", false).clicked() { fini = true } }); }
            Fenetre::Rien => {} } });
        if !fini && !m.should_close() {
            self.fen = f
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let peint = |c: Color32, m: Margin| Frame::new().fill(c).inner_margin(m);
        egui::Panel::left("rail")
            .exact_size(212.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(peint(PANNEAU, Margin::same(14)))
            .show(ui, |ui| self.rail(ui));
        egui::Panel::bottom("barre")
            .exact_size(66.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(peint(PANNEAU, Margin::symmetric(14, 10)))
            .show(ui, |ui| self.barre(ui));
        if self.page == Page::Voix {
            egui::Panel::right("fiche")
                .exact_size(276.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(peint(Color32::from_rgb(0x10, 0x12, 0x1a), Margin::same(18)))
                .show(ui, |ui| self.fiche(ui));
        }
        if self.page == Page::Labo {
            egui::Panel::right("reglage")
                .exact_size(292.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(peint(Color32::from_rgb(0x10, 0x12, 0x1a), Margin::same(18)))
                .show(ui, |ui| self.fiche_labo(ui));
        }
        egui::CentralPanel::default()
            .frame(peint(
                NUIT,
                Margin {
                    left: 22,
                    right: 14,
                    top: 16,
                    bottom: 6,
                },
            ))
            .show(ui, |ui| {
                self.bandeau(ui);
                match self.page {
                    Page::Voix => self.page_voix(ui),
                    Page::Bruitages => self.page_sons(ui),
                    Page::Labo => self.page_labo(ui),
                    Page::Reglages => self.page_reglages(ui),
                }
            });
        self.fenetre(&ctx);
        let l: Vec<_> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if !l.is_empty() {
            self.page = Page::Bruitages;
            self.e.ajouter_sons(l)
        }
        if let Some((m, t)) = self.e.lire(&self.e.message)
            && t.elapsed() < Duration::from_secs(4)
        {
            egui::Area::new(Id::unique("avis"))
                .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -84.0))
                .interactable(false)
                .show(&ctx, |ui| {
                    Frame::new()
                        .fill(OR)
                        .corner_radius(10)
                        .inner_margin(Margin::symmetric(18, 10))
                        .show(ui, |ui| {
                            ui.label(RichText::new(m).font(gras(16.0)).color(NUIT))
                        })
                });
        }
        self.e
            .saisie
            .store(ctx.egui_wants_keyboard_input(), Relaxed);
        #[cfg(not(windows))]
        self.photographier(&ctx);
        // 30 images par seconde au premier plan, presque rien derrière le jeu.
        ctx.request_repaint_after(Duration::from_millis(
            if ctx.input(|i| i.focused) || cfg!(not(windows)) {
                33
            } else {
                400
            },
        ));
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.e.sauver();
        self.e.ecrire()
    }
}

fn plat(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' => 'a',
            'î' | 'ï' => 'i',
            'ô' => 'o',
            'û' | 'ù' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect::<String>()
        .replace('œ', "oe")
}
fn etoiler(p: &egui::Painter, c: Pos2, r: f32, k: Color32, plein: bool) {
    let pts: Vec<Pos2> = (0..10)
        .map(|i| {
            let a = std::f32::consts::PI * (i as f32 / 5.0 - 0.5);
            let d = if i % 2 == 0 { r } else { r * 0.45 };
            c + vec2(a.cos() * d, a.sin() * d)
        })
        .collect();
    if plein {
        for i in (0..10).step_by(2) {
            p.add(egui::Shape::convex_polygon(
                vec![c, pts[(i + 9) % 10], pts[i], pts[i + 1]],
                k,
                Stroke::NONE,
            ));
        }
    } else {
        p.add(egui::Shape::closed_line(pts, Stroke::new(1.3, k)));
    }
}
fn bloc(ui: &mut Ui, t: &str, f: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARTE)
        .corner_radius(14)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.label(RichText::new(t).font(titre(17.0)).color(OR));
                ui.add_space(2.0);
                ui.push_id(t, f);
            });
        });
    ui.add_space(6.0)
}
fn glissiere(
    ui: &mut Ui,
    l: f32,
    v: &mut f32,
    b: std::ops::RangeInclusive<f32>,
    defaut: f32,
) -> Response {
    let (r, mut re) = ui.allocate_exact_size(vec2(l, 20.0), Sense::click_and_drag());
    let (a, z) = (*b.start(), *b.end());
    let g = r.shrink2(vec2(8.0, 0.0));
    let av = *v;
    if re.double_clicked() {
        *v = defaut
    } else if (re.dragged() || re.is_pointer_button_down_on())
        && let Some(p) = re.interact_pointer_pos()
    {
        *v = a + (z - a) * ((p.x - g.left()) / g.width()).clamp(0.0, 1.0);
        if (*v - defaut).abs() < (z - a) * 0.012 {
            *v = defaut
        }
    }
    if *v != av {
        re.mark_changed()
    }
    let x = |v: f32| g.left() + g.width() * ((v - a) / (z - a)).clamp(0.0, 1.0);
    let y = r.center().y;
    let k = if a < 0.0 && z > 0.0 { x(0.0) } else { x(a) };
    let p = ui.painter();
    p.rect_filled(
        Rect::from_min_max(pos2(g.left(), y - 2.5), pos2(g.right(), y + 2.5)),
        2.5,
        TRAIT,
    );
    p.rect_filled(
        Rect::from_min_max(pos2(k.min(x(*v)), y - 2.5), pos2(k.max(x(*v)), y + 2.5)),
        2.5,
        OR,
    );
    p.circle_filled(
        pos2(x(*v), y),
        if re.hovered() || re.dragged() {
            8.0
        } else {
            7.0
        },
        if re.hovered() || re.dragged() {
            PARCHEMIN
        } else {
            OR
        },
    );
    re.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn curseur(
    ui: &mut Ui,
    n: &str,
    v: &mut f32,
    b: std::ops::RangeInclusive<f32>,
    u: &str,
    defaut: f32,
    aide: &str,
) -> bool {
    let s = match u {
        "%" => format!("{:.0} %", *v * 100.0),
        "Hz" if *b.end() > 30.0 => format!("{v:.0} Hz"),
        "ms" => format!("{v:.0} ms"),
        "" => format!("{v:+.1}"),
        "demi-tons" => format!("{v:+.1}"),
        _ => format!("{v:+.1} {u}"),
    }
    .replace('.', ",");
    let r = ui
        .push_id(n, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(n).font(texte(15.5)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(s).font(gras(14.5)).color(GRIS))
                })
            });
            let l = ui.available_width();
            glissiere(ui, l, v, b, defaut)
        })
        .inner;
    let c = r.changed();
    if !aide.is_empty() {
        r.on_hover_text(aide);
    }
    c
}
#[cfg(windows)]
fn parcourir(e: Arc<Etat>) {
    std::thread::spawn(move || {
        if let Some(l) = rfd::FileDialog::new()
            .set_title("Ajouter des sons")
            .add_filter("Sons", &["mp3", "wav", "ogg", "flac", "m4a", "aac"])
            .pick_files()
        {
            e.ajouter_sons(l)
        }
    });
}
#[cfg(not(windows))]
fn parcourir(_: Arc<Etat>) {}

/// Captures automatiques de chaque page (essais hors Windows, `CAPTURE=dossier`).
#[cfg(not(windows))]
struct Prise {
    d: String,
    n: usize,
    i: usize,
}
#[cfg(not(windows))]
impl Prise {
    fn nouvelle() -> Option<Self> {
        Some(Self {
            d: std::env::var("CAPTURE").ok()?,
            n: 0,
            i: 0,
        })
    }
}
#[cfg(not(windows))]
impl App {
    fn photographier(&mut self, ctx: &egui::Context) {
        let Some(p) = &mut self.prise else { return };
        p.n += 1;
        if p.n == 35 {
            let f = format!("{}/{}.png", p.d, p.i);
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |i| {
                    let d: Vec<u8> = i.pixels().iter().flat_map(|c| c.to_array()).collect();
                    if let Some(b) = png(&d, i.resolution()[0] as u32, i.resolution()[1] as u32) {
                        let _ = std::fs::write(f, b);
                    }
                }),
            ))
        }
        if p.n == 45 {
            p.n = 0;
            p.i += 1;
            match p.i {
                1 => {
                    self.e.choisir("demon");
                    self.e.jouer("s-gong");
                    self.page = Page::Bruitages
                }
                2 => self.page = Page::Labo,
                3 => {
                    self.labo.famille = Some(4);
                    self.labo.montrer(2)
                }
                4 => {
                    self.e.choisir("narrateur");
                    self.labo.famille = None
                }
                5 => self.labo.montrer(1),
                6 => self.page = Page::Reglages,
                7 => {
                    self.page = Page::Voix;
                    self.filtre = "Créatures".into();
                    self.fen = Fenetre::Coller(voix::vers_code(&self.e.livrees[12]))
                }
                _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }
}
