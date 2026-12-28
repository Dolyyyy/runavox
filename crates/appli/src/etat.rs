//! État de l'appli, partagé entre l'interface, les raccourcis et l'audio. Tout ce qui doit
//! marcher fenêtre réduite (raccourcis, reprise après débranchement) vit ici.
use crate::{
    audio,
    cable::{self, Pose},
    coeur::{Ordre, Partage},
    communaute,
    effets::Chaine,
    maj::{self, Etape},
    noeuds::Recette,
    phrase,
    params::Params,
    psola,
    sons::{self, Echantillon},
    touches::{self, Touche},
    voix::{self, Voix},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{Sender, channel},
    },
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Action {
    Transformer,
    Maintenir,
    Ecouter,
    Muet,
    StopSons,
    Hasard,
    Voix(String),
    Son(String),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Son {
    pub id: String,
    pub nom: String,
    pub fichier: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Reglages {
    pub micro: String,
    pub jeu: String,
    pub casque: String,
    pub voix: String,
    pub actif: bool,
    pub ecoute: bool,
    pub anti_bruit: bool,
    pub sons_micro: bool,
    pub vol_micro: f32,
    pub vol_ecoute: f32,
    pub vol_sons: f32,
    pub porte_db: f32,
    pub mes_voix: Vec<Voix>,
    pub reglees: HashMap<String, Recette>,
    /// Retouches des versions 0.1 et 0.2 : gardées une seule fois, comme voix à part.
    #[serde(skip_serializing)]
    pub retouches: HashMap<String, Params>,
    pub ma_note: f32,
    pub favoris: Vec<String>,
    pub sons: Vec<Son>,
    pub vol_son: HashMap<String, f32>,
    pub boucles: Vec<String>,
    pub touches: Vec<(Action, Touche)>,
    /// Micro et sortie de Windows avant l'arrivée du câble, pour les remettre s'il a pris leur place.
    pub avant_cable: Option<(String, String)>,
    pub maj_auto: bool,
    pub pseudo: String,
    /// Rejouer la phrase témoin dès qu'on clique sur une voix.
    pub phrase_auto: bool,
    pub phrase_boucle: bool,
    /// Faire aussi entendre la phrase témoin en jeu, comme si on la disait.
    pub phrase_en_jeu: bool,
}
impl Default for Reglages {
    fn default() -> Self {
        Self {
            micro: String::new(),
            jeu: String::new(),
            casque: String::new(),
            voix: "narrateur".into(),
            actif: true,
            ecoute: false,
            anti_bruit: true,
            sons_micro: true,
            vol_micro: 1.0,
            vol_ecoute: 0.8,
            vol_sons: 0.7,
            porte_db: -50.0,
            mes_voix: vec![],
            reglees: HashMap::new(),
            retouches: HashMap::new(),
            ma_note: 0.0,
            favoris: vec![],
            sons: vec![],
            vol_son: HashMap::new(),
            boucles: vec![],
            touches: vec![],
            avant_cable: None,
            maj_auto: true,
            pseudo: String::new(),
            phrase_auto: true,
            phrase_boucle: false,
            phrase_en_jeu: false,
        }
    }
}

#[derive(Default, Clone)]
pub struct EtatAudio {
    pub liste: audio::Liste,
    pub erreur: Option<String>,
    pub marche: bool,
    pub cable: bool,
}

pub struct Etat {
    r: Mutex<Reglages>,
    tx: Mutex<Option<Sender<Ordre>>>,
    pub partage: Arc<Partage>,
    pub banque: Mutex<HashMap<String, Echantillon>>,
    pub audio: Mutex<EtatAudio>,
    a_sauver: AtomicBool,
    pub relancer: AtomicBool,
    pub saisie: AtomicBool,
    pub capture: Mutex<Option<Action>>,
    pub message: Mutex<Option<(String, Instant)>>,
    pub ctx: OnceLock<eframe::egui::Context>,
    pub pose: Mutex<Pose>,
    pub livrees: Vec<Voix>,
    pub communaute: Mutex<Vec<Voix>>,
    pub maj: Mutex<Etape>,
    pub phrase: Mutex<Option<Arc<Vec<f32>>>>,
}

pub fn dossier() -> PathBuf {
    let b = std::env::var_os("RUNAVOX_DONNEES")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Runavox")))
        .unwrap_or_else(|| std::env::temp_dir().join("runavox"));
    let _ = std::fs::create_dir_all(b.join("sons"));
    b
}
fn fichier_phrase() -> PathBuf {
    dossier().join("phrase.wav")
}
fn verrou<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Etat {
    pub fn demarrer() -> Arc<Self> {
        let f = dossier().join("reglages.json");
        let lu = std::fs::read(&f).ok();
        let mut r: Reglages = match &lu {
            Some(b) => serde_json::from_slice(b).unwrap_or_else(|_| {
                let _ = std::fs::copy(&f, dossier().join("reglages-abimes.json"));
                Reglages::default()
            }),
            None => Reglages::default(),
        };
        let livrees = voix::livrees();
        let mut l: Vec<_> = std::mem::take(&mut r.retouches).into_iter().collect();
        l.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, p) in l {
            if let Some(v) = livrees.iter().find(|v| v.id == id) {
                r.mes_voix.push(voix::nettoyer(Voix {
                    id: nouvel_id("v"),
                    nom: format!("{} (avant 0.3)", v.nom),
                    recette: Recette::ancienne(&p),
                    ..v.clone()
                }))
            }
        }
        if r.ma_note > 0.0 {
            psola::fixer_habitude(r.ma_note)
        }
        let e = Arc::new(Self {
            r: Mutex::new(r),
            tx: Mutex::new(None),
            partage: Partage::new(),
            banque: Default::default(),
            audio: Default::default(),
            a_sauver: false.into(),
            relancer: true.into(),
            saisie: false.into(),
            capture: Default::default(),
            message: Default::default(),
            ctx: OnceLock::new(),
            pose: Default::default(),
            livrees,
            communaute: Mutex::new(communaute::gardees()),
            maj: Default::default(),
            phrase: Mutex::new(phrase::lire(&fichier_phrase()).map(Arc::new)),
        });
        e.appliquer();
        let x = e.clone();
        std::thread::spawn(move || x.garder());
        let x = e.clone();
        std::thread::spawn(move || {
            let l: Vec<Son> = x.r().sons.clone();
            for b in sons::LIVRES {
                let s = Arc::new(sons::fabriquer(b.id));
                verrou(&x.banque).insert(b.id.into(), s);
            }
            for s in l {
                if let Ok(d) = sons::charger(&dossier().join("sons").join(&s.fichier)) {
                    verrou(&x.banque).insert(s.id, Arc::new(d));
                }
            }
            x.repeindre()
        });
        let x = e.clone();
        std::thread::spawn(move || x.suivre_github());
        let x = e.clone();
        touches::surveiller(move |t, b| x.touche(t, b));
        e
    }
    /// Au démarrage, installe tout de suite une nouvelle version. Ensuite, regarde toutes les
    /// heures et se contente de la proposer.
    fn suivre_github(self: Arc<Self>) {
        maj::nettoyer();
        let relance = std::env::args().any(|a| a == "--apres-maj");
        let mut debut = true;
        loop {
            if maj::active()
                && !(debut && relance)
                && let Ok(Some(a)) = maj::chercher()
            {
                if debut && self.r().maj_auto {
                    self.mettre_a_jour(a)
                } else {
                    *verrou(&self.maj) = Etape::Disponible(a)
                }
                self.repeindre()
            }
            debut = false;
            if let Ok(l) = communaute::telecharger() {
                *verrou(&self.communaute) = l;
                self.repeindre()
            }
            std::thread::sleep(Duration::from_secs(3600));
        }
    }
    fn mettre_a_jour(&self, a: maj::Annonce) {
        let v = a.version.clone();
        let dit = |p: u8| {
            *verrou(&self.maj) = Etape::Telecharge(v.clone(), p);
            self.repeindre()
        };
        dit(0);
        match maj::installer(&a, dit) {
            Ok(()) => {
                self.sauver();
                self.ecrire();
                maj::relancer()
            }
            Err(e) => {
                *verrou(&self.maj) = Etape::Echec(e);
                self.repeindre()
            }
        }
    }
    pub fn lancer_maj(self: &Arc<Self>, a: maj::Annonce) {
        let x = self.clone();
        std::thread::spawn(move || x.mettre_a_jour(a));
    }
    pub fn r(&self) -> MutexGuard<'_, Reglages> {
        verrou(&self.r)
    }
    pub fn lire<T>(&self, m: &Mutex<T>) -> T
    where
        T: Clone,
    {
        verrou(m).clone()
    }
    pub fn repeindre(&self) {
        if let Some(c) = self.ctx.get() {
            c.request_repaint()
        }
    }
    pub fn dire(&self, s: impl Into<String>) {
        *verrou(&self.message) = Some((s.into(), Instant::now()));
        self.repeindre()
    }
    pub fn sauver(&self) {
        self.a_sauver.store(true, Relaxed)
    }
    pub fn ecrire(&self) {
        if !self.a_sauver.swap(false, Relaxed) {
            return;
        }
        let j = serde_json::to_vec_pretty(&*self.r()).unwrap_or_default();
        let d = dossier();
        if std::fs::write(d.join("reglages.tmp"), j)
            .and_then(|_| std::fs::rename(d.join("reglages.tmp"), d.join("reglages.json")))
            .is_err()
        {
            self.dire("Impossible d'enregistrer les réglages")
        }
    }
    pub fn ordre(&self, o: Ordre) {
        if let Some(t) = &*verrou(&self.tx) {
            let _ = t.send(o);
        }
    }

    /// Recopie les réglages simples vers le fil audio.
    pub fn appliquer(&self) {
        let r = self.r();
        let p = &self.partage;
        p.actif.store(r.actif, Relaxed);
        p.ecoute.store(r.ecoute, Relaxed);
        p.anti_bruit.store(r.anti_bruit, Relaxed);
        p.sons_micro.store(r.sons_micro, Relaxed);
        p.set_vol_micro(r.vol_micro);
        p.set_vol_ecoute(r.vol_ecoute);
        p.set_vol_sons(r.vol_sons);
        p.set_porte_db(r.porte_db);
        drop(r);
        self.sauver()
    }

    /// Surveille les cartes son : ouverture, débranchement, câble installé entre-temps.
    fn garder(self: Arc<Self>) {
        let mut flux: Option<audio::Flux> = None;
        let mut essai = Instant::now() - Duration::from_secs(60);
        loop {
            let demande = self.relancer.swap(false, Relaxed);
            let panne = flux.as_ref().is_some_and(|f| f.panne.load(Relaxed));
            let a = self.lire(&self.audio);
            let attente = essai.elapsed() > Duration::from_secs(if a.marche { 5 } else { 2 });
            let mut nouveau = false;
            if !demande && !panne && a.marche && !a.cable && attente {
                essai = Instant::now();
                nouveau = audio::lister().cable().is_some()
            }
            if demande || nouveau || ((panne || !a.marche) && attente) {
                essai = Instant::now();
                flux = None;
                let _ = &flux;
                let mut liste = audio::lister();
                if self.garder_defauts(&liste) {
                    liste = audio::lister()
                }
                if liste.cable().is_some() {
                    *verrou(&self.pose) = Pose::Rien
                }
                let (mut m, mut j, mut c) = {
                    let r = self.r();
                    (r.micro.clone(), r.jeu.clone(), r.casque.clone())
                };
                // VB-CABLE se met souvent par défaut à l'installation : s'écouter ou parler dedans ferait une boucle.
                if m.is_empty() || !liste.micros.iter().any(|x| x.id == m) {
                    m = liste.micro_normal()
                }
                if c.is_empty() || !liste.sorties.iter().any(|x| x.id == c) {
                    c = liste.casque_normal()
                }
                if j.is_empty() || !liste.sorties.iter().any(|x| x.id == j) {
                    j = liste.cable().map(|x| x.id.clone()).unwrap_or_default()
                }
                let (t, rx) = channel();
                let p = self.courante().recette;
                let res = audio::ouvrir(&m, &j, &c, rx, self.partage.clone(), &p);
                let mut n = EtatAudio {
                    cable: !j.is_empty(),
                    liste,
                    erreur: None,
                    marche: false,
                };
                match res {
                    Ok(f) => {
                        n.erreur = f.avis.clone();
                        n.marche = true;
                        flux = Some(f);
                        *verrou(&self.tx) = Some(t)
                    }
                    Err(e) => {
                        n.erreur = Some(e);
                        *verrou(&self.tx) = None
                    }
                }
                *verrou(&self.audio) = n;
                self.repeindre();
            }
            self.ranger_phrase();
            let h = psola::habitude();
            {
                let mut r = self.r();
                if (r.ma_note - h).abs() > 4.0 {
                    r.ma_note = h;
                    drop(r);
                    self.sauver()
                }
            }
            self.ecrire();
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// Retient les appareils par défaut tant que le câble n'est pas là, et les remet une seule
    /// fois s'il a pris leur place. Vrai si quelque chose a changé.
    fn garder_defauts(&self, l: &audio::Liste) -> bool {
        let virtuel = |v: &[audio::Appareil], id: &str| {
            v.iter()
                .find(|a| a.id == id)
                .is_some_and(|a| audio::virtuel(&a.nom))
        };
        let (vm, vs) = (
            virtuel(&l.micros, &l.micro_defaut),
            virtuel(&l.sorties, &l.sortie_defaut),
        );
        if l.cable().is_none() {
            if !vm && !vs && !l.sortie_defaut.is_empty() {
                let n = Some((l.micro_defaut.clone(), l.sortie_defaut.clone()));
                let mut r = self.r();
                if r.avant_cable != n {
                    r.avant_cable = n;
                    drop(r);
                    self.sauver()
                }
            }
            return false;
        }
        let Some((m, s)) = self.r().avant_cable.take() else {
            return false;
        };
        self.sauver();
        let mut fait = false;
        if vs && l.sorties.iter().any(|a| a.id == s) {
            fait |= cable::mettre_par_defaut(&s)
        }
        if vm && l.micros.iter().any(|a| a.id == m) {
            fait |= cable::mettre_par_defaut(&m)
        }
        if fait {
            self.dire("Ton casque et ton micro sont restés ceux de Windows")
        } else if vs {
            self.dire("Windows utilise le câble comme sortie : remets ton casque dans les paramètres de son")
        }
        fait
    }
    pub fn installer_cable(self: &Arc<Self>, visible: bool) {
        {
            let mut p = verrou(&self.pose);
            if *p == Pose::EnCours {
                return;
            }
            *p = Pose::EnCours
        }
        let x = self.clone();
        std::thread::spawn(move || {
            let mut p = cable::installer(visible);
            // Souvent le câble est utilisable tout de suite, sinon il faut redémarrer.
            if p == Pose::Redemarrer {
                for _ in 0..12 {
                    if audio::lister().cable().is_some() {
                        p = Pose::Rien;
                        x.relancer.store(true, Relaxed);
                        x.dire("Micro virtuel installé");
                        break;
                    }
                    std::thread::sleep(Duration::from_secs(1))
                }
            }
            *verrou(&x.pose) = p;
            x.repeindre()
        });
    }

    pub fn toutes(&self, r: &Reglages) -> Vec<Voix> {
        r.mes_voix
            .iter()
            .chain(&self.livrees)
            .cloned()
            .chain(self.lire(&self.communaute))
            .collect()
    }
    fn trouver(&self, r: &Reglages, id: &str) -> Option<Voix> {
        let mut v = r
            .mes_voix
            .iter()
            .chain(&self.livrees)
            .find(|v| v.id == id)
            .cloned()
            .or_else(|| {
                verrou(&self.communaute)
                    .iter()
                    .find(|v| v.id == id)
                    .cloned()
            })?;
        if let Some(p) = r.reglees.get(id) {
            v.recette = p.clone()
        }
        Some(v)
    }
    pub fn courante(&self) -> Voix {
        let r = self.r();
        self.trouver(&r, &r.voix)
            .unwrap_or_else(|| self.livrees[0].clone())
    }
    pub fn choisir(&self, id: &str) {
        {
            let mut r = self.r();
            if self.trouver(&r, id).is_none() {
                return;
            }
            r.voix = id.into();
            r.actif = true
        }
        self.appliquer();
        self.lancer();
        self.repeindre()
    }
    /// Choisir une voix depuis l'écran : elle se fait entendre sur la phrase témoin.
    pub fn essayer(&self, id: &str) {
        self.choisir(id);
        if self.r().phrase_auto {
            self.jouer_phrase()
        }
    }
    /// Range la phrase que le fil audio vient de finir d'enregistrer, et la fait entendre.
    fn ranger_phrase(&self) {
        let Some(dite) = verrou(&self.partage.phrase_dite).take() else {
            return;
        };
        let Some(son) = phrase::rogner(&dite) else {
            self.dire("Je n'ai rien entendu : vérifie ton micro et recommence");
            return;
        };
        if phrase::ecrire(&fichier_phrase(), &son).is_err() {
            self.dire("Impossible de garder ta phrase pour la prochaine fois")
        }
        *verrou(&self.phrase) = Some(Arc::new(son));
        self.jouer_phrase();
        self.repeindre()
    }
    /// Fait dire la phrase témoin à la voix en cours. Sans phrase enregistrée, ne fait rien.
    pub fn jouer_phrase(&self) {
        let Some(son) = self.lire(&self.phrase) else {
            return;
        };
        let chaine = Box::new(Chaine::new(&self.courante().recette));
        let (boucle, en_jeu) = {
            let r = self.r();
            (r.phrase_boucle, r.phrase_en_jeu)
        };
        self.ordre(Ordre::JouerPhrase(Box::new(phrase::Lecture::new(
            son, chaine, boucle, en_jeu,
        ))))
    }
    pub fn enregistrer_phrase(&self) {
        self.ordre(Ordre::Enregistrer(Vec::with_capacity(phrase::DUREE_MAX)))
    }
    pub fn effacer_phrase(&self) {
        self.ordre(Ordre::CouperPhrase);
        *verrou(&self.phrase) = None;
        let _ = std::fs::remove_file(fichier_phrase());
        self.repeindre()
    }
    pub fn etape_phrase(&self) -> phrase::Etape {
        phrase::Etape::depuis(self.partage.phrase_etape.load(Relaxed))
    }
    /// Prépare la chaîne ici, pour que le fil audio n'ait qu'à la brancher.
    fn lancer(&self) {
        self.ordre(Ordre::Voix(Box::new(Chaine::new(&self.courante().recette))))
    }
    /// Modifie la voix en cours, en direct.
    pub fn retoucher(&self, r: Recette) {
        let avant = self.courante().recette;
        {
            let mut z = self.r();
            let id = z.voix.clone();
            if let Some(v) = z.mes_voix.iter_mut().find(|v| v.id == id) {
                v.recette = r.clone()
            } else if self.livrees.iter().any(|v| v.id == id && v.recette == r) {
                z.reglees.remove(&id);
            } else {
                z.reglees.insert(id, r.clone());
            }
        }
        if avant.meme_forme(&r) {
            self.ordre(Ordre::Regler(r))
        } else {
            self.lancer();
            if self.etape_phrase() == phrase::Etape::Joue {
                self.jouer_phrase()
            }
        }
        self.sauver()
    }
    pub fn retablir(&self) {
        {
            let mut r = self.r();
            let id = r.voix.clone();
            r.reglees.remove(&id);
        }
        self.lancer();
        self.sauver()
    }
    pub fn ajouter_voix(&self, mut v: Voix) {
        v = voix::nettoyer(v);
        v.id = nouvel_id("v");
        let id = v.id.clone();
        self.r().mes_voix.push(v);
        self.choisir(&id)
    }
    pub fn supprimer_voix(&self, id: &str) {
        {
            let mut r = self.r();
            r.mes_voix.retain(|v| v.id != id);
            r.favoris.retain(|v| v != id);
            r.touches.retain(|(a, _)| *a != Action::Voix(id.into()))
        }
        self.choisir("narrateur")
    }

    pub fn jouer(&self, id: &str) {
        let deja = verrou(&self.banque).get(id).cloned();
        let Some(son) = deja.or_else(|| {
            sons::LIVRES
                .iter()
                .any(|b| b.id == id)
                .then(|| Arc::new(sons::fabriquer(id)))
        }) else {
            self.dire("Ce son n'est pas encore chargé");
            return;
        };
        let (volume, boucle) = {
            let r = self.r();
            (
                r.vol_son.get(id).copied().unwrap_or(1.0),
                r.boucles.iter().any(|b| b == id) != id.starts_with("l-"),
            )
        };
        if boucle && verrou(&self.partage.jouent).iter().any(|(j, _)| j == id) {
            self.ordre(Ordre::Arreter(Some(id.into())))
        } else {
            self.ordre(Ordre::Jouer {
                id: id.into(),
                son,
                volume,
                boucle,
            })
        }
    }
    pub fn ajouter_sons(self: &Arc<Self>, l: Vec<PathBuf>) {
        let x = self.clone();
        std::thread::spawn(move || {
            let mut n = 0;
            for f in l {
                let nom = f
                    .file_stem()
                    .map(|s| s.to_string_lossy().chars().take(28).collect::<String>())
                    .unwrap_or_default();
                match sons::charger(&f) {
                    Err(e) => x.dire(format!("{nom} : {e}")),
                    Ok(d) => {
                        let id = nouvel_id("u");
                        let fichier = format!(
                            "{id}.{}",
                            f.extension().and_then(|e| e.to_str()).unwrap_or("son")
                        );
                        if std::fs::copy(&f, dossier().join("sons").join(&fichier)).is_err() {
                            x.dire("Impossible de copier ce son");
                            continue;
                        }
                        verrou(&x.banque).insert(id.clone(), Arc::new(d));
                        x.r().sons.push(Son { id, nom, fichier });
                        n += 1
                    }
                }
            }
            if n > 0 {
                x.sauver();
                x.dire(if n == 1 {
                    "Son ajouté".to_string()
                } else {
                    format!("{n} sons ajoutés")
                })
            }
        });
    }
    pub fn supprimer_son(&self, id: &str) {
        self.ordre(Ordre::Arreter(Some(id.into())));
        let mut r = self.r();
        if let Some(i) = r.sons.iter().position(|s| s.id == id) {
            let s = r.sons.remove(i);
            let _ = std::fs::remove_file(dossier().join("sons").join(s.fichier));
        }
        r.touches.retain(|(a, _)| *a != Action::Son(id.into()));
        drop(r);
        verrou(&self.banque).remove(id);
        self.sauver()
    }

    pub fn raccourci(&self, a: &Action) -> Option<Touche> {
        self.r()
            .touches
            .iter()
            .find(|(x, _)| x == a)
            .map(|(_, t)| *t)
    }
    fn touche(&self, t: Touche, bas: bool) {
        if bas {
            let c = verrou(&self.capture).take();
            if let Some(a) = c {
                {
                    let mut r = self.r();
                    r.touches
                        .retain(|(x, y)| *x != a && (t.vk == 0x1B || *y != t));
                    if !matches!(t.vk, 0x1B | 0x2E) {
                        r.touches.push((a, t))
                    }
                }
                self.sauver();
                self.repeindre();
                return;
            }
        }
        if self.saisie.load(Relaxed) {
            return;
        }
        // Maj ou Ctrl peuvent être enfoncés pour courir : on accepte les touches en plus, en
        // préférant le raccourci le plus précis.
        let a = {
            let r = self.r();
            r.touches
                .iter()
                .filter(|(a, x)| {
                    x.vk == t.vk
                        && if bas {
                            (!x.ctrl || t.ctrl) && (!x.alt || t.alt) && (!x.maj || t.maj)
                        } else {
                            *a == Action::Maintenir
                        }
                })
                .max_by_key(|(_, x)| x.ctrl as u8 + x.alt as u8 + x.maj as u8)
                .map(|(a, _)| a.clone())
        };
        if let Some(a) = a {
            self.faire(&a, bas)
        }
    }
    pub fn faire(&self, a: &Action, bas: bool) {
        match a {
            Action::Transformer => {
                let mut r = self.r();
                r.actif = !r.actif
            }
            Action::Maintenir => self.r().actif = bas,
            Action::Ecouter => {
                let mut r = self.r();
                r.ecoute = !r.ecoute
            }
            Action::Muet => {
                self.partage.muet.fetch_xor(true, Relaxed);
            }
            Action::StopSons => self.ordre(Ordre::Arreter(None)),
            Action::Hasard => {
                let l = self.toutes(&self.r());
                let n = Instant::now().elapsed().as_nanos() as usize
                    ^ std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.subsec_nanos() as usize / 101);
                self.choisir(&l[n % l.len()].id);
                return;
            }
            Action::Voix(v) => {
                let deja = {
                    let r = self.r();
                    r.voix == *v && r.actif
                };
                if deja {
                    self.r().actif = false
                } else {
                    self.choisir(v);
                    return;
                }
            }
            Action::Son(s) => {
                self.jouer(s);
                return;
            }
        }
        self.appliquer();
        self.repeindre()
    }
}
fn nouvel_id(p: &str) -> String {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    format!(
        "{p}-{:x}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis()),
        N.fetch_add(1, Relaxed)
    )
}
