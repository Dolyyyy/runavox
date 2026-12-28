//! Le Labo : la voix est une chaîne posée sur une toile, du micro à la voix finale. On ajoute
//! des pastilles, on tourne leur bouton, on les déplace, on les coupe.
mod cable;
mod disposition;
mod fiche;
mod historique;
mod palette;
mod pastille;
mod toile;

use super::{
    Contexte,
    composants::Bouton,
    fenetres::Fenetre,
    icones,
    lecteur::ecoute,
    theme::{BLEU, CUIVRE, OR, ROSE, TURQUOISE, VERT, VIOLET, couleur_categorie, texte, titre},
};
use crate::{
    noeuds::{FAMILLES, MAX_NOEUDS, Modele, Noeud, Recette},
    voix::{self, MES_VOIX, Voix},
};
use eframe::egui::{Align, Color32, Key, Layout, Rect, RichText, Sense, Ui, pos2};
use historique::Historique;

/// Une couleur par famille d'effets, dans l'ordre de `FAMILLES`.
const TEINTES: [Color32; FAMILLES.len()] = [OR, ROSE, VERT, CUIVRE, BLEU, TURQUOISE, VIOLET];

fn teinte(modele: &Modele) -> Color32 {
    TEINTES[modele.famille]
}

/// Ce qu'on est en train de glisser sur la toile.
enum Glisse {
    /// Un effet pris dans la palette.
    Nouveau(&'static Modele),
    /// Une pastille déjà posée, par sa position dans la chaîne.
    Deplace(usize),
}

#[derive(Default)]
pub struct Labo {
    /// Voix à laquelle tout ce qui suit se rapporte.
    voix: String,
    selection: Option<usize>,
    /// Endroit choisi avec un « + » pour le prochain effet.
    insertion: Option<usize>,
    /// Famille ouverte dans la palette.
    pub(super) famille: Option<usize>,
    recherche: String,
    glisse: Option<Glisse>,
    historique: Historique,
    /// Défilement de la toile, négatif vers le bas.
    defilement: f32,
    tirages: u32,
}

impl Labo {
    #[cfg(not(windows))]
    pub(super) fn montrer(&mut self, pastille: usize) {
        self.selection = Some(pastille);
    }

    pub(super) fn afficher(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        let voix = contexte.etat.courante();
        self.suivre(&voix);
        let mut recette = voix.recette.clone();
        let libre = contexte.fenetre.is_none() && !ui.ctx().egui_wants_keyboard_input();
        if libre && self.clavier(ui, contexte, &mut recette) {
            return;
        }
        self.entete(ui, contexte, &voix);
        // Un bouton de l'en-tête a pu changer la voix : on redessine à l'image suivante.
        let actuelle = contexte.etat.courante();
        if actuelle.id != voix.id || actuelle.recette != voix.recette {
            return;
        }
        ui.add_space(4.0);
        let place = ui.available_rect_before_wrap();
        let toile = Rect::from_min_max(place.min, pos2(place.right() - 4.0, place.bottom() - 6.0));
        ui.allocate_rect(toile, Sense::hover());
        self.toile(ui, contexte, toile, &voix, &mut recette);
        self.changer(ui, contexte, &voix.recette, recette);
    }

    /// Repart de zéro quand la voix a changé, et oublie une sélection qui n'existe plus.
    fn suivre(&mut self, voix: &Voix) {
        if self.voix != voix.id {
            *self = Self {
                voix: voix.id.clone(),
                famille: self.famille,
                tirages: self.tirages,
                ..Self::default()
            };
        }
        let taille = voix.recette.noeuds.len();
        self.selection = self.selection.filter(|i| *i < taille);
    }

    /// Raccourcis du Labo. Vrai si la voix vient d'être remplacée.
    fn clavier(&mut self, ui: &Ui, contexte: &Contexte, recette: &mut Recette) -> bool {
        let (annuler, refaire, enlever) = ui.input(|entrees| {
            let commande = entrees.modifiers.command;
            (
                commande && entrees.key_pressed(Key::Z),
                commande && entrees.key_pressed(Key::Y),
                entrees.key_pressed(Key::Delete),
            )
        });
        if annuler || refaire {
            self.revenir(contexte, refaire);
            return true;
        }
        if enlever && let Some(i) = self.selection.take() {
            recette.noeuds.remove(i);
        }
        false
    }

    fn entete(&mut self, ui: &mut Ui, contexte: &mut Contexte, voix: &Voix) {
        let mienne = voix.categorie == MES_VOIX;
        let modifiee = contexte.etat.r().reglees.contains_key(&voix.id);
        let origine = match (mienne, modifiee) {
            (true, _) => "à toi",
            (false, true) => "voix livrée, modifiée",
            (false, false) => "voix livrée",
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(&voix.nom).font(titre(26.0)));
            let couleur = couleur_categorie(&voix.categorie);
            ui.label(RichText::new(origine).font(texte(15.0)).color(couleur));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let enregistrer = Bouton::new("Enregistrer la voix")
                    .icone(icones::ENREGISTRER)
                    .important()
                    .afficher(ui, &contexte.icones);
                if enregistrer
                    .on_hover_text("La garde dans « Mes voix »")
                    .clicked()
                {
                    enregistrer_copie(contexte, voix);
                }
                let partager = Bouton::new("Partager")
                    .icone(icones::PARTAGER)
                    .afficher(ui, &contexte.icones);
                if partager
                    .on_hover_text("Copie un code à coller dans Discord")
                    .clicked()
                {
                    ui.ctx().copy_text(voix::vers_code(voix));
                    contexte.etat.dire("Code copié, colle-le dans Discord");
                }
                if self.historique.peut_annuler() {
                    let annuler = Bouton::new("Annuler")
                        .icone(icones::ANNULER)
                        .afficher(ui, &contexte.icones);
                    if annuler.on_hover_text("Ctrl+Z").clicked() {
                        self.revenir(contexte, false);
                    }
                }
                if modifiee && !mienne {
                    let retablir = Bouton::new("Rétablir").afficher(ui, &contexte.icones);
                    if retablir
                        .on_hover_text("Remet la voix comme à l'origine")
                        .clicked()
                    {
                        contexte.etat.retablir();
                        self.voix.clear();
                    }
                }
            })
        });
    }

    /// Applique une nouvelle chaîne et garde l'ancienne pour « Annuler ».
    fn changer(&mut self, ui: &Ui, contexte: &Contexte, avant: &Recette, apres: Recette) {
        if *avant == apres {
            return;
        }
        let heure = ui.input(|entrees| entrees.time);
        self.historique.noter(avant, &apres, heure);
        contexte.etat.retoucher(apres);
        ecoute::faire_entendre(&contexte.etat);
    }

    fn revenir(&mut self, contexte: &Contexte, refaire: bool) {
        let actuelle = contexte.etat.courante().recette;
        let voulue = if refaire {
            self.historique.refaire(actuelle)
        } else {
            self.historique.annuler(actuelle)
        };
        if let Some(recette) = voulue {
            self.selection = None;
            contexte.etat.retoucher(recette);
            ecoute::faire_entendre(&contexte.etat);
        }
    }

    fn poser(
        &mut self,
        contexte: &Contexte,
        recette: &mut Recette,
        modele: &'static Modele,
        endroit: usize,
    ) {
        if recette.noeuds.len() >= MAX_NOEUDS {
            let plein = format!("{MAX_NOEUDS} effets au maximum");
            contexte.etat.dire(plein);
            return;
        }
        let endroit = endroit.min(recette.noeuds.len());
        recette.noeuds.insert(endroit, Noeud::de(modele));
        self.selection = Some(endroit);
        self.insertion = None;
    }

    /// Une chaîne tirée au sort.
    fn tirer(&mut self) -> Recette {
        self.tirages += 1;
        let horloge = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(7, |depuis| depuis.subsec_nanos());
        // Xorshift : zéro y resterait zéro, d'où le bit forcé.
        let mut graine = (horloge ^ self.tirages.wrapping_mul(0x9E37_79B9)) | 1;
        Recette::au_hasard(&mut || {
            graine ^= graine << 13;
            graine ^= graine >> 17;
            graine ^= graine << 5;
            graine as f32 / u32::MAX as f32
        })
    }
}

fn enregistrer_copie(contexte: &mut Contexte, voix: &Voix) {
    let nom = if voix.categorie == MES_VOIX {
        voix.nom.clone()
    } else {
        format!("{} (à moi)", voix.nom)
    };
    contexte.etat.ajouter_voix(Voix {
        nom: nom.chars().take(32).collect(),
        ..voix.clone()
    });
    contexte.fenetre = Some(Fenetre::renommer(&contexte.etat.courante()));
}
