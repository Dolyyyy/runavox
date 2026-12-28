//! Captures automatiques de chaque écran, pour vérifier l'interface sans Windows :
//! `CAPTURE=dossier runavox` les écrit puis ferme l'appli.
use super::{App, Page, fenetres::Fenetre, icones::png, recherche::Filtre};
use crate::{
    coeur::Ordre,
    noeuds::Famille,
    voix::{self, Categorie},
};
use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, ScreenshotCallback, Vec2, ViewportCommand, pos2,
    vec2,
};
use std::path::PathBuf;

/// Images laissées à un écran pour se poser avant la photo, puis à la photo pour s'écrire.
const POSE: usize = 35;
const ECRITURE: usize = 10;
/// Image où la souris simulée appuie, une fois la fenêtre à sa taille.
const CLIC: usize = 15;

/// Un écran à photographier, et comment y arriver depuis le précédent.
#[derive(Clone, Copy)]
struct Etape {
    nom: &'static str,
    taille: Taille,
    /// Où est la souris, et si elle clique.
    souris: Option<Pos2>,
    clic: bool,
    preparer: fn(&mut App),
}

impl Etape {
    const fn new(nom: &'static str, taille: Taille, preparer: fn(&mut App)) -> Self {
        Self {
            nom,
            taille,
            souris: None,
            clic: false,
            preparer,
        }
    }

    const fn survol(mut self, x: f32, y: f32) -> Self {
        self.souris = Some(pos2(x, y));
        self
    }

    const fn clic(mut self, x: f32, y: f32) -> Self {
        self.clic = true;
        self.survol(x, y)
    }
}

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

const PETITE: Taille = Taille::Minimale;
const NORMALE: Taille = Taille::Normale;
const GRANDE: Taille = Taille::PleinEcran;

const ETAPES: &[Etape] = &[
    Etape::new("voix-premiere-fois", NORMALE, |appli| {
        appli.contexte.etat.effacer_phrase();
    }),
    Etape::new("voix-premiere-fois-petite", PETITE, |_| {}),
    Etape::new("phrase-enregistrement-petite", PETITE, |_| {}).clic(700.0, 566.0),
    Etape::new("phrase-enregistrement", NORMALE, |_| {}),
    Etape::new("phrase-lecture", NORMALE, |appli| {
        appli.contexte.etat.r().phrase_boucle = true;
        appli.contexte.etat.ordre(Ordre::FinEnregistrer);
    }),
    Etape::new("phrase-lecture-petite", PETITE, |_| {}),
    Etape::new("phrase-options-petite", PETITE, |appli| {
        appli.contexte.etat.r().phrase_en_jeu = true;
        appli.lecteur.montrer_options();
    }),
    Etape::new("voix-grande", GRANDE, |appli| {
        appli.contexte.etat.r().phrase_en_jeu = false;
        appli.contexte.etat.essayer("araignee");
    }),
    Etape::new("bruitages", NORMALE, |appli| {
        appli.contexte.etat.choisir("demon");
        appli.contexte.etat.jouer("s-gong");
        appli.contexte.page = Page::Bruitages;
    }),
    Etape::new("labo", NORMALE, |appli| appli.contexte.page = Page::Labo),
    Etape::new("labo-survol", NORMALE, |appli| {
        appli.contexte.etat.choisir("narrateur");
    })
    .survol(405.0, 330.0),
    Etape::new("labo-fleche", NORMALE, |_| {}).clic(424.0, 388.0),
    Etape::new("labo-coupe", NORMALE, |appli| {
        let mut recette = appli.contexte.etat.courante().recette;
        recette.noeuds[1].actif = false;
        appli.contexte.etat.retoucher(recette);
    }),
    Etape::new("labo-long-petit", PETITE, |appli| {
        appli.contexte.etat.choisir("demon");
        appli.labo.defiler_en_bas("demon");
    }),
    Etape::new("labo-palette", NORMALE, |appli| {
        appli.labo.famille = Some(Famille::Lieux);
        appli.labo.montrer(2);
    }),
    Etape::new("labo-palette-petite", PETITE, |_| {}),
    Etape::new("labo-grand", GRANDE, |appli| appli.labo.famille = None),
    Etape::new("reglages", NORMALE, |appli| {
        appli.contexte.page = Page::Reglages;
    }),
    Etape::new("reglages-grands", GRANDE, |_| {}),
    Etape::new("coller-un-code", NORMALE, |appli| {
        appli.contexte.page = Page::Voix;
        appli.voix.filtre = Filtre::Categorie(Categorie::Creatures);
        let code = voix::vers_code(&appli.contexte.etat.livrees[12]);
        appli.contexte.fenetre = Some(Fenetre::Coller { code });
    }),
];

pub struct Captures {
    dossier: PathBuf,
    etape: usize,
    image: usize,
    clic: Clic,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Clic {
    Attendu,
    Enfonce,
    Fait,
}

impl Captures {
    pub fn demandees() -> Option<Self> {
        Some(Self {
            dossier: std::env::var_os("CAPTURE")?.into(),
            etape: 0,
            image: 0,
            clic: Clic::Attendu,
        })
    }

    /// Souris de l'étape en cours, à la place de la vraie, qui traîne peut-être sur la fenêtre.
    fn simuler_souris(&mut self, evenements: &mut Vec<Event>) {
        evenements.retain(|evenement| {
            !matches!(
                evenement,
                Event::PointerMoved(_)
                    | Event::PointerButton { .. }
                    | Event::MouseMoved(_)
                    | Event::PointerGone
            )
        });
        let etape = ETAPES[self.etape];
        let Some(place) = etape.souris else {
            evenements.push(Event::PointerGone);
            return;
        };
        evenements.push(Event::PointerMoved(place));
        let bouton = match self.clic {
            Clic::Attendu if etape.clic && self.image >= CLIC => Clic::Enfonce,
            Clic::Enfonce => Clic::Fait,
            Clic::Attendu | Clic::Fait => return,
        };
        self.clic = bouton;
        evenements.push(Event::PointerButton {
            pos: place,
            button: PointerButton::Primary,
            pressed: bouton == Clic::Enfonce,
            modifiers: Modifiers::NONE,
        });
    }

    /// Avance d'une image. Rend l'écran à préparer quand il change.
    fn avancer(&mut self, ctx: &egui::Context) -> Option<Etape> {
        self.image += 1;
        if self.image == 1 {
            let etape = ETAPES[self.etape];
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(etape.taille.pixels()));
            return Some(etape);
        }
        if self.image == POSE {
            let nom = ETAPES[self.etape].nom;
            photographier(ctx, self.dossier.join(nom).with_extension("png"));
        }
        if self.image == POSE + ECRITURE {
            self.image = 0;
            self.clic = Clic::Attendu;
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
    /// À appeler avant chaque image.
    pub(super) fn poser_souris(&mut self, evenements: &mut Vec<Event>) {
        if let Some(captures) = &mut self.captures {
            captures.simuler_souris(evenements);
        }
    }

    pub(super) fn photographier(&mut self, ctx: &egui::Context) {
        let etape = self.captures.as_mut().and_then(|c| c.avancer(ctx));
        if let Some(etape) = etape {
            (etape.preparer)(self);
        }
    }
}
