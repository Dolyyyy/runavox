//! La page Réglages : appareils, volumes, raccourcis, à propos.
use super::raccourci;
use crate::{
    audio::{self, Appareil},
    etat::{Action, Reglages},
    interface::{
        Contexte,
        cadrans::curseur,
        composants::{Bouton, bloc, option},
        theme::{GRIS, gras, texte},
    },
    maj,
};
use eframe::egui::{Align, ComboBox, Layout, RichText, ScrollArea, Ui};
use runavox_moteur::genres::{Reglage, Unite};
use std::sync::atomic::Ordering::Relaxed;

/// Ce qu'il faut refaire après un changement.
#[derive(Clone, Copy, Default)]
struct Change {
    valeurs: bool,
    appareils: bool,
}

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    super::entete(ui, "Réglages", |ui| {
        let actualiser = Bouton::new("Actualiser les appareils");
        if actualiser.afficher(ui, &contexte.icones).clicked() {
            contexte.etat.relancer.store(true, Relaxed);
        }
    });
    let mut reglages = contexte.etat.r().clone();
    let mut change = Change::default();
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        // Trois colonnes en plein écran, deux sinon.
        let nombre = if ui.available_width() > 1250.0 { 3 } else { 2 };
        let (milieu, fin) = (nombre / 3, nombre - 1);
        ui.columns(nombre, |colonnes| {
            bloc(&mut colonnes[0], "Appareils", |ui| {
                change.appareils = appareils(ui, contexte, &mut reglages);
            });
            bloc(&mut colonnes[milieu], "Son", |ui| {
                change.valeurs |= son(ui, &mut reglages);
            });
            bloc(&mut colonnes[fin], "Raccourcis", |ui| {
                raccourcis(ui, contexte);
            });
            bloc(&mut colonnes[fin - milieu], "Mises à jour", |ui| {
                change.valeurs |= mises_a_jour(ui, &mut reglages);
            });
            bloc(&mut colonnes[fin], "À propos", |ui| {
                a_propos(ui, contexte);
            });
        });
    });
    if change.valeurs || change.appareils {
        recopier(&mut contexte.etat.r(), reglages);
        contexte.etat.appliquer();
    }
    if change.appareils {
        contexte.etat.relancer.store(true, Relaxed);
    }
}

/// On ne recopie que ce que cette page modifie : un raccourci a pu changer le reste entre-temps.
fn recopier(vers: &mut Reglages, depuis: Reglages) {
    vers.micro = depuis.micro;
    vers.jeu = depuis.jeu;
    vers.casque = depuis.casque;
    vers.vol_micro = depuis.vol_micro;
    vers.vol_ecoute = depuis.vol_ecoute;
    vers.vol_sons = depuis.vol_sons;
    vers.porte_db = depuis.porte_db;
    vers.anti_bruit = depuis.anti_bruit;
    vers.volume_auto = depuis.volume_auto;
    vers.sons_micro = depuis.sons_micro;
    vers.maj_auto = depuis.maj_auto;
}

fn appareils(ui: &mut Ui, contexte: &Contexte, reglages: &mut Reglages) -> bool {
    let liste = contexte.etat.lire(&contexte.etat.audio).liste;
    let cables: Vec<Appareil> = liste
        .sorties
        .iter()
        .filter(|appareil| audio::est_cable(&appareil.nom))
        .cloned()
        .collect();
    let aide_cable = "Ce que le jeu entend. Dans le jeu et sur Discord, choisis «\u{a0}CABLE Output\u{a0}» \
                      comme micro. Sur Discord, coupe aussi la suppression du bruit : elle peut \
                      prendre certaines voix pour du bruit.";
    let cable_auto = if cables.is_empty() {
        "Pas installé"
    } else {
        "Automatique"
    };
    let micro = choisir(
        ui,
        ("Ton micro", "Celui dans lequel tu parles."),
        &liste.micros,
        &mut reglages.micro,
        &celui_de_windows(&liste.micros, &liste.micro_normal()),
    );
    let casque = choisir(
        ui,
        (
            "Ton casque",
            "Là où tu t'entends et où sortent les bruitages.",
        ),
        &liste.sorties,
        &mut reglages.casque,
        &celui_de_windows(&liste.sorties, &liste.casque_normal()),
    );
    let jeu = choisir(
        ui,
        ("Micro virtuel", aide_cable),
        &cables,
        &mut reglages.jeu,
        cable_auto,
    );
    micro || casque || jeu
}

/// Avec plusieurs micros branchés, il faut voir lequel écoute vraiment.
fn celui_de_windows(appareils: &[Appareil], id: &str) -> String {
    appareils
        .iter()
        .find(|appareil| appareil.id == id)
        .map_or_else(
            || "Celui de Windows".into(),
            |appareil| format!("Celui de Windows : {}", appareil.nom),
        )
}

/// Liste d'appareils ; le choix vide laisse faire l'appli. Vrai si le choix a changé.
fn choisir(
    ui: &mut Ui,
    (nom, aide): (&str, &str),
    appareils: &[Appareil],
    choisi: &mut String,
    automatique: &str,
) -> bool {
    ui.label(RichText::new(nom).font(gras(15.5)));
    let actuel = appareils.iter().find(|appareil| appareil.id == *choisi);
    let mut change = false;
    ComboBox::from_id_salt(nom)
        .width(ui.available_width() - 6.0)
        .selected_text(actuel.map_or(automatique, |appareil| &appareil.nom))
        .show_ui(ui, |ui| {
            change |= ui
                .selectable_value(choisi, String::new(), automatique)
                .changed();
            for appareil in appareils {
                change |= ui
                    .selectable_value(choisi, appareil.id.clone(), &appareil.nom)
                    .changed();
            }
        });
    ui.label(RichText::new(aide).font(texte(14.0)).color(GRIS));
    ui.add_space(6.0);
    change
}

const fn volume(nom: &'static str, max: f32, defaut: f32) -> Reglage {
    Reglage {
        cle: "",
        nom,
        min: 0.0,
        max,
        defaut,
        unite: Unite::Part,
        aide: "",
    }
}
const VOLUME_MICRO: Reglage = volume("Volume du micro", 3.0, 1.0);
const VOLUME_CASQUE: Reglage = volume("Volume dans le casque", 1.5, 0.8);
const VOLUME_BRUITAGES: Reglage = volume("Volume des bruitages", 1.5, 0.7);
const SILENCE: Reglage = Reglage {
    cle: "",
    nom: "Silence sous",
    min: -80.0,
    max: -20.0,
    defaut: -50.0,
    unite: Unite::Decibels,
    aide: "Coupe le micro quand tu ne parles pas. Baisse-le si tes fins de phrases sautent.",
};

fn son(ui: &mut Ui, reglages: &mut Reglages) -> bool {
    let mut change = false;
    for (reglage, valeur) in [
        (&VOLUME_MICRO, &mut reglages.vol_micro),
        (&VOLUME_CASQUE, &mut reglages.vol_ecoute),
        (&VOLUME_BRUITAGES, &mut reglages.vol_sons),
        (&SILENCE, &mut reglages.porte_db),
    ] {
        change |= curseur(ui, reglage, valeur, reglage.defaut);
    }
    ui.add_space(4.0);
    let bruit = "Enlever le bruit de fond (clavier, ventilateur)";
    change |= option(ui, bruit, &mut reglages.anti_bruit);
    // C'est l'anti-bruit qui reconnaît la voix : sans lui, un ventilateur serait remonté aussi.
    if reglages.anti_bruit {
        let faible = "Remonter ma voix si le micro est trop faible";
        change |= option(ui, faible, &mut reglages.volume_auto);
    }
    let envoi = "Envoyer les bruitages dans le jeu";
    change |= option(ui, envoi, &mut reglages.sons_micro);
    change
}

fn mises_a_jour(ui: &mut Ui, reglages: &mut Reglages) -> bool {
    let nom = "Installer les mises à jour au démarrage";
    let change = option(ui, nom, &mut reglages.maj_auto);
    let suite = if reglages.maj_auto {
        "Runavox se met à jour en s'ouvrant, jamais pendant que tu joues."
    } else {
        "Runavox te prévient quand une version sort, et tu choisis quand l'installer."
    };
    ui.label(RichText::new(suite).font(texte(14.0)).color(GRIS));
    change
}

fn raccourcis(ui: &mut Ui, contexte: &Contexte) {
    let aide = "Ils marchent pendant le jeu, fenêtre réduite comprise. Si le jeu est lancé en \
                administrateur, lance aussi Runavox en administrateur.";
    ui.label(RichText::new(aide).font(texte(14.0)).color(GRIS));
    for (nom, action) in [
        ("Transformer / voix normale", Action::Transformer),
        ("Transformer tant que je maintiens", Action::Maintenir),
        ("M'écouter", Action::Ecouter),
        ("Couper le micro", Action::Muet),
        ("Arrêter les bruitages", Action::StopSons),
        ("Voix au hasard", Action::Hasard),
    ] {
        ui.horizontal(|ui| {
            ui.label(nom);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                raccourci(ui, contexte, &action)
            })
        });
    }
}

fn a_propos(ui: &mut Ui, contexte: &Contexte) {
    let petit = |texte_: String| RichText::new(texte_).font(texte(14.0)).color(GRIS);
    let presentation = format!(
        "Runavox {}. Ta voix reste sur ton PC : l'appli ne va sur Internet que pour lire les \
         mises à jour et les voix de la communauté, sur GitHub.",
        maj::VERSION
    );
    ui.label(RichText::new(presentation).color(GRIS));
    let projet = "Le projet est libre et ouvert à tous : github.com/Dolyyyy/runavox";
    ui.hyperlink_to(projet, maj::DEPOT);
    ui.label(petit(REMERCIEMENTS.into()));
    let charge = contexte.etat.partage.charge.load(Relaxed) as f32 / 10.0;
    ui.label(petit(format!("Charge audio : {charge:.1} %")));
}

const REMERCIEMENTS: &str = "Icônes : game-icons.net (Lorc, Delapouite, Skoll et autres), licence \
    CC BY 3.0. Polices : Cinzel et Alegreya Sans, licence OFL. Bruitages, dans \
    le domaine public : USC Optical Sound Effects Library, OpenGameArt (rubberduck, starninjas, \
    iletzy, darsycho, qubodup et d'autres) et Wikimedia Commons. Micro virtuel : VB-CABLE, de VB-Audio, à soutenir par un don sur \
    vb-cable.com.";
