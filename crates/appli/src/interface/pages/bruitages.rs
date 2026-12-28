//! La page Bruitages : les sons livrés et ceux qu'on ajoute.
use super::raccourci_court;
use crate::{
    coeur::Ordre,
    etat::{Action, Etat},
    interface::{
        Contexte,
        cadrans::Glissiere,
        composants::{Bouton, carre, puce},
        fenetres::{Cible, Fenetre},
        icones,
        theme::{CARTE, CARTE_CLAIRE, GRIS, NUIT, OR, PARCHEMIN, VIOLET, gras, texte, voile},
    },
    sons,
};
use eframe::egui::{
    Align, Button, CursorIcon, Id, Layout, Rect, RichText, ScrollArea, Sense, Ui, UiBuilder, pos2,
    vec2,
};
use runavox_moteur::genres::{Reglage, Unite};
use std::sync::Arc;

const ECART: f32 = 12.0;
const VOLUME: Reglage = Reglage {
    cle: "",
    nom: "Volume",
    min: 0.0,
    max: 1.5,
    defaut: 1.0,
    unite: Unite::Part,
    aide: "",
};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Filtre {
    #[default]
    Tous,
    Miens,
    Categorie(&'static str),
}

impl Filtre {
    fn nom(self) -> &'static str {
        match self {
            Self::Tous => "Tous",
            Self::Miens => "Mes sons",
            Self::Categorie(nom) => nom,
        }
    }
}

/// Un bruitage à l'écran, livré ou ajouté.
struct Tuile {
    id: String,
    nom: String,
    icone: &'static str,
    mien: bool,
}

#[derive(Default)]
pub struct PageBruitages {
    filtre: Filtre,
}

impl PageBruitages {
    pub fn afficher(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        super::entete(ui, "Bruitages", |ui| {
            let ajouter = Bouton::new("Ajouter des sons").important();
            if ajouter.afficher(ui, &contexte.icones).clicked() {
                parcourir(contexte.etat.clone());
            }
            let arreter = Bouton::new("Tout arrêter").afficher(ui, &contexte.icones);
            if arreter.clicked() {
                contexte.etat.faire(&Action::StopSons, true);
            }
        });
        let aide = "Clique pour jouer : le jeu et toi l'entendez. Glisse tes mp3, wav, ogg, flac \
                    ou m4a dans la fenêtre pour les ajouter.";
        ui.label(RichText::new(aide).color(GRIS));
        self.filtres(ui);
        ui.add_space(4.0);
        grille(ui, contexte, &self.tuiles(&contexte.etat));
    }

    fn filtres(&mut self, ui: &mut Ui) {
        let tous = [Filtre::Tous, Filtre::Miens]
            .into_iter()
            .chain(sons::CATEGORIES.into_iter().map(Filtre::Categorie));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for filtre in tous {
                if puce(ui, filtre.nom(), self.filtre == filtre, OR) {
                    self.filtre = filtre;
                }
            }
        });
    }

    fn tuiles(&self, etat: &Etat) -> Vec<Tuile> {
        let mut tuiles = vec![];
        if matches!(self.filtre, Filtre::Tous | Filtre::Miens) {
            tuiles.extend(etat.r().sons.iter().map(|son| Tuile {
                id: son.id.clone(),
                nom: son.nom.clone(),
                icone: icones::NOTES,
                mien: true,
            }));
        }
        let voulu = |categorie| match self.filtre {
            Filtre::Tous => true,
            Filtre::Miens => false,
            Filtre::Categorie(nom) => categorie == nom,
        };
        let livres = sons::LIVRES.iter().filter(|bruit| voulu(bruit.cat));
        tuiles.extend(livres.map(|bruit| Tuile {
            id: bruit.id.into(),
            nom: bruit.nom.into(),
            icone: bruit.icone,
            mien: false,
        }));
        tuiles
    }
}

fn grille(ui: &mut Ui, contexte: &mut Contexte, tuiles: &[Tuile]) {
    let en_cours = contexte.etat.lire(&contexte.etat.partage.jouent);
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let largeur = ui.available_width() - 8.0;
        let colonnes = ((largeur + ECART) / 262.0).floor().max(1.0);
        let taille = vec2((largeur - ECART * (colonnes - 1.0)) / colonnes, 112.0);
        for rangee in tuiles.chunks(colonnes as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ECART;
                for tuile in rangee {
                    let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
                    if !ui.is_rect_visible(cadre) {
                        continue;
                    }
                    let avancement = en_cours.iter().find(|(id, _)| *id == tuile.id);
                    jouable(
                        ui,
                        contexte,
                        tuile,
                        cadre,
                        avancement.map(|(_, part)| *part),
                    );
                    outils(ui, contexte, tuile, cadre);
                }
            });
            ui.add_space(4.0);
        }
    });
}

/// Le haut de la tuile : on clique, ça joue.
fn jouable(ui: &Ui, contexte: &Contexte, tuile: &Tuile, cadre: Rect, avancement: Option<f32>) {
    let haut = cadre.with_max_y(cadre.top() + 62.0);
    let reponse = ui
        .interact(haut, Id::unique(("son", &tuile.id)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let vive = reponse.hovered() || avancement.is_some();
    let couleur = if avancement.is_some() { OR } else { VIOLET };
    let peintre = ui.painter();
    peintre.rect_filled(cadre, 12.0, if vive { CARTE_CLAIRE } else { CARTE });
    if let Some(part) = avancement {
        let depart = pos2(cadre.left() + 12.0, haut.bottom() - 4.0);
        let trait_ = vec2((cadre.width() - 24.0) * part, 3.0);
        peintre.rect_filled(Rect::from_min_size(depart, trait_), 2.0, OR);
    }
    let centre = pos2(cadre.left() + 34.0, haut.center().y);
    peintre.circle_filled(centre, 21.0, voile(couleur, 0.16));
    contexte
        .icones
        .peindre(peintre, tuile.icone, carre(centre, 26.0), couleur);
    let nom = peintre.layout(
        tuile.nom.clone(),
        gras(16.0),
        PARCHEMIN,
        cadre.width() - 78.0,
    );
    let coin = pos2(cadre.left() + 64.0, haut.center().y - nom.size().y / 2.0);
    peintre.galley(coin, nom, PARCHEMIN);
    if reponse.clicked() {
        contexte.etat.jouer(&tuile.id);
    }
}

/// Le bas de la tuile : boucle, raccourci, suppression et volume.
fn outils(ui: &mut Ui, contexte: &mut Contexte, tuile: &Tuile, cadre: Rect) {
    let bas = Rect::from_min_max(cadre.min + vec2(12.0, 68.0), cadre.max - vec2(10.0, 8.0));
    let mut enfant = ui.new_child(
        UiBuilder::new()
            .id_salt(&tuile.id)
            .max_rect(bas)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let ui = &mut enfant;
    ui.spacing_mut().item_spacing.x = 5.0;
    ui.spacing_mut().button_padding = vec2(8.0, 4.0);
    boucle(ui, &contexte.etat, &tuile.id);
    raccourci_court(ui, contexte, &Action::Son(tuile.id.clone()));
    if tuile.mien {
        let croix = RichText::new("×").font(gras(15.0)).color(GRIS);
        let reponse = ui.add(Button::new(croix).fill(CARTE_CLAIRE));
        if reponse.on_hover_text("Supprimer ce son").clicked() {
            contexte.fenetre = Some(Fenetre::Supprimer {
                cible: Cible::Son(tuile.id.clone()),
                nom: tuile.nom.clone(),
            });
        }
    }
    if ui.available_width() > 30.0 {
        volume(ui, &contexte.etat, &tuile.id);
    }
}

fn boucle(ui: &mut Ui, etat: &Etat, id: &str) {
    let inverse = etat.r().boucles.iter().any(|b| b == id);
    // Les ambiances tournent d'office : le réglage retient ce qui change de l'habitude.
    let tourne = inverse != id.starts_with("l-");
    let (encre, fond) = if tourne {
        (NUIT, OR)
    } else {
        (GRIS, CARTE_CLAIRE)
    };
    let texte = RichText::new("Boucle").font(texte(14.0)).color(encre);
    let reponse = ui.add(Button::new(texte).fill(fond));
    if !reponse
        .on_hover_text("Tourne jusqu'au prochain clic")
        .clicked()
    {
        return;
    }
    {
        let mut reglages = etat.r();
        if inverse {
            reglages.boucles.retain(|b| b != id);
        } else {
            reglages.boucles.push(id.into());
        }
    }
    if tourne {
        etat.ordre(Ordre::Arreter(Some(id.into())));
    }
    etat.sauver();
}

fn volume(ui: &mut Ui, etat: &Etat, id: &str) {
    let actuel = etat.r().vol_son.get(id).copied();
    let mut position = VOLUME.position(actuel.unwrap_or(VOLUME.defaut));
    let glissiere = Glissiere::pour(&VOLUME, VOLUME.defaut);
    let reponse = glissiere.afficher(ui, &mut position);
    if reponse.on_hover_text("Volume de ce son").changed() {
        let volume = VOLUME.valeur(position);
        etat.r().vol_son.insert(id.into(), volume);
        let id = id.into();
        etat.ordre(Ordre::Volume { id, volume });
        etat.sauver();
    }
}

#[cfg(windows)]
fn parcourir(etat: Arc<Etat>) {
    std::thread::spawn(move || {
        let choisis = rfd::FileDialog::new()
            .set_title("Ajouter des sons")
            .add_filter("Sons", &["mp3", "wav", "ogg", "flac", "m4a", "aac"])
            .pick_files();
        if let Some(fichiers) = choisis {
            etat.ajouter_sons(fichiers);
        }
    });
}
#[cfg(not(windows))]
fn parcourir(_: Arc<Etat>) {}
