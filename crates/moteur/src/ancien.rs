//! Réglages des versions 0.1 et 0.2, quand l'ordre des effets était fixe. Ne sert plus qu'à
//! relire les voix enregistrées et les codes de ce temps-là.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Ambiance {
    #[default]
    Aucune,
    Vent,
    Feu,
    Pluie,
    Grotte,
    Magie,
    Radio,
    Outretombe,
}

/// Une voix ajoutée par-dessus la principale (démon, chœur...).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Couche {
    pub hauteur: f32,
    pub timbre: f32,
    pub volume: f32,
    pub retard_ms: f32,
}
impl Default for Couche {
    fn default() -> Self {
        Self {
            hauteur: 0.0,
            timbre: 0.0,
            volume: 0.5,
            retard_ms: 0.0,
        }
    }
}

pub const MAX_COUCHES: usize = 4;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub hauteur: f32,
    pub timbre: f32, // demi-tons
    pub monotone: f32,
    pub note: f32, // 0..1, Hz
    pub vibrato: f32,
    pub vibrato_hz: f32, // demi-tons, Hz
    pub souffle: f32,
    pub rauque: f32, // 0..1
    pub couches: Vec<Couche>,
    pub anneau: f32,
    pub anneau_hz: f32, // modulation en anneau
    pub saturation: f32,
    pub ecrasement: f32, // 0..1
    pub coupe_bas: f32,
    pub coupe_haut: f32, // Hz
    pub graves: f32,
    pub mediums: f32,
    pub aigus: f32, // dB
    pub choeur: f32,
    pub tremolo: f32,
    pub tremolo_hz: f32,
    pub echo: f32,
    pub echo_ms: f32,
    pub echo_retour: f32,
    pub reverb: f32,
    pub reverb_taille: f32,
    pub ambiance: Ambiance,
    pub ambiance_volume: f32,
    pub gain: f32, // dB
}
impl Default for Params {
    fn default() -> Self {
        Self {
            hauteur: 0.0,
            timbre: 0.0,
            monotone: 0.0,
            note: 110.0,
            vibrato: 0.0,
            vibrato_hz: 5.0,
            souffle: 0.0,
            rauque: 0.0,
            couches: vec![],
            anneau: 0.0,
            anneau_hz: 60.0,
            saturation: 0.0,
            ecrasement: 0.0,
            coupe_bas: 20.0,
            coupe_haut: 20000.0,
            graves: 0.0,
            mediums: 0.0,
            aigus: 0.0,
            choeur: 0.0,
            tremolo: 0.0,
            tremolo_hz: 5.0,
            echo: 0.0,
            echo_ms: 250.0,
            echo_retour: 0.35,
            reverb: 0.0,
            reverb_taille: 0.5,
            ambiance: Ambiance::Aucune,
            ambiance_volume: 0.3,
            gain: 0.0,
        }
    }
}
fn borne(v: &mut f32, a: f32, b: f32, defaut: f32) {
    *v = if v.is_finite() { v.clamp(a, b) } else { defaut }
}
impl Params {
    /// Ramène tout dans des bornes sûres : un code partagé peut contenir n'importe quoi.
    pub fn assainir(mut self) -> Self {
        borne(&mut self.hauteur, -24.0, 24.0, 0.0);
        borne(&mut self.timbre, -12.0, 12.0, 0.0);
        borne(&mut self.monotone, 0.0, 1.0, 0.0);
        borne(&mut self.note, 50.0, 500.0, 110.0);
        borne(&mut self.vibrato, 0.0, 4.0, 0.0);
        borne(&mut self.vibrato_hz, 0.1, 14.0, 5.0);
        borne(&mut self.souffle, 0.0, 1.0, 0.0);
        borne(&mut self.rauque, 0.0, 1.0, 0.0);
        self.couches.truncate(MAX_COUCHES);
        for c in &mut self.couches {
            borne(&mut c.hauteur, -24.0, 24.0, 0.0);
            borne(&mut c.timbre, -12.0, 12.0, 0.0);
            borne(&mut c.volume, 0.0, 1.0, 0.5);
            borne(&mut c.retard_ms, 0.0, 150.0, 0.0);
        }
        borne(&mut self.anneau, 0.0, 1.0, 0.0);
        borne(&mut self.anneau_hz, 5.0, 1500.0, 60.0);
        borne(&mut self.saturation, 0.0, 1.0, 0.0);
        borne(&mut self.ecrasement, 0.0, 1.0, 0.0);
        borne(&mut self.coupe_bas, 20.0, 2000.0, 20.0);
        borne(&mut self.coupe_haut, 300.0, 20000.0, 20000.0);
        for g in [&mut self.graves, &mut self.mediums, &mut self.aigus] {
            borne(g, -18.0, 18.0, 0.0)
        }
        borne(&mut self.choeur, 0.0, 1.0, 0.0);
        borne(&mut self.tremolo, 0.0, 1.0, 0.0);
        borne(&mut self.tremolo_hz, 0.1, 40.0, 5.0);
        borne(&mut self.echo, 0.0, 1.0, 0.0);
        borne(&mut self.echo_ms, 20.0, 1000.0, 250.0);
        borne(&mut self.echo_retour, 0.0, 0.85, 0.35);
        borne(&mut self.reverb, 0.0, 1.0, 0.0);
        borne(&mut self.reverb_taille, 0.0, 1.0, 0.5);
        borne(&mut self.ambiance_volume, 0.0, 1.0, 0.3);
        borne(&mut self.gain, -24.0, 24.0, 0.0);
        self
    }
}
