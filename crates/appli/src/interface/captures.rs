//! Captures automatiques de chaque écran, pour vérifier l'interface sans Windows :
//! `CAPTURE=dossier runavox` les écrit puis ferme l'appli.
use super::{App, Page, fenetres::Fenetre, icones::png, pages::FiltreBruitages, recherche::Filtre};
use crate::{
    coeur::Ordre,
    etat::{Action, Public},
    maj,
    noeuds::Famille,
    voix::{self, Categorie, Voix},
};
use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, ScreenshotCallback, Vec2, ViewportCommand, pos2,
    vec2,
};
use std::path::PathBuf;

/// Images laissées à un écran pour se poser avant la photo, puis à la photo pour s'écrire.
const POSE: usize = 35;
/// Le temps d'enregistrer une vraie phrase.
const PHRASE: usize = 200;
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
    /// Images avant la photo.
    pose: usize,
    preparer: fn(&mut App),
}

impl Etape {
    const fn new(nom: &'static str, taille: Taille, preparer: fn(&mut App)) -> Self {
        Self {
            nom,
            taille,
            souris: None,
            clic: false,
            pose: POSE,
            preparer,
        }
    }

    const fn survol(mut self, x: f32, y: f32) -> Self {
        self.souris = Some(pos2(x, y));
        self
    }

    const fn pose(mut self, images: usize) -> Self {
        self.pose = images;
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
    /// Pour les images du README.
    Vitrine,
    PleinEcran,
}

impl Taille {
    fn pixels(self) -> Vec2 {
        match self {
            Self::Minimale => vec2(980.0, 600.0),
            Self::Normale => vec2(1220.0, 780.0),
            Self::Vitrine => vec2(1440.0, 900.0),
            Self::PleinEcran => vec2(1920.0, 1010.0),
        }
    }
}

const PETITE: Taille = Taille::Minimale;
const NORMALE: Taille = Taille::Normale;
const VITRINE: Taille = Taille::Vitrine;
const GRANDE: Taille = Taille::PleinEcran;

const ETAPES: &[Etape] = &[
    Etape::new("voix-premiere-fois", NORMALE, |appli| {
        appli.contexte.etat.effacer_phrase();
    }),
    Etape::new("voix-premiere-fois-petite", PETITE, |_| {}),
    Etape::new("phrase-enregistrement-petite", PETITE, |_| {}).clic(700.0, 566.0),
    Etape::new("phrase-enregistrement", NORMALE, |_| {}).pose(PHRASE),
    Etape::new("phrase-lecture", NORMALE, |appli| {
        appli.contexte.etat.r().phrase_boucle = true;
        appli.contexte.etat.ordre(Ordre::FinEnregistrer);
    }),
    Etape::new("phrase-lecture-petite", PETITE, |_| {}),
    Etape::new("phrase-options-petite", PETITE, |appli| {
        appli.contexte.etat.r().phrase_en_jeu = true;
        appli.lecteur.montrer_options(true);
    }),
    Etape::new("voix-grande", GRANDE, |appli| {
        appli.contexte.etat.r().phrase_en_jeu = false;
        appli.lecteur.montrer_options(false);
        appli.contexte.etat.essayer("araignee");
    }),
    Etape::new("bruitages", NORMALE, |appli| {
        appli.contexte.etat.choisir("demon");
        appli.contexte.etat.jouer("s-gong", Public::ToutLeMonde);
        appli.contexte.etat.jouer("l-pluie", Public::MoiSeul);
        appli.contexte.etat.basculer_son_favori("s-gong");
        appli.contexte.page = Page::Bruitages;
    }),
    Etape::new("bruitages-petits", PETITE, |appli| {
        appli.contexte.etat.lancer("s-gong", Public::ToutLeMonde);
    }),
    Etape::new("bruitages-grands", GRANDE, |_| {}).survol(700.0, 400.0),
    Etape::new("bruitages-pas-en-jeu", PETITE, |appli| {
        appli.contexte.etat.r().sons_micro = false;
    }),
    Etape::new("bruitages-recherche", NORMALE, |appli| {
        appli.contexte.etat.envoyer_les_bruitages();
        appli.bruitages.recherche = "porte".into();
    }),
    Etape::new("bruitages-favoris-petits", PETITE, |appli| {
        appli.bruitages.recherche.clear();
        appli.bruitages.filtre = FiltreBruitages::Miens;
    }),
    Etape::new("son-avant", NORMALE, |appli| {
        appli.contexte.etat.faire(&Action::StopSons, true);
        appli.contexte.fenetre = Some(Fenetre::Enregistrer);
    }),
    Etape::new("son-pendant", NORMALE, |appli| {
        appli.contexte.etat.enregistrer_bruitage();
    })
    .pose(PHRASE),
    Etape::new("son-retouche", NORMALE, |appli| {
        appli.contexte.etat.ordre(Ordre::FinBruitage);
    })
    .pose(80),
    Etape::new("bruitages-miens", NORMALE, |appli| {
        appli.contexte.fenetre = None;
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
    }),
    Etape::new("labo-long-petit-bas", PETITE, |appli| {
        appli.labo.defiler_en_bas("demon");
    }),
    Etape::new("labo-palette", NORMALE, |appli| {
        appli.labo.famille = Some(Famille::Lieux);
        appli.labo.montrer("demon", 2);
    }),
    Etape::new("labo-palette-petite", PETITE, |_| {}),
    Etape::new("labo-grand", GRANDE, |appli| appli.labo.famille = None),
    Etape::new("reglages", NORMALE, |appli| {
        appli.contexte.page = Page::Reglages;
    }),
    Etape::new("reglages-grands", GRANDE, |_| {}),
    Etape::new("maj-proposee", NORMALE, |appli| {
        appli.contexte.page = Page::Voix;
        annoncer(
            appli,
            maj::Etape::Disponible(maj::Annonce {
                version: "1.4.0".into(),
                sha256: String::new(),
                taille: 0,
            }),
        );
    }),
    Etape::new("maj-proposee-petite", PETITE, |_| {}),
    Etape::new("maj-telechargement-petite", PETITE, |appli| {
        annoncer(appli, maj::Etape::Telecharge("1.4.0".into(), 62));
    }),
    Etape::new("maj-telechargement", NORMALE, |_| {}),
    Etape::new("maj-echec", NORMALE, |appli| {
        let raison = "téléchargement incomplet";
        annoncer(appli, maj::Etape::Echec(raison.into()));
    }),
    Etape::new("maj-echec-petite", PETITE, |_| {}),
    Etape::new("favoris-vides-petite", PETITE, |appli| {
        annoncer(appli, maj::Etape::Rien);
        appli.voix.filtre = Filtre::Favoris;
    }),
    Etape::new("communaute-vide", NORMALE, |appli| {
        appli.voix.filtre = Filtre::Categorie(Categorie::Communaute);
    }),
    Etape::new("mes-voix-vides", NORMALE, |appli| {
        appli.voix.filtre = Filtre::Categorie(Categorie::MesVoix);
    }),
    Etape::new("communaute", NORMALE, |appli| {
        appli.voix.filtre = Filtre::Categorie(Categorie::Communaute);
        let recues = communaute_d_essai(&appli.contexte.etat.livrees);
        let choisie = recues[1].id.clone();
        if let Ok(mut voix) = appli.contexte.etat.communaute.lock() {
            *voix = recues;
        }
        appli.contexte.etat.essayer(&choisie);
    }),
    Etape::new("communaute-petite", PETITE, |_| {}),
    Etape::new("communaute-grande", GRANDE, |_| {}),
    Etape::new("proposer-a-tous", NORMALE, |appli| {
        let etat = &appli.contexte.etat;
        etat.ajouter_voix(Voix {
            nom: "Ogre des caves".into(),
            description: "Il a faim et il parle la bouche pleine".into(),
            ..etat.livrees[12].clone()
        });
        let voix = etat.courante();
        appli.voix.filtre = Filtre::Categorie(Categorie::MesVoix);
        appli.contexte.fenetre = Some(Fenetre::proposer(etat, &voix));
    }),
    Etape::new("mes-voix", NORMALE, |appli| appli.contexte.fenetre = None),
    Etape::new("coller-un-code", NORMALE, |appli| {
        appli.voix.filtre = Filtre::Categorie(Categorie::Creatures);
        let code = voix::vers_code(&appli.contexte.etat.livrees[12]);
        appli.contexte.fenetre = Some(Fenetre::Coller { code });
    }),
    Etape::new("vitrine-voix", VITRINE, |appli| {
        appli.contexte.fenetre = None;
        appli.voix.filtre = Filtre::Toutes;
        appli.contexte.etat.r().mes_voix.clear();
        appli.contexte.etat.essayer("demon");
        if let Ok(mut audio) = appli.contexte.etat.audio.lock() {
            audio.cable = true;
        }
        if let Ok(mut communaute) = appli.contexte.etat.communaute.lock() {
            communaute.clear();
        }
    }),
    Etape::new("vitrine-labo", VITRINE, |appli| {
        appli.contexte.page = Page::Labo;
        appli.contexte.etat.essayer("centaure");
        appli.labo.montrer("centaure", 0);
        appli.labo.famille = Some(Famille::Creatures);
    }),
];

fn annoncer(appli: &App, etape: maj::Etape) {
    if let Ok(mut maj) = appli.contexte.etat.maj.lock() {
        *maj = etape;
    }
}

/// Quelques voix comme en enverraient les joueurs.
fn communaute_d_essai(livrees: &[Voix]) -> Vec<Voix> {
    let auteurs = ["Aldous", "Mirabelle", "Un pseudo vraiment très long", "Pim"];
    livrees
        .iter()
        .step_by(9)
        .zip(auteurs)
        .map(|(voix, auteur)| Voix {
            id: format!("c-{}", voix.id),
            categorie: Categorie::Communaute,
            auteur: auteur.into(),
            ..voix.clone()
        })
        .collect()
}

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
        let Etape { nom, pose, .. } = ETAPES[self.etape];
        if self.image == pose {
            photographier(ctx, self.dossier.join(nom).with_extension("png"));
        }
        if self.image == pose + ECRITURE {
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
