//! Le Labo : la voix est une chaîne posée sur une toile, du micro à la voix finale. On ajoute
//! des pastilles, on tourne leur bouton, on les déplace, on les coupe.
use super::*;
use runavox_moteur::genres::{Genre, Reglage, Unite};
use crate::noeuds::{FAMILLES, MAX_NOEUDS, MODELES, Modele, Noeud, Recette};

pub enum Glisse {
    Pose(&'static Modele),
    Bouge(usize),
}
#[derive(Default)]
pub struct Labo {
    sel: Option<usize>,
    pub famille: Option<usize>,
    cherche: String,
    glisse: Option<Glisse>,
    pile: Vec<Recette>,
    refait: Vec<Recette>,
    poussee: f64,
    voix: String,
    decale: f32,
    ou: Option<usize>,
    tic: u32,
}

#[cfg(not(windows))]
impl Labo {
    pub fn montrer(&mut self, i: usize) {
        self.sel = Some(i)
    }
}

const TEINTES: [Color32; 7] = [
    OR,
    Color32::from_rgb(0xe8, 0x9a, 0xb8),
    VERT,
    Color32::from_rgb(0xe3, 0x9a, 0x7c),
    Color32::from_rgb(0x8c, 0xb8, 0xe0),
    Color32::from_rgb(0x7f, 0xcb, 0xc4),
    Color32::from_rgb(0xba, 0x98, 0xe0),
];
fn teinte(m: &Modele) -> Color32 {
    TEINTES[m.famille as usize]
}
fn arc(p: &egui::Painter, c: Pos2, r: f32, a: f32, b: f32, s: Stroke) {
    let n = ((b - a).abs() * 14.0).ceil().max(2.0) as usize;
    p.add(egui::Shape::line(
        (0..=n)
            .map(|i| {
                let t = a + (b - a) * i as f32 / n as f32;
                c + vec2(t.cos(), t.sin()) * r
            })
            .collect(),
        s,
    ));
}
const DEBUT: f32 = std::f32::consts::PI * 0.75;
const TOUR: f32 = std::f32::consts::PI * 1.5;
fn marche(p: &egui::Painter, c: Pos2, r: f32, k: Color32) {
    arc(
        p,
        c,
        r,
        -std::f32::consts::FRAC_PI_2 + 0.6,
        std::f32::consts::PI * 1.5 - 0.6,
        Stroke::new(1.8, k),
    );
    p.line_segment(
        [c - vec2(0.0, r + 1.5), c - vec2(0.0, r * 0.1)],
        Stroke::new(1.8, k),
    );
}

/// Un réglage dans le panneau de droite.
fn reglette(ui: &mut Ui, g: &Reglage, v: &mut f32, def: f32) -> bool {
    if let Unite::Choix(l) = g.unite {
        let av = *v;
        ui.label(RichText::new(g.nom).font(texte(15.5)));
        egui::ComboBox::from_id_salt(g.nom)
            .width(ui.available_width() - 4.0)
            .selected_text(g.ecrire(*v))
            .show_ui(ui, |ui| {
                for (i, n) in l.iter().enumerate() {
                    ui.selectable_value(v, i as f32, *n);
                }
            });
        return av != *v;
    }
    let r = ui
        .push_id(g.nom, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(g.nom).font(texte(15.5)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(g.ecrire(*v)).font(gras(14.5)).color(GRIS))
                })
            });
            let l = ui.available_width();
            if g.min < 0.0 {
                glissiere(ui, l, v, g.min..=g.max, def)
            } else {
                let mut p = g.position(*v);
                let r = glissiere(ui, l, &mut p, 0.0..=1.0, g.position(def));
                if r.changed() {
                    *v = g.valeur(p)
                }
                r
            }
        })
        .inner;
    let c = r.changed();
    if !g.aide.is_empty() {
        r.on_hover_text(g.aide);
    }
    c
}

impl App {
    /// Applique une nouvelle chaîne et garde l'ancienne pour « Annuler ». Un glissé ne compte que pour un pas.
    fn changer(&mut self, ui: &Ui, avant: &Recette, r: Recette) {
        if *avant == r {
            return;
        }
        let t = ui.input(|i| i.time);
        if !avant.meme_forme(&r) || t - self.labo.poussee > 0.7 {
            self.labo.pile.push(avant.clone());
            if self.labo.pile.len() > 60 {
                self.labo.pile.remove(0);
            }
            self.labo.refait.clear()
        }
        self.labo.poussee = t;
        self.e.retoucher(r)
    }
    fn revenir(&mut self, refaire: bool) {
        let l = &mut self.labo;
        let ici = self.e.courante().recette;
        let Some(r) = (if refaire {
            l.refait.pop()
        } else {
            l.pile.pop()
        }) else {
            return;
        };
        if refaire {
            l.pile.push(ici)
        } else {
            l.refait.push(ici)
        }
        l.sel = None;
        l.poussee = 0.0;
        self.e.retoucher(r)
    }
    pub fn semer(&mut self) -> Recette {
        let mut g = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(7, |d| d.subsec_nanos())
            | 1;
        self.labo.tic += 1;
        g ^= self.labo.tic.wrapping_mul(0x9E37_79B9);
        g |= 1;
        Recette::au_hasard(&mut || {
            g ^= g << 13;
            g ^= g >> 17;
            g ^= g << 5;
            g as f32 / u32::MAX as f32
        })
    }

    pub fn page_labo(&mut self, ui: &mut Ui) {
        let v = self.e.courante();
        let mienne = v.categorie == MES_VOIX;
        if self.labo.voix != v.id {
            let f = self.labo.famille;
            self.labo = Labo {
                voix: v.id.clone(),
                famille: f,
                tic: self.labo.tic,
                ..Default::default()
            }
        }
        if self.labo.sel.is_some_and(|i| i >= v.recette.noeuds.len()) {
            self.labo.sel = None
        }
        let mut r = v.recette.clone();
        let clair = !ui.ctx().egui_wants_keyboard_input() && matches!(self.fen, Fenetre::Rien);
        if clair {
            let (z, y, s) = ui.input(|i| {
                (
                    i.modifiers.command && i.key_pressed(egui::Key::Z),
                    i.modifiers.command && i.key_pressed(egui::Key::Y),
                    i.key_pressed(egui::Key::Delete),
                )
            });
            if z {
                self.revenir(false);
                return;
            }
            if y {
                self.revenir(true);
                return;
            }
            if s && let Some(i) = self.labo.sel.take() {
                r.noeuds.remove(i);
            }
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(&v.nom).font(titre(26.0)));
            ui.label(
                RichText::new(if mienne {
                    "à toi"
                } else if self.e.r().reglees.contains_key(&v.id) {
                    "voix livrée, modifiée"
                } else {
                    "voix livrée"
                })
                .font(texte(15.0))
                .color(couleur(&v.categorie)),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self
                    .bouton(ui, "save", "Enregistrer la voix", true)
                    .on_hover_text("La garde dans « Mes voix »")
                    .clicked()
                {
                    let mut n = v.clone();
                    if !mienne {
                        n.nom = format!("{} (à moi)", v.nom)
                    }
                    n.nom = n.nom.chars().take(32).collect();
                    self.e.ajouter_voix(n);
                    let v = self.e.courante();
                    self.fen = Fenetre::Renommer(v.id, v.nom)
                }
                if self
                    .bouton(ui, "share", "Partager", false)
                    .on_hover_text("Copie un code à coller dans Discord")
                    .clicked()
                {
                    ui.ctx().copy_text(voix::vers_code(&v));
                    self.e.dire("Code copié, colle-le dans Discord")
                }
                if !self.labo.pile.is_empty()
                    && self
                        .bouton(ui, "anticlockwise-rotation", "Annuler", false)
                        .on_hover_text("Ctrl+Z")
                        .clicked()
                {
                    self.revenir(false)
                }
                if !mienne
                    && self.e.r().reglees.contains_key(&v.id)
                    && self
                        .bouton(ui, "", "Rétablir", false)
                        .on_hover_text("Remet la voix comme à l'origine")
                        .clicked()
                {
                    self.e.retablir();
                    self.labo.voix.clear()
                }
            })
        });
        if self.labo.voix.is_empty()
            || self.e.courante().id != v.id
            || self.e.courante().recette != v.recette
        {
            return;
        }
        ui.add_space(4.0);
        let toile = ui.available_rect_before_wrap();
        let toile = Rect::from_min_max(toile.min, pos2(toile.right() - 4.0, toile.bottom() - 6.0));
        ui.allocate_rect(toile, Sense::hover());
        self.toile(ui, toile, &v, &mut r);
        self.changer(ui, &v.recette, r)
    }

    fn toile(&mut self, ui: &mut Ui, z: Rect, v: &Voix, r: &mut Recette) {
        let fond = ui.interact(z, Id::unique("toile"), Sense::click_and_drag());
        let p = ui.painter_at(z);
        let t = ui.input(|i| i.time) as f32;
        let souris = ui.input(|i| i.pointer.hover_pos());
        p.rect_filled(z, 16.0, Color32::from_rgb(0x10, 0x13, 0x1b));
        let pas = 28.0;
        let mut y = z.top() + 14.0;
        while y < z.bottom() {
            let mut x = z.left() + 14.0;
            while x < z.right() {
                p.circle_filled(pos2(x, y), 1.0, Color32::from_rgb(0x23, 0x28, 0x35));
                x += pas
            }
            y += pas
        }
        // La chaîne passe à la ligne quand elle est longue, et rapetisse un peu s'il le faut.
        let n = r.noeuds.len();
        let haut = z.height() - 78.0;
        let par = |e: f32| (((z.width() - 40.0) / (122.0 * e)).floor() as usize).max(3);
        let lignes = |e: f32| (n + 2).div_ceil(par(e));
        let e = [1.0f32, 0.92, 0.84, 0.76]
            .into_iter()
            .filter(|e| lignes(*e) as f32 * 172.0 * e <= haut + 10.0)
            .min_by_key(|e| ((n + 2) % par(*e) == 1) as u8)
            .unwrap_or(0.76);
        let (k, nl) = (par(e).min(n + 2), lignes(e));
        let (ec, hl) = (
            if nl == 1 {
                ((z.width() - 40.0) / (n + 2) as f32).min(158.0)
            } else {
                (z.width() - 40.0) / k as f32
            },
            172.0 * e,
        );
        let total = hl * nl as f32;
        // La palette ouverte cache le bas : on remonte jusqu'à la ligne sur laquelle on travaille.
        let ligne = self
            .labo
            .ou
            .map(|i| i + 1)
            .or(self.labo.sel.map(|i| i + 1))
            .unwrap_or(n)
            .min(n + 1)
            / k;
        let libre = z.height() - 346.0;
        let y0 = z.top() + (haut - total).max(0.0) / 2.0 + 76.0 * e;
        let vise_y = if self.labo.famille.is_some() {
            (z.top() + (libre / 2.0 - 8.0).max(58.0 * e)) - (y0 + hl * ligne as f32)
        } else {
            0.0
        };
        let monte = ui
            .ctx()
            .animate_value_with_time(Id::unique("montee"), vise_y, 0.18);
        if fond.dragged() {
            self.labo.decale += fond.drag_delta().y
        }
        if fond.contains_pointer() && self.labo.famille.is_none() {
            self.labo.decale += ui.input(|i| i.smooth_scroll_delta().y)
        }
        self.labo.decale = self.labo.decale.clamp(-(total - haut).max(0.0), 0.0);
        if fond.clicked() {
            self.labo.sel = None;
            self.labo.famille = None;
            self.labo.ou = None
        }
        let decale = self.labo.decale;
        let place = |i: usize| {
            pos2(
                z.center().x - ec * k as f32 / 2.0 + ec * ((i % k) as f32 + 0.5),
                y0 + monte + decale + hl * (i / k) as f32,
            )
        }; // 0 = micro, n+1 = voix finale
        let plus: Vec<Pos2> = (0..=n)
            .map(|i| {
                place(i)
                    + vec2(
                        if (i + 1) % k == 0 {
                            (ec / 2.0).min(56.0 * e)
                        } else {
                            ec / 2.0
                        },
                        0.0,
                    )
            })
            .collect();
        let vise = souris.filter(|s| z.contains(*s)).and_then(|s| {
            (0..=n).min_by(|a, b| plus[*a].distance_sq(s).total_cmp(&plus[*b].distance_sq(s)))
        });
        let traine = self.labo.glisse.is_some();

        // Le câble : il vibre avec le micro, puis avec la voix transformée.
        let (ne, ns) = (self.niv.0, self.niv.1);
        let mut fil: Vec<Pos2> = vec![];
        let mut x = 0.0f32;
        for i in 0..=n {
            let (a, b) = (place(i), place(i + 1));
            let q = i as f32 / (n + 1) as f32;
            let am = (ne * (1.0 - q) + ns * q).min(1.0).powf(0.6) * 15.0 * e + 0.6;
            if (a.y - b.y).abs() < 1.0 {
                let l = b.x - a.x;
                for j in 0..=(l / 4.0) as usize {
                    let d = j as f32 * 4.0;
                    x += 4.0;
                    fil.push(pos2(
                        a.x + d,
                        a.y + am
                            * (d / l * std::f32::consts::PI).sin()
                            * ((x * 0.085 - t * 9.0).sin() + 0.5 * (x * 0.19 + t * 7.0).sin()),
                    ))
                }
                fil.push(b)
            } else {
                let (d, g, m, q) = (z.right() - 12.0, z.left() + 12.0, a.y + hl * 0.585, 14.0);
                fil.extend([
                    a,
                    pos2(d - q, a.y),
                    pos2(d - q * 0.3, a.y + q * 0.3),
                    pos2(d, a.y + q),
                    pos2(d, m - q),
                    pos2(d - q * 0.3, m - q * 0.3),
                    pos2(d - q, m),
                    pos2(g + q, m),
                    pos2(g + q * 0.3, m + q * 0.3),
                    pos2(g, m + q),
                    pos2(g, b.y - q),
                    pos2(g + q * 0.3, b.y - q * 0.3),
                    pos2(g + q, b.y),
                    b,
                ])
            }
        }
        p.add(egui::Shape::line(
            fil.clone(),
            Stroke::new(9.0 * e, voile(OR, 0.07 + 0.1 * ns.min(1.0))),
        ));
        p.add(egui::Shape::line(fil, Stroke::new(2.2, voile(OR, 0.7))));

        // Les « + » entre les pastilles.
        for i in 0..=n {
            let c = plus[i];
            let re = ui
                .interact(
                    Rect::from_center_size(c, Vec2::splat(26.0)),
                    Id::unique(("plus", i)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let la = (traine && vise == Some(i)) || self.labo.ou == Some(i);
            let k = ui.ctx().animate_bool(re.id, la || re.hovered());
            let q = 8.0 + 5.0 * k;
            p.circle_filled(c, q, if la { OR } else { CARTE2 });
            p.circle_stroke(c, q, Stroke::new(1.0, voile(OR, 0.35 + 0.65 * k)));
            let kc = if la { NUIT } else { OR };
            let b = 3.5 + 2.0 * k;
            p.line_segment([c - vec2(b, 0.0), c + vec2(b, 0.0)], Stroke::new(1.6, kc));
            p.line_segment([c - vec2(0.0, b), c + vec2(0.0, b)], Stroke::new(1.6, kc));
            if re.on_hover_text("Ajouter un effet ici").clicked() {
                self.labo.ou = Some(i);
                if self.labo.famille.is_none() {
                    self.labo.famille = Some(0)
                }
            }
        }

        // Les deux bouts.
        for (q, ic, nom, niv, c) in [
            (place(0), "microphone", "Ton micro", ne, GRIS),
            (
                place(n + 1),
                v.icone.as_str(),
                "Voix finale",
                ns,
                couleur(&v.categorie),
            ),
        ] {
            p.circle_filled(q, 38.0 * e, Color32::from_rgb(0x10, 0x13, 0x1b));
            p.circle_filled(q, 32.0 * e, CARTE);
            p.circle_filled(q, 32.0 * e, voile(c, 0.16));
            arc(
                &p,
                q,
                37.0 * e,
                DEBUT,
                DEBUT + TOUR,
                Stroke::new(3.0, TRAIT),
            );
            arc(
                &p,
                q,
                37.0 * e,
                DEBUT,
                DEBUT + TOUR * ((20.0 * niv.max(1e-5).log10() + 54.0) / 54.0).clamp(0.001, 1.0),
                Stroke::new(3.0, c),
            );
            self.icone_p(
                ui,
                &p,
                ic,
                Rect::from_center_size(q, Vec2::splat(38.0 * e)),
                c,
            );
            p.text(
                q + vec2(0.0, 55.0 * e),
                Align2::CENTER_CENTER,
                nom,
                gras(14.0),
                GRIS,
            );
        }
        if n == 0 {
            p.text(
                pos2(z.center().x, place(0).y - 84.0),
                Align2::CENTER_CENTER,
                "Ajoute un premier effet avec le « + », ou tire une voix au sort.",
                texte(16.0),
                GRIS,
            );
        }

        let mut oter = None;
        for i in 0..n {
            let q = place(i + 1);
            let c0 = teinte(r.noeuds[i].modele);
            let on = r.noeuds[i].actif;
            let sel = self.labo.sel == Some(i);
            let bouge = matches!(self.labo.glisse, Some(Glisse::Bouge(k)) if k == i);
            let g = &r.noeuds[i].modele.genre.reglages()[0];
            let zone = Rect::from_center_size(q + vec2(0.0, 24.0 * e), vec2(ec - 24.0, 150.0 * e));
            let dessus = !traine && souris.is_some_and(|s| zone.contains(s) && z.contains(s));
            let montre = dessus || sel;
            let a = if bouge {
                0.25
            } else if on {
                1.0
            } else {
                0.4
            };
            let re = ui
                .interact(
                    Rect::from_center_size(q, Vec2::splat(84.0 * e)),
                    Id::unique(("pastille", i)),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(egui::CursorIcon::ResizeVertical);
            if re.dragged() {
                let d = -re.drag_delta().y + re.drag_delta().x * 0.5;
                let fin = if ui.input(|i| i.modifiers.shift) {
                    0.2
                } else {
                    1.0
                };
                if d != 0.0 {
                    let mut k = g.position(r.noeuds[i].valeurs[0]) + d * fin / 190.0;
                    if fin == 1.0 && g.min < 0.0 {
                        let zero = g.position(0.0);
                        if (k - zero).abs() < 0.004 {
                            k = zero
                        }
                    }
                    r.noeuds[i].valeurs[0] = g.valeur(k)
                }
                self.labo.sel = Some(i)
            }
            if re.clicked() {
                self.labo.sel = Some(i)
            }
            if re.double_clicked() {
                r.noeuds[i].valeurs[0] = r.noeuds[i].modele.valeurs[0]
            }
            let part = g.position(r.noeuds[i].valeurs[0]);
            let vif = re.hovered() || re.dragged();
            let k = ui.ctx().animate_bool(re.id, vif);
            let c = voile(c0, a);
            p.circle_filled(q, 46.0 * e, Color32::from_rgb(0x10, 0x13, 0x1b));
            if sel {
                p.circle_filled(q, 48.0 * e, voile(c0, 0.16));
            }
            p.circle_filled(q, 33.0 * e, CARTE2);
            p.circle_filled(q, 33.0 * e, voile(c0, a * (0.15 + 0.08 * k)));
            arc(
                &p,
                q,
                40.0 * e,
                DEBUT,
                DEBUT + TOUR,
                Stroke::new(4.0, TRAIT),
            );
            let (d, f) = if g.min < 0.0 {
                let zero = g.position(0.0);
                (zero.min(part), zero.max(part))
            } else {
                (0.0, part)
            };
            if f - d > 0.004 {
                arc(
                    &p,
                    q,
                    40.0 * e,
                    DEBUT + TOUR * d,
                    DEBUT + TOUR * f,
                    Stroke::new(4.0, c),
                )
            }
            let an = DEBUT + TOUR * part;
            p.circle_filled(
                q + vec2(an.cos(), an.sin()) * 40.0 * e,
                5.5 + k,
                if vif { PARCHEMIN } else { c },
            );
            self.icone_p(
                ui,
                &p,
                r.noeuds[i].modele.icone,
                Rect::from_center_size(q, Vec2::splat(41.0 * e)),
                voile(c0, a * (1.0 - 0.78 * k)),
            );
            if k > 0.05 {
                p.text(
                    q,
                    Align2::CENTER_CENTER,
                    g.ecrire(r.noeuds[i].valeurs[0]).replace(" demi-tons", ""),
                    gras(19.0),
                    voile(PARCHEMIN, k),
                );
            }
            if vif {
                p.text(
                    q - vec2(0.0, 58.0 * e),
                    Align2::CENTER_CENTER,
                    g.nom,
                    texte(13.5),
                    voile(PARCHEMIN, k),
                );
            }
            p.text(
                q + vec2(0.0, 55.0 * e),
                Align2::CENTER_CENTER,
                r.noeuds[i].modele.nom,
                gras(14.5),
                if on { PARCHEMIN } else { GRIS },
            );
            if montre || bouge {
                let y = q.y + 55.0 * e + 22.0;
                let gl = ui
                    .interact(
                        Rect::from_center_size(pos2(q.x - 27.0, y), Vec2::splat(25.0)),
                        Id::unique(("poignee", i)),
                        Sense::drag(),
                    )
                    .on_hover_cursor(egui::CursorIcon::Grab)
                    .on_hover_text("Glisse pour changer l'ordre");
                let mk = ui
                    .interact(
                        Rect::from_center_size(pos2(q.x, y), Vec2::splat(25.0)),
                        Id::unique(("marche", i)),
                        Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(if on {
                        "Couper cet effet"
                    } else {
                        "Rallumer cet effet"
                    });
                let co = ui
                    .interact(
                        Rect::from_center_size(pos2(q.x + 27.0, y), Vec2::splat(25.0)),
                        Id::unique(("corbeille", i)),
                        Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Enlever");
                for x in [&gl, &mk, &co] {
                    p.circle_filled(
                        x.rect.center(),
                        12.5,
                        if x.hovered() {
                            Color32::from_rgb(0x3a, 0x42, 0x57)
                        } else {
                            CARTE2
                        },
                    );
                }
                for a in 0..6 {
                    p.circle_filled(
                        gl.rect.center()
                            + vec2((a % 2) as f32 * 5.0 - 2.5, (a / 2) as f32 * 4.5 - 4.5),
                        1.4,
                        PARCHEMIN,
                    );
                }
                marche(&p, mk.rect.center(), 5.5, if on { VERT } else { ROUGE });
                self.icone_p(
                    ui,
                    &p,
                    "trash-can",
                    Rect::from_center_size(co.rect.center(), Vec2::splat(15.0)),
                    PARCHEMIN,
                );
                if gl.drag_started() {
                    self.labo.glisse = Some(Glisse::Bouge(i));
                    self.labo.sel = Some(i)
                }
                if mk.clicked() {
                    r.noeuds[i].actif = !on
                }
                if co.clicked() {
                    oter = Some(i)
                }
            }
        }
        if let Some(i) = oter {
            r.noeuds.remove(i);
            self.labo.sel = None
        }
        self.palette(ui, z, r);

        // Fin d'un glisser : on pose là où le « + » s'est allumé.
        if let Some(g) = &self.labo.glisse {
            let (m, c) = match g {
                Glisse::Pose(m) => (*m, teinte(m)),
                Glisse::Bouge(i) if *i < r.noeuds.len() => {
                    (r.noeuds[*i].modele, teinte(r.noeuds[*i].modele))
                }
                _ => {
                    self.labo.glisse = None;
                    return;
                }
            };
            if let Some(s) = souris {
                let q = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    Id::unique("fantome"),
                ));
                q.circle_filled(s, 30.0, voile(CARTE2, 0.95));
                q.circle_stroke(s, 33.0, Stroke::new(2.0, c));
                self.icone_p(
                    ui,
                    &q,
                    m.icone,
                    Rect::from_center_size(s, Vec2::splat(36.0)),
                    c,
                );
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            if !ui.input(|i| i.pointer.any_down()) {
                let bas = souris.is_some_and(|s| {
                    s.y > z.bottom() - 66.0
                        || (self.labo.famille.is_some() && s.y > z.bottom() - 346.0)
                });
                let g = self.labo.glisse.take();
                if let Some(k) = vise
                    && !bas
                    && oter.is_none()
                {
                    match g {
                        Some(Glisse::Pose(m)) => self.poser(r, m, k),
                        Some(Glisse::Bouge(i)) => {
                            let x = r.noeuds.remove(i);
                            let k = if k > i { k - 1 } else { k };
                            r.noeuds.insert(k.min(r.noeuds.len()), x);
                            self.labo.sel = Some(k)
                        }
                        None => {}
                    }
                }
            }
        }
    }
    fn poser(&mut self, r: &mut Recette, m: &'static Modele, ou: usize) {
        if r.noeuds.len() >= MAX_NOEUDS {
            self.e.dire(format!("{MAX_NOEUDS} effets au maximum"));
            return;
        }
        let k = ou.min(r.noeuds.len());
        r.noeuds.insert(k, Noeud::de(m));
        self.labo.sel = Some(k);
        self.labo.ou = None
    }

    fn palette(&mut self, ui: &mut Ui, z: Rect, r: &mut Recette) {
        let l = 58.0 * 8.0 + 20.0;
        let b = Rect::from_center_size(pos2(z.center().x, z.bottom() - 38.0), vec2(l, 54.0));
        if let Some(f) = self.labo.famille {
            let h = 262.0f32.min(z.height() - 190.0).max(150.0);
            let w = (z.width() - 28.0).min(850.0);
            let q =
                Rect::from_min_size(pos2(z.center().x - w / 2.0, b.top() - 10.0 - h), vec2(w, h));
            ui.interact(q, Id::unique("palette"), Sense::click_and_drag());
            ui.painter().rect_filled(q, 16.0, PANNEAU);
            ui.painter()
                .rect_stroke(q, 16.0, Stroke::new(1.0, TRAIT), StrokeKind::Inside);
            let mut e = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("palette-ui")
                    .max_rect(q.shrink2(vec2(18.0, 14.0)))
                    .layout(Layout::top_down(Align::Min)),
            );
            let ui = &mut e;
            let ch = plat(&self.labo.cherche);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if ch.is_empty() {
                        FAMILLES[f].nom()
                    } else {
                        "Résultats"
                    })
                    .font(titre(18.0))
                    .color(if ch.is_empty() { TEINTES[f] } else { PARCHEMIN }),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.labo.cherche)
                            .background_color(CARTE)
                            .hint_text("Rechercher un effet")
                            .desired_width(210.0)
                            .margin(Margin::symmetric(12, 7)),
                    );
                })
            });
            ui.add_space(4.0);
            let l: Vec<&'static Modele> = MODELES
                .iter()
                .filter(|m| {
                    if ch.is_empty() {
                        m.famille == FAMILLES[f]
                    } else {
                        plat(m.nom).contains(&ch) || plat(m.description).contains(&ch)
                    }
                })
                .collect();
            if l.is_empty() {
                ui.label(RichText::new("Aucun effet ne correspond.").color(GRIS));
            }
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    let n = ((ui.available_width() - 6.0) / 98.0).floor().max(1.0) as usize;
                    let w = (ui.available_width() - 6.0) / n as f32;
                    for rang in l.chunks(n) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            for m in rang {
                                let (q, re) =
                                    ui.allocate_exact_size(vec2(w, 92.0), Sense::click_and_drag());
                                if !ui.is_rect_visible(q) {
                                    continue;
                                }
                                let re = re.on_hover_cursor(egui::CursorIcon::PointingHand);
                                let k = ui.ctx().animate_bool(re.id, re.hovered());
                                let c = teinte(m);
                                let o = pos2(q.center().x, q.top() + 35.0);
                                ui.painter().circle_filled(o, 29.0 + 2.0 * k, CARTE2);
                                ui.painter().circle_filled(
                                    o,
                                    29.0 + 2.0 * k,
                                    voile(c, 0.12 + 0.12 * k),
                                );
                                self.icone(
                                    ui,
                                    m.icone,
                                    Rect::from_center_size(o, Vec2::splat(36.0 + 3.0 * k)),
                                    c,
                                );
                                let g = ui.painter().layout(
                                    m.nom.into(),
                                    texte(13.5),
                                    PARCHEMIN,
                                    w - 6.0,
                                );
                                let g = if g.rows.len() > 1 {
                                    ui.painter().layout(m.nom.into(), texte(12.0), PARCHEMIN, w)
                                } else {
                                    g
                                };
                                ui.painter().galley(
                                    pos2(q.center().x - g.size().x / 2.0, q.top() + 68.0),
                                    g,
                                    PARCHEMIN,
                                );
                                if re.drag_started() {
                                    self.labo.glisse = Some(Glisse::Pose(m))
                                }
                                if re.on_hover_text(m.description).clicked() {
                                    let k = self.labo.ou.unwrap_or(r.noeuds.len());
                                    self.poser(r, m, k)
                                }
                            }
                        });
                    }
                });
        }
        ui.interact(b, Id::unique("barre-palette"), Sense::click());
        ui.painter().rect_filled(b, 27.0, PANNEAU);
        ui.painter()
            .rect_stroke(b, 27.0, Stroke::new(1.0, TRAIT), StrokeKind::Inside);
        for i in 0..8 {
            let c = pos2(b.left() + 39.0 + 58.0 * i as f32, b.center().y);
            let re = ui
                .interact(
                    Rect::from_center_size(c, vec2(54.0, 46.0)),
                    Id::unique(("famille", i)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let ici = self.labo.famille == Some(i);
            let (ic, nom, t) = if i < 7 {
                (FAMILLES[i].icone(), FAMILLES[i].nom(), TEINTES[i])
            } else {
                (
                    "perspective-dice-six-faces-random",
                    "Voix au hasard",
                    PARCHEMIN,
                )
            };
            if ici || re.hovered() {
                ui.painter()
                    .circle_filled(c, 22.0, voile(t, if ici { 0.24 } else { 0.12 }));
            }
            self.icone(
                ui,
                ic,
                Rect::from_center_size(c, Vec2::splat(27.0)),
                if ici || re.hovered() {
                    t
                } else {
                    voile(t, 0.75)
                },
            );
            if re.on_hover_text(nom).clicked() {
                if i < 7 {
                    self.labo.famille = if ici { None } else { Some(i) };
                    self.labo.cherche.clear()
                } else {
                    *r = Recette {
                        gain: 0.0,
                        ..self.semer()
                    };
                    self.labo.sel = None
                }
            }
        }
    }

    /// Panneau de droite : l'effet choisi, sinon la voix elle-même.
    pub fn fiche_labo(&mut self, ui: &mut Ui) {
        let v = self.e.courante();
        let mut r = v.recette.clone();
        let sel = self
            .labo
            .sel
            .filter(|i| *i < r.noeuds.len() && self.labo.voix == v.id);
        let mut oter = false;
        let mut copier = false;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| { ui.set_width(ui.available_width() - 6.0);
            if let Some(i) = sel {
                let n = &mut r.noeuds[i]; let m = n.modele; let c = teinte(m); let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 92.0), Sense::hover()); ui.painter().circle_filled(q.center(), 40.0, voile(c, 0.18)); self.icone(ui, m.icone, Rect::from_center_size(q.center(), Vec2::splat(54.0)), c);
                ui.vertical_centered(|ui| { ui.label(RichText::new(m.nom).font(titre(20.0))); ui.label(RichText::new(m.description).color(GRIS)) }); ui.add_space(8.0);
                ui.push_id(("effet", i, m.id), |ui| { for (k, g) in m.genre.reglages().iter().enumerate() { reglette(ui, g, &mut n.valeurs[k], m.valeurs[k]); ui.add_space(2.0) } ui.separator();
                    if m.genre.se_dose() { const D: Reglage = Reglage { cle: "", nom: "Dosage", min: 0.0, max: 1.0, defaut: 1.0, unite: Unite::Part, aide: "Mélange avec le son d'avant cet effet" }; reglette(ui, &D, &mut n.dosage, 1.0); }
                    if !m.genre.de_gorge() && m.genre != Genre::Volume { const V: Reglage = Reglage { cle: "", nom: "Volume en sortie", min: -24.0, max: 24.0, defaut: 0.0, unite: Unite::Decibels, aide: "" }; reglette(ui, &V, &mut n.volume, 0.0); } });
                ui.add_space(8.0); ui.horizontal_wrapped(|ui| { if self.bouton(ui, "", if n.actif { "Couper" } else { "Rallumer" }, false).clicked() { n.actif = !n.actif } if self.bouton(ui, "", "Dupliquer", false).clicked() { copier = true } if self.bouton(ui, "", "Enlever", false).clicked() { oter = true } });
                if m.genre.de_gorge() { ui.add_space(4.0); ui.label(RichText::new("Les effets de gorge et les personnages agissent ensemble, à la place du premier de la chaîne.").font(texte(13.5)).color(GRIS)); }
            } else {
                let c = couleur(&v.categorie); let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 112.0), Sense::hover()); ui.painter().circle_filled(q.center(), 48.0, voile(c, 0.18)); self.icone(ui, &v.icone, Rect::from_center_size(q.center(), Vec2::splat(66.0)), c); let mienne = v.categorie == MES_VOIX;
                ui.vertical_centered(|ui| { ui.label(RichText::new(&v.nom).font(titre(20.0))); if !v.description.is_empty() { ui.label(RichText::new(&v.description).color(GRIS)); } }); ui.add_space(8.0);
                const V: Reglage = Reglage { cle: "", nom: "Volume de la voix", min: -24.0, max: 24.0, defaut: 0.0, unite: Unite::Decibels, aide: "" }; reglette(ui, &V, &mut r.gain, 0.0); ui.add_space(8.0);
                for l in ["Tourne une pastille pour la régler, clique dessus pour tout voir.", "Le « + » ajoute un effet à cet endroit.", "Active « M'écouter » en bas pour t'entendre en direct."] { ui.label(RichText::new(l).color(GRIS)); } ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| { if self.bouton(ui, "", "Partir de zéro", false).on_hover_text("Nouvelle voix vide").clicked() { self.e.ajouter_voix(Voix { nom: "Nouvelle voix".into(), description: "Créée dans le Labo".into(), ..Default::default() }); let v = self.e.courante(); self.fen = Fenetre::Renommer(v.id, v.nom) } if mienne && self.bouton(ui, "", "Proposer à tous", false).clicked() { self.fen = self.proposer(&v) } if mienne && self.bouton(ui, "", "Renommer", false).clicked() { self.fen = Fenetre::Renommer(v.id.clone(), v.nom.clone()) } });
                if mienne { ui.add_space(8.0); ui.label(RichText::new("Icône").font(gras(15.5))); ui.horizontal_wrapped(|ui| { ui.spacing_mut().item_spacing = vec2(4.0, 4.0); let mut l: Vec<String> = self.e.livrees.iter().map(|x| x.icone.clone()).collect(); l.sort(); l.dedup(); for i in l { let (q, re) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click()); if !ui.is_rect_visible(q) { continue } let ici = i == v.icone; ui.painter().rect_filled(q, 8.0, if ici { voile(OR, 0.3) } else if re.hovered() { TRAIT } else { CARTE2 }); self.icone(ui, &i, q.shrink(5.0), if ici { OR } else { PARCHEMIN }); if re.clicked() { if let Some(x) = self.e.r().mes_voix.iter_mut().find(|x| x.id == v.id) { x.icone = i } self.e.sauver() } } }); }
            }
        });
        if self.e.courante().id != v.id {
            return;
        }
        if let Some(i) = sel {
            if oter {
                r.noeuds.remove(i);
                self.labo.sel = None
            } else if copier && r.noeuds.len() < MAX_NOEUDS {
                let n = r.noeuds[i];
                r.noeuds.insert(i + 1, n);
                self.labo.sel = Some(i + 1)
            }
        }
        self.changer(ui, &v.recette, r)
    }

    /// Les boutons principaux d'une voix, pour la page Voix.
    pub fn boutons_rapides(&mut self, ui: &mut Ui, r: &mut Recette) {
        for (i, n) in r.noeuds.iter_mut().filter(|n| n.actif).take(5).enumerate() {
            ui.push_id(("rapide", i), |ui| {
                let g = &n.modele.genre.reglages()[0];
                let g = Reglage {
                    nom: n.modele.nom,
                    aide: n.modele.description,
                    ..*g
                };
                reglette(ui, &g, &mut n.valeurs[0], n.modele.valeurs[0])
            });
        }
    }
}
