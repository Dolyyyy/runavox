//! État de l'appli, partagé entre l'interface, les raccourcis et l'audio. Tout ce qui doit
//! marcher fenêtre réduite (raccourcis, reprise après débranchement) vit ici.
//!
//! Chaque sujet a son fichier, qui ajoute ses méthodes à `Etat`.
mod bruitages;
mod cartes;
mod dossier;
mod instance;
mod mes_sons;
mod phrase;
mod raccourcis;
mod reglages;
mod versions;
mod voix;

#[cfg(test)]
mod essais;

pub use bruitages::{Public, s_arrete_au_clic};
pub use dossier::{Dossier, ecrire_d_un_coup};
pub use instance::Instance;
pub use mes_sons::NOM_MAX as NOM_DE_SON_MAX;
pub use reglages::{Action, Reglages, Son};

use crate::{
    audio,
    cable::Pose,
    coeur::{Commande, Ordre, Partage, Volumes, verrou},
    communaute,
    maj::Etape,
    phrase as temoin, psola,
    sons::Echantillon,
    touches,
    voix::{self as catalogue, Voix},
};
use runavox_moteur::unites::{Decibels, Part};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

/// Passage du fil de fond : cartes son, phrase enregistrée, réglages à écrire.
const CADENCE: Duration = Duration::from_millis(250);
/// En dessous de cet écart, en hertz, la note habituelle n'est pas réécrite.
const ECART_DE_NOTE: f32 = 4.0;

#[derive(Default, Clone)]
pub struct EtatAudio {
    pub liste: audio::Liste,
    pub erreur: Option<String>,
    /// Le micro est ouvert.
    pub marche: bool,
    /// Ce qu'on dit arrive au micro virtuel.
    pub cable: bool,
}

impl EtatAudio {
    /// Le micro virtuel est installé, mais un autre programme empêche de l'ouvrir.
    pub fn cable_occupe(&self) -> bool {
        self.marche && !self.cable && self.liste.cable().is_some()
    }
}

pub struct Etat {
    dossier: Dossier,
    reglages: Mutex<Reglages>,
    commande: Mutex<Option<Commande>>,
    pub partage: Arc<Partage>,
    banque: Mutex<HashMap<String, Echantillon>>,
    pub audio: Mutex<EtatAudio>,
    a_sauver: AtomicBool,
    /// Demande de rouvrir les cartes son.
    pub relancer: AtomicBool,
    /// On écrit dans un champ de texte : les raccourcis attendent.
    pub saisie: AtomicBool,
    /// Action qui attend sa touche.
    pub capture: Mutex<Option<Action>>,
    /// Touche qui maintient la transformation en ce moment.
    maintenue: Mutex<Option<u16>>,
    pub message: Mutex<Option<(String, Instant)>>,
    pub ctx: OnceLock<eframe::egui::Context>,
    pub pose: Mutex<Pose>,
    pub livrees: Vec<Voix>,
    pub communaute: Mutex<Vec<Voix>>,
    pub maj: Mutex<Etape>,
    pub phrase: Mutex<Option<Arc<Vec<f32>>>>,
    /// Bruitage tout juste enregistré : l'écran propose de le nommer et de le couper.
    pub son_a_regler: Mutex<Option<String>>,
    /// L'enregistrement qui finit ne doit pas être gardé.
    prise_jetee: Mutex<bool>,
}

impl Etat {
    /// Lit tout ce qui est gardé sur le PC, sans lancer aucun fil.
    fn nouveau(dossier: Dossier) -> Self {
        let livrees = catalogue::livrees();
        let (reglages, abimes) = Reglages::lire(&dossier, &livrees);
        if reglages.ma_note > 0.0 {
            psola::fixer_habitude(reglages.ma_note);
        }
        let etat = Self {
            reglages: Mutex::new(reglages),
            commande: Mutex::default(),
            partage: Partage::new(),
            banque: Mutex::default(),
            audio: Mutex::default(),
            a_sauver: false.into(),
            relancer: true.into(),
            saisie: false.into(),
            capture: Mutex::default(),
            maintenue: Mutex::default(),
            message: Mutex::default(),
            ctx: OnceLock::new(),
            pose: Mutex::default(),
            livrees,
            communaute: Mutex::new(communaute::gardees(&dossier)),
            maj: Mutex::default(),
            phrase: Mutex::new(temoin::lire(&dossier.phrase()).map(Arc::new)),
            son_a_regler: Mutex::default(),
            prise_jetee: Mutex::default(),
            dossier,
        };
        if abimes {
            etat.dire("Tes réglages étaient illisibles : ils sont mis de côté, on repart de zéro");
        }
        etat.appliquer();
        etat
    }

    /// Ouvre l'appli. Rien ici n'attend la carte son ni Internet : chacun a son fil.
    /// `apres_maj` : l'appli vient de se remplacer et de se relancer.
    pub fn demarrer(dossier: Dossier, apres_maj: bool) -> Arc<Self> {
        let etat = Arc::new(Self::nouveau(dossier));
        let lancer = |travail: fn(&Etat)| {
            let etat = etat.clone();
            std::thread::spawn(move || travail(&etat));
        };
        lancer(Self::veiller);
        lancer(Self::charger_sons);
        let suivi = etat.clone();
        std::thread::spawn(move || suivi.suivre_github(apres_maj));
        let clavier = etat.clone();
        touches::surveiller(move |touche, enfoncee| clavier.touche(touche, enfoncee));
        etat
    }

    /// Le fil de fond, tant que l'appli est ouverte.
    fn veiller(&self) {
        let mut gardien = cartes::Gardien::default();
        loop {
            gardien.passer(self);
            self.entretenir();
            std::thread::sleep(CADENCE);
        }
    }

    fn entretenir(&self) {
        if let Some(commande) = &mut *verrou(&self.commande) {
            commande.vider_rebuts();
        }
        self.ranger_phrase();
        self.ranger_prise();
        self.retenir_note();
        self.ecrire();
        if instance::appelee(&self.dossier) {
            self.se_montrer();
        }
    }

    fn retenir_note(&self) {
        let note = psola::habitude();
        let mut reglages = self.r();
        if (reglages.ma_note - note).abs() > ECART_DE_NOTE {
            reglages.ma_note = note;
            self.sauver();
        }
    }

    /// Les réglages. Ne pas garder le verrou en appelant une autre méthode de l'état.
    pub fn r(&self) -> MutexGuard<'_, Reglages> {
        verrou(&self.reglages)
    }

    pub fn lire<T: Clone>(&self, donnee: &Mutex<T>) -> T {
        verrou(donnee).clone()
    }

    pub fn repeindre(&self) {
        if let Some(contexte) = self.ctx.get() {
            contexte.request_repaint();
        }
    }

    /// Ramène la fenêtre devant.
    fn se_montrer(&self) {
        use eframe::egui::ViewportCommand;
        if let Some(contexte) = self.ctx.get() {
            contexte.send_viewport_cmd(ViewportCommand::Minimized(false));
            contexte.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    /// Affiche un message quelques secondes en bas de la fenêtre.
    pub fn dire(&self, message: impl Into<String>) {
        *verrou(&self.message) = Some((message.into(), Instant::now()));
        self.repeindre();
    }

    /// Demande d'écrire les réglages au prochain passage du fil de fond.
    pub fn sauver(&self) {
        self.a_sauver.store(true, Relaxed);
    }

    /// Écrit les réglages s'ils ont changé.
    pub fn ecrire(&self) {
        // Un seul fil écrit à la fois : la fenêtre qui se ferme et le fil de fond se croisent.
        static ECRITURE: Mutex<()> = Mutex::new(());
        let _seul = verrou(&ECRITURE);
        if !self.a_sauver.swap(false, Relaxed) {
            return;
        }
        let copie = self.r().clone();
        if copie.ecrire(&self.dossier).is_err() {
            self.dire("Impossible d'enregistrer les réglages");
        }
    }

    /// Envoie un ordre au fil audio. Sans carte son ouverte, il est oublié.
    pub fn ordre(&self, ordre: Ordre) {
        if let Some(commande) = &mut *verrou(&self.commande) {
            commande.envoyer(ordre);
        }
    }

    /// Recopie les réglages simples vers le fil audio.
    pub fn appliquer(&self) {
        let reglages = self.r();
        let partage = &self.partage;
        partage.actif.store(reglages.actif, Relaxed);
        partage.ecoute.store(reglages.ecoute, Relaxed);
        partage.anti_bruit.store(reglages.anti_bruit, Relaxed);
        partage.volume_auto.store(reglages.volume_auto, Relaxed);
        partage.sons_micro.store(reglages.sons_micro, Relaxed);
        partage.regler_volumes(Volumes {
            micro: Part(reglages.vol_micro),
            casque: Part(reglages.vol_ecoute),
            bruitages: Part(reglages.vol_sons),
        });
        partage.regler_porte(Decibels(reglages.porte_db));
        self.sauver();
    }
}

/// Identifiant unique d'une voix ou d'un son créé sur ce PC.
fn nouvel_id(prefixe: &str) -> String {
    static NUMERO: AtomicU32 = AtomicU32::new(0);
    let instant = std::time::UNIX_EPOCH
        .elapsed()
        .map_or(0, |duree| duree.as_millis());
    format!("{prefixe}-{instant:x}-{}", NUMERO.fetch_add(1, Relaxed))
}
