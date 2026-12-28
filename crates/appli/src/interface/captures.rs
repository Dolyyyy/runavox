//! Captures automatiques de chaque écran, pour vérifier l'interface sans Windows :
//! `CAPTURE=dossier runavox` les écrit puis ferme l'appli.
use super::{App, Page, fenetres::Fenetre, icones::png, recherche::Filtre};
use crate::{coeur::Ordre, voix};
use eframe::egui::{self, ScreenshotCallback, Vec2, ViewportCommand, vec2};
use std::path::PathBuf;

/// Images laissées à un écran pour se poser avant la photo, puis à la photo pour s'écrire.
const POSE: usize = 35;
const ECRITURE: usize = 10;

/// Un écran à photographier : son nom, et comment y arriver depuis le précédent.
type Etape = (&'static str, Taille, fn(&mut App));

/// Taille de la fenêtre pendant la photo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Taille {
    Minimale,
    Normale,
    PleinEcran,
}

impl Taille {
    fn pixels(self) -> Vec2 {
        match self {
            Self::Minimale => vec2(980.0, 600.0),
            Self::Normale => vec2(1220.0, 780.0),
            Self::PleinEcran => vec2(1920.0, 1010.0),
        }
    }
}

const ETAPES: &[Etape] = &[
    ("voix-premiere-fois", Taille::Normale, |appli| {
        appli.contexte.etat.effacer_phrase();
    }),
    ("voix-premiere-fois-petite", Taille::Minimale, |_| {}),
    ("phrase-enregistrement-petite", Taille::Minimale, |appli| {
        appli.contexte.etat.enregistrer_phrase();
    }),
    ("phrase-enregistrement", Taille::Normale, |_| {}),
    ("phrase-lecture", Taille::Normale, |appli| {
        appli.contexte.etat.r().phrase_boucle = true;
        appli.contexte.etat.ordre(Ordre::FinEnregistrer);
    }),
    ("phrase-lecture-petite", Taille::Minimale, |_| {}),
    ("phrase-options-petite", Taille::Minimale, |appli| {
        appli.contexte.etat.r().phrase_en_jeu = true;
        appli.lecteur.montrer_options();
    }),
    ("voix-grande", Taille::PleinEcran, |appli| {
        appli.contexte.etat.r().phrase_en_jeu = false;
        appli.contexte.etat.essayer("araignee");
    }),
    ("bruitages", Taille::Normale, |appli| {
        appli.contexte.etat.choisir("demon");
        appli.contexte.etat.jouer("s-gong");
        appli.contexte.page = Page::Bruitages;
    }),
    ("labo", Taille::Normale, |appli| {
        appli.contexte.page = Page::Labo
    }),
    ("labo-palette", Taille::Normale, |appli| {
        appli.labo.famille = Some(4);
        appli.labo.montrer(2);
    }),
    ("labo-voix", Taille::Normale, |appli| {
        appli.contexte.etat.choisir("narrateur");
        appli.labo.famille = None;
    }),
    ("labo-effet", Taille::Normale, |appli| appli.labo.montrer(1)),
    ("reglages", Taille::Normale, |appli| {
        appli.contexte.page = Page::Reglages;
    }),
    ("coller-un-code", Taille::Normale, |appli| {
        appli.contexte.page = Page::Voix;
        appli.voix.filtre = Filtre::Categorie("Créatures");
        let code = voix::vers_code(&appli.contexte.etat.livrees[12]);
        appli.contexte.fenetre = Some(Fenetre::Coller { code });
    }),
];

pub struct Captures {
    dossier: PathBuf,
    etape: usize,
    image: usize,
}

impl Captures {
    pub fn demandees() -> Option<Self> {
        Some(Self {
            dossier: std::env::var_os("CAPTURE")?.into(),
            etape: 0,
            image: 0,
        })
    }

    /// Avance d'une image. Rend l'écran à préparer quand il change.
    fn avancer(&mut self, ctx: &egui::Context) -> Option<Etape> {
        self.image += 1;
        if self.image == 1 {
            let etape = ETAPES[self.etape];
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(etape.1.pixels()));
            return Some(etape);
        }
        if self.image == POSE {
            let (nom, ..) = ETAPES[self.etape];
            photographier(ctx, self.dossier.join(nom).with_extension("png"));
        }
        if self.image == POSE + ECRITURE {
            self.image = 0;
            self.etape += 1;
        }
        if self.etape == ETAPES.len() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            self.etape = 0;
        }
        None
    }
}

fn photographier(ctx: &egui::Context, fichier: PathBuf) {
    let ecrire = move |image: std::sync::Arc<egui::ColorImage>| {
        let octets: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
        let [largeur, hauteur] = image.resolution();
        if let Some(png) = png(&octets, largeur as u32, hauteur as u32)
            && let Err(erreur) = std::fs::write(&fichier, png)
        {
            eprintln!("{} : {erreur}", fichier.display());
        }
    };
    ctx.send_viewport_cmd(ViewportCommand::Screenshot(ScreenshotCallback::new(ecrire)));
}

impl App {
    pub(super) fn photographier(&mut self, ctx: &egui::Context) {
        let etape = self.captures.as_mut().and_then(|c| c.avancer(ctx));
        if let Some((.., preparer)) = etape {
            preparer(self);
        }
    }
}
