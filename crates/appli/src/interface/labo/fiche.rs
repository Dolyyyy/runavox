//! Le panneau de droite du Labo : l'effet choisi, sinon la voix elle-même.
use super::{Labo, teinte};
use crate::{
    interface::{
        Contexte,
        cadrans::curseur,
        composants::{Bouton, carre},
        fenetres::Fenetre,
        fiche::VOLUME,
        lecteur::ecoute,
        theme::{
            CARTE_CLAIRE, GRIS, OR, PARCHEMIN, TRAIT, couleur_categorie, gras, texte, titre, voile,
        },
    },
    noeuds::{MAX_NOEUDS, Noeud, Recette},
    voix::{Categorie, Voix},
};
use eframe::egui::{Color32, RichText, ScrollArea, Sense, Ui, Vec2, vec2};
use runavox_moteur::genres::{Genre, Reglage, Unite};

const DOSAGE: Reglage = Reglage {
    cle: "",
    nom: "Dosage",
    min: 0.0,
    max: 1.0,
    defaut: 1.0,
    unite: Unite::Part,
    aide: "Mélange avec le son d'avant cet effet",
};
const VOLUME_EN_SORTIE: Reglage = Reglage {
    nom: "Volume en sortie",
    ..VOLUME
};
const VOLUME_DE_LA_VOIX: Reglage = Reglage {
    nom: "Volume de la voix",
    ..VOLUME
};

/// Ce qu'on demande depuis la fiche d'un effet.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Demande {
    Dupliquer,
    Enlever,
}

impl Labo {
    pub(in crate::interface) fn fiche(&mut self, ui: &mut Ui, contexte: &mut Contexte) {
        let voix = contexte.etat.courante();
        let mut recette = voix.recette.clone();
        let choisi = self
            .selection
            .filter(|i| *i < recette.noeuds.len() && self.voix == voix.id);
        let demande = ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - 6.0);
                if let Some(i) = choisi {
                    return effet(ui, contexte, i, &mut recette.noeuds[i]);
                }
                fiche_voix(ui, contexte, &voix, &mut recette);
                None
            })
            .inner;
        let actuelle = contexte.etat.courante();
        // « Partir de zéro » a changé de voix.
        if actuelle.id != voix.id {
            return;
        }
        // « Rétablir » a remis la voix d'origine : ça s'annule comme le reste.
        if actuelle.recette != voix.recette {
            let heure = ui.input(|entrees| entrees.time);
            self.historique
                .noter(&voix.recette, &actuelle.recette, heure);
            ecoute::faire_entendre(&contexte.etat);
            return;
        }
        if let (Some(i), Some(demande)) = (choisi, demande) {
            self.selection = appliquer(demande, &mut recette.noeuds, i);
        }
        self.changer(ui, contexte, &voix.recette, recette);
    }
}

/// Rend la nouvelle sélection.
fn appliquer(demande: Demande, noeuds: &mut Vec<Noeud>, i: usize) -> Option<usize> {
    match demande {
        Demande::Enlever => {
            noeuds.remove(i);
            None
        }
        Demande::Dupliquer if noeuds.len() < MAX_NOEUDS => {
            noeuds.insert(i + 1, noeuds[i]);
            Some(i + 1)
        }
        Demande::Dupliquer => Some(i),
    }
}

/// Le haut de la fiche : une icône dans son disque, un nom, une phrase.
struct Portrait<'a> {
    icone: &'a str,
    nom: &'a str,
    description: &'a str,
    couleur: Color32,
    rayon: f32,
}

impl Portrait<'_> {
    fn afficher(&self, ui: &mut Ui, contexte: &Contexte) {
        let hauteur = self.rayon * 2.0 + 14.0;
        let taille = vec2(ui.available_width(), hauteur);
        let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
        let peintre = ui.painter();
        peintre.circle_filled(cadre.center(), self.rayon, voile(self.couleur, 0.18));
        let icone = carre(cadre.center(), self.rayon * 1.36);
        contexte
            .icones
            .peindre(peintre, self.icone, icone, self.couleur);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(self.nom).font(titre(20.0)));
            if !self.description.is_empty() {
                ui.label(RichText::new(self.description).color(GRIS));
            }
        });
        ui.add_space(8.0);
    }
}

fn effet(ui: &mut Ui, contexte: &Contexte, i: usize, noeud: &mut Noeud) -> Option<Demande> {
    let modele = noeud.modele;
    Portrait {
        icone: modele.icone,
        nom: modele.nom,
        description: modele.description,
        couleur: teinte(modele.famille),
        rayon: 40.0,
    }
    .afficher(ui, contexte);
    ui.vertical_centered(|ui| ecoute::bouton(ui, contexte));
    ui.add_space(6.0);
    ui.push_id(("effet", i, modele.id), |ui| regler(ui, noeud));
    ui.add_space(8.0);
    let demande = ui
        .horizontal_wrapped(|ui| {
            let bouton =
                |ui: &mut Ui, texte| Bouton::new(texte).afficher(ui, &contexte.icones).clicked();
            if bouton(ui, if noeud.actif { "Couper" } else { "Rallumer" }) {
                noeud.actif = !noeud.actif;
            }
            let dupliquer = bouton(ui, "Dupliquer").then_some(Demande::Dupliquer);
            bouton(ui, "Enlever")
                .then_some(Demande::Enlever)
                .or(dupliquer)
        })
        .inner;
    if modele.genre.de_gorge() {
        ui.add_space(4.0);
        let note = "Les effets de gorge et les personnages agissent ensemble, à la place du \
                    premier de la chaîne.";
        ui.label(RichText::new(note).font(texte(13.5)).color(GRIS));
    }
    demande
}

fn regler(ui: &mut Ui, noeud: &mut Noeud) {
    let modele = noeud.modele;
    for (k, reglage) in modele.genre.reglages().iter().enumerate() {
        curseur(ui, reglage, &mut noeud.valeurs[k], modele.valeurs[k]);
        ui.add_space(2.0);
    }
    ui.separator();
    if modele.genre.se_dose() {
        curseur(ui, &DOSAGE, &mut noeud.dosage, 1.0);
    }
    if !modele.genre.de_gorge() && modele.genre != Genre::Volume {
        curseur(ui, &VOLUME_EN_SORTIE, &mut noeud.volume, 0.0);
    }
}

fn fiche_voix(ui: &mut Ui, contexte: &mut Contexte, voix: &Voix, recette: &mut Recette) {
    let mienne = voix.categorie == Categorie::MesVoix;
    Portrait {
        icone: &voix.icone,
        nom: &voix.nom,
        description: &voix.description,
        couleur: couleur_categorie(voix.categorie),
        rayon: 48.0,
    }
    .afficher(ui, contexte);
    ui.vertical_centered(|ui| ecoute::bouton(ui, contexte));
    ui.add_space(6.0);
    curseur(ui, &VOLUME_DE_LA_VOIX, &mut recette.gain, 0.0);
    ui.add_space(8.0);
    for conseil in [
        "Tourne une pastille pour la régler, clique dessus pour tout voir.",
        "Le «\u{a0}+\u{a0}» ajoute un effet à cet endroit.",
        "Enregistre une phrase en bas : chaque réglage s'entend tout de suite.",
    ] {
        ui.label(RichText::new(conseil).color(GRIS));
    }
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        let vider = Bouton::new("Partir de zéro").afficher(ui, &contexte.icones);
        if vider.on_hover_text("Nouvelle voix vide").clicked() {
            contexte.etat.ajouter_voix(Voix {
                nom: "Nouvelle voix".into(),
                description: "Créée dans le Labo".into(),
                ..Voix::default()
            });
            contexte.fenetre = Some(Fenetre::renommer(&contexte.etat.courante()));
        }
        let modifiee = contexte.etat.r().reglees.contains_key(&voix.id);
        if modifiee && !mienne {
            let retablir = Bouton::new("Rétablir").afficher(ui, &contexte.icones);
            if retablir
                .on_hover_text("Remet la voix comme à l'origine")
                .clicked()
            {
                contexte.etat.retablir();
            }
        }
        if !mienne {
            return;
        }
        let proposer = Bouton::new("Proposer à tous").afficher(ui, &contexte.icones);
        if proposer.clicked() {
            contexte.fenetre = Some(Fenetre::proposer(&contexte.etat, voix));
        }
        let renommer = Bouton::new("Renommer").afficher(ui, &contexte.icones);
        if renommer.clicked() {
            contexte.fenetre = Some(Fenetre::renommer(voix));
        }
    });
    if mienne {
        choisir_icone(ui, contexte, voix);
    }
}

fn choisir_icone(ui: &mut Ui, contexte: &Contexte, voix: &Voix) {
    ui.add_space(8.0);
    ui.label(RichText::new("Icône").font(gras(15.5)));
    let livrees = &contexte.etat.livrees;
    let mut noms: Vec<&str> = livrees.iter().map(|voix| voix.icone.as_str()).collect();
    noms.sort_unstable();
    noms.dedup();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
        for nom in noms {
            let (cadre, reponse) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
            if !ui.is_rect_visible(cadre) {
                continue;
            }
            let (fond, encre) = match (nom == voix.icone, reponse.hovered()) {
                (true, _) => (voile(OR, 0.3), OR),
                (false, true) => (TRAIT, PARCHEMIN),
                (false, false) => (CARTE_CLAIRE, PARCHEMIN),
            };
            ui.painter().rect_filled(cadre, 8.0, fond);
            contexte
                .icones
                .peindre(ui.painter(), nom, cadre.shrink(5.0), encre);
            if reponse.clicked() {
                let mut reglages = contexte.etat.r();
                if let Some(mienne) = reglages.mes_voix.iter_mut().find(|v| v.id == voix.id) {
                    mienne.icone = nom.into();
                }
                drop(reglages);
                contexte.etat.sauver();
            }
        }
    });
}
