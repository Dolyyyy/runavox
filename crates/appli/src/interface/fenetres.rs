//! Les petites fenêtres posées par-dessus la page. Une seule à la fois.
use super::{
    Contexte,
    composants::Bouton,
    icones::{self, Icones},
    theme::{GRIS, PANNEAU, ROUGE, TRAIT, VERT, titre},
};
use crate::{
    communaute,
    etat::Etat,
    voix::{self, Categorie, Voix},
};
use eframe::egui::{
    self, ComboBox, Frame, Id, Key, Margin, Modal, OpenUrl, RichText, Stroke, TextEdit, TextStyle,
    Ui,
};

pub enum Fenetre {
    Coller {
        code: String,
    },
    Renommer {
        id: String,
        nom: String,
    },
    Supprimer {
        cible: Cible,
        nom: String,
    },
    Proposer {
        id: String,
        pseudo: String,
        categorie: Categorie,
    },
}

pub enum Cible {
    Voix(String),
    Son(String),
}

/// Ce que devient la fenêtre après cette image.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Suite {
    Rester,
    Fermer,
}

impl Suite {
    fn fermer_si(ferme: bool) -> Self {
        if ferme { Self::Fermer } else { Self::Rester }
    }
}

impl Fenetre {
    pub fn renommer(voix: &Voix) -> Self {
        Self::Renommer {
            id: voix.id.clone(),
            nom: voix.nom.clone(),
        }
    }

    pub fn proposer(etat: &Etat, voix: &Voix) -> Self {
        Self::Proposer {
            id: voix.id.clone(),
            pseudo: etat.r().pseudo.clone(),
            categorie: Categorie::Creatures,
        }
    }

    fn contenu(&mut self, ui: &mut Ui, etat: &Etat, icones: &Icones) -> Suite {
        match self {
            Self::Coller { code } => coller(ui, etat, icones, code),
            Self::Renommer { id, nom } => renommer(ui, etat, icones, id, nom),
            Self::Supprimer { cible, nom } => supprimer(ui, etat, icones, cible, nom),
            Self::Proposer {
                id,
                pseudo,
                categorie,
            } => proposer(ui, etat, icones, id, pseudo, categorie),
        }
    }
}

pub fn afficher(ctx: &egui::Context, contexte: &mut Contexte) {
    let Some(mut fenetre) = contexte.fenetre.take() else {
        return;
    };
    let cadre = Frame::new()
        .fill(PANNEAU)
        .stroke(Stroke::new(1.0, TRAIT))
        .corner_radius(16)
        .inner_margin(Margin::same(22));
    let montree = Modal::new(Id::unique("fenetre"))
        .frame(cadre)
        .show(ctx, |ui| {
            ui.set_width(440.0);
            fenetre.contenu(ui, &contexte.etat, &contexte.icones)
        });
    if montree.inner == Suite::Rester && !montree.should_close() {
        contexte.fenetre = Some(fenetre);
    }
}

fn entete(ui: &mut Ui, texte: impl Into<String>) {
    ui.label(RichText::new(texte).font(titre(20.0)));
}

fn champ(ui: &mut Ui, saisie: &mut String) -> egui::Response {
    ui.add(
        TextEdit::singleline(saisie)
            .char_limit(32)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 8)),
    )
}

/// Les deux boutons du bas : lequel a été cliqué ?
fn choisir(ui: &mut Ui, icones: &Icones, oui: Bouton<'_>, non: &str) -> Option<bool> {
    ui.horizontal(|ui| {
        let accepte = oui.important().afficher(ui, icones).clicked();
        let refuse = Bouton::new(non).afficher(ui, icones).clicked();
        accepte.then_some(true).or(refuse.then_some(false))
    })
    .inner
}

fn coller(ui: &mut Ui, etat: &Etat, icones: &Icones, code: &mut String) -> Suite {
    entete(ui, "Ajouter une voix reçue");
    let aide = "Colle ici le code qui commence par RVX2- (ou RVX1-).";
    ui.label(RichText::new(aide).color(GRIS));
    let zone = TextEdit::multiline(code)
        .desired_rows(4)
        .desired_width(f32::INFINITY)
        .font(TextStyle::Monospace);
    ui.add(zone).request_focus();
    let voix = voix::depuis_code(code);
    if !code.trim().is_empty() {
        let (texte, couleur) = match &voix {
            Some(voix) => (format!("Voix trouvée : {}", voix.nom), VERT),
            None => (
                "Ce code n'est pas valable. Vérifie qu'il est copié en entier.".into(),
                ROUGE,
            ),
        };
        ui.label(RichText::new(texte).color(couleur));
    }
    match (choisir(ui, icones, Bouton::new("Ajouter"), "Annuler"), voix) {
        (Some(true), Some(voix)) => {
            etat.dire(format!("{} ajoutée à tes voix", voix.nom));
            etat.ajouter_voix(voix);
            Suite::Fermer
        }
        (Some(false), _) => Suite::Fermer,
        (Some(true) | None, _) => Suite::Rester,
    }
}

fn renommer(ui: &mut Ui, etat: &Etat, icones: &Icones, id: &str, nom: &mut String) -> Suite {
    entete(ui, "Nom de la voix");
    let saisie = champ(ui, nom);
    let valide = saisie.lost_focus() && ui.input(|entrees| entrees.key_pressed(Key::Enter));
    if !valide {
        saisie.request_focus();
    }
    let choix = choisir(ui, icones, Bouton::new("Enregistrer"), "Annuler");
    let propre = nom.trim();
    if (choix == Some(true) || valide) && !propre.is_empty() {
        if let Some(voix) = etat.r().mes_voix.iter_mut().find(|voix| voix.id == id) {
            voix.nom = propre.into();
        }
        etat.sauver();
        return Suite::Fermer;
    }
    Suite::fermer_si(choix == Some(false))
}

fn supprimer(ui: &mut Ui, etat: &Etat, icones: &Icones, cible: &Cible, nom: &str) -> Suite {
    entete(ui, format!("Supprimer « {nom} » ?"));
    ui.label(RichText::new("On ne pourra pas revenir en arrière.").color(GRIS));
    let choix = choisir(ui, icones, Bouton::new("Supprimer"), "Garder");
    if choix == Some(true) {
        match cible {
            Cible::Voix(id) => etat.supprimer_voix(id),
            Cible::Son(id) => etat.supprimer_son(id),
        }
    }
    Suite::fermer_si(choix.is_some())
}

fn proposer(
    ui: &mut Ui,
    etat: &Etat,
    icones: &Icones,
    id: &str,
    pseudo: &mut String,
    categorie: &mut Categorie,
) -> Suite {
    entete(ui, "Proposer à la communauté");
    let aide = "Une page GitHub s'ouvre, déjà remplie : vérifie, puis envoie. \
                Il faut un compte GitHub gratuit. Ta voix sera publique.";
    ui.label(RichText::new(aide).color(GRIS));
    ui.label("Ton pseudo, affiché avec la voix");
    champ(ui, pseudo);
    ui.label("Catégorie");
    ComboBox::from_id_salt("categorie")
        .width(200.0)
        .selected_text(categorie.nom())
        .show_ui(ui, |ui| {
            for possible in Categorie::DES_FICHES {
                ui.selectable_value(categorie, possible, possible.nom());
            }
        });
    let ouvrir = Bouton::new("Ouvrir GitHub").icone(icones::PARTAGER);
    let choix = choisir(ui, icones, ouvrir, "Annuler");
    if choix == Some(true)
        && let Some(adresse) = adresse_de_proposition(etat, id, pseudo.trim(), *categorie)
    {
        ui.ctx().open_url(OpenUrl::new_tab(adresse));
    }
    Suite::fermer_si(choix.is_some())
}

/// Retient le pseudo pour la prochaine fois, et prépare le ticket.
fn adresse_de_proposition(
    etat: &Etat,
    id: &str,
    pseudo: &str,
    categorie: Categorie,
) -> Option<String> {
    let voix = {
        let mut reglages = etat.r();
        reglages.pseudo = pseudo.into();
        reglages.mes_voix.iter().find(|v| v.id == id).cloned()
    };
    etat.sauver();
    let voix = Voix {
        auteur: pseudo.into(),
        ..voix?
    };
    Some(communaute::proposer(&voix, categorie.nom()))
}
