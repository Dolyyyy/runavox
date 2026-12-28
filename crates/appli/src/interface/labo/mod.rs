//! Le Labo : la voix est une chaîne posée sur une toile, du micro à la voix finale. On ajoute
//! des pastilles, on tourne leur bouton, on les déplace, on les coupe.
mod bouts;
mod cable;
mod disposition;
mod fiche;
mod historique;
mod mouvement;
mod palette;
mod pastille;
mod toile;
mod voisins;

use super::{
    Contexte,
    composants::{Bouton, outil},
    fenetres::Fenetre,
    icones,
    lecteur::ecoute,
    theme::{BLEU, CUIVRE, OR, ROSE, TURQUOISE, VERT, VIOLET, couleur_categorie, texte, titre},
};
use crate::{
    noeuds::{Famille, MAX_NOEUDS, Modele, Noeud, Recette},
    voix::{self, Categorie, Voix},
};
use eframe::egui::{Align, Color32, Key, Label, Layout, Rect, RichText, Sense, Ui, pos2};
use historique::Historique;
use mouvement::Mouvement;

/// Une couleur par famille d'effets.
fn teinte(famille: Famille) -> Color32 {
    match famille {
        Famille::Personnages => OR,
        Famille::Gorge => ROSE,
        Famille::Creatures => VERT,
        Famille::Matiere => CUIVRE,
        Famille::Lieux => BLEU,
        Famille::Ambiances => TURQUOISE,
        Famille::Tonalite => VIOLET,
    }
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
    pub(super) famille: Option<Famille>,
    recherche: String,
    glisse: Option<Glisse>,
    /// Le bouton qu'on tourne a été pris par le point de son cadran.
    en_rond: bool,
    mouvement: Mouvement,
    historique: Historique,
    /// Défilement de la toile, négatif vers le bas.
    defilement: f32,
    tirages: u32,
}

impl Labo {
    #[cfg(not(windows))]
    pub(super) fn montrer(&mut self, voix: &str, pastille: usize) {
        self.ouvrir(voix);
        self.selection = Some(pastille);
    }

    #[cfg(not(windows))]
    pub(super) fn defiler_en_bas(&mut self, voix: &str) {
        self.ouvrir(voix);
        self.defilement = f32::MIN;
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

    fn ouvrir(&mut self, voix: &str) {
        *self = Self {
            voix: voix.into(),
            famille: self.famille,
            tirages: self.tirages,
            ..Self::default()
        };
    }

    /// Repart de zéro quand la voix a changé, et oublie une sélection qui n'existe plus.
    fn suivre(&mut self, voix: &Voix) {
        if self.voix != voix.id {
            self.ouvrir(&voix.id);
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
        let mienne = voix.categorie == Categorie::MesVoix;
        let modifiee = contexte.etat.r().reglees.contains_key(&voix.id);
        let origine = match (mienne, modifiee) {
            (true, _) => "à toi",
            (false, true) => "voix livrée, modifiée",
            (false, false) => "voix livrée",
        };
        ui.horizontal(|ui| {
            // Les boutons de droite passent avant un nom trop long.
            let place = (ui.available_width() - 260.0).max(80.0);
            let nom = RichText::new(&voix.nom).font(titre(26.0));
            let nom = ui.scope(|ui| {
                ui.set_max_width(place);
                ui.add(Label::new(nom).truncate())
            });
            if place - nom.response.rect.width() > 140.0 {
                let couleur = couleur_categorie(voix.categorie);
                ui.label(RichText::new(origine).font(texte(15.0)).color(couleur));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.outils_de_l_entete(ui, contexte, voix);
            })
        });
    }

    fn outils_de_l_entete(&mut self, ui: &mut Ui, contexte: &mut Contexte, voix: &Voix) {
        let nom = if ui.available_width() > 330.0 {
            "Enregistrer la voix"
        } else {
            "Enregistrer"
        };
        let enregistrer = Bouton::new(nom)
            .icone(icones::ENREGISTRER)
            .important()
            .afficher(ui, &contexte.icones);
        if enregistrer
            .on_hover_text("La garde dans « Mes voix »")
            .clicked()
        {
            enregistrer_copie(contexte, voix);
        }
        let aide = "Copie un code à coller dans Discord";
        if outil(ui, &contexte.icones, icones::PARTAGER, aide).clicked() {
            ui.ctx().copy_text(voix::vers_code(voix));
            contexte.etat.dire("Code copié, colle-le dans Discord");
        }
        let (annulable, refaisable) = (
            self.historique.peut_annuler(),
            self.historique.peut_refaire(),
        );
        for (utilisable, icone, aide, refaire) in [
            (refaisable, icones::REFAIRE, "Refaire (Ctrl+Y)", true),
            (annulable, icones::ANNULER, "Annuler (Ctrl+Z)", false),
        ] {
            let bouton = |ui: &mut Ui| outil(ui, &contexte.icones, icone, aide);
            if ui.add_enabled_ui(utilisable, bouton).inner.clicked() {
                self.revenir(contexte, refaire);
            }
        }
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
    let nom = if voix.categorie == Categorie::MesVoix {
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
