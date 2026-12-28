//! Le câble qui relie les pastilles : il vibre avec le micro, puis avec la voix transformée.
use super::{disposition::Disposition, toile::Scene};
use crate::interface::{
    Niveaux,
    theme::{OR, voile},
};
use eframe::egui::{Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::f32::consts::PI;

/// Un point du câble tous les quelques pixels.
const PAS: f32 = 4.0;

pub fn peindre(scene: &Scene, niveaux: Niveaux) {
    let fil = tracer(scene, niveaux);
    let force = if scene.actif { 1.0 } else { 0.4 };
    let lueur = voile(OR, force * (0.07 + 0.1 * niveaux.sortie.min(1.0)));
    let epaisseur = 9.0 * scene.echelle;
    let peintre = &scene.peintre;
    peintre.add(Shape::line(fil.clone(), Stroke::new(epaisseur, lueur)));
    peintre.add(Shape::line(fil, Stroke::new(2.2, voile(OR, 0.7 * force))));
}

fn tracer(scene: &Scene, niveaux: Niveaux) -> Vec<Pos2> {
    let mut fil = vec![];
    let mut parcouru = 0.0;
    let bouts = scene.centres.len() - 1;
    for (i, paire) in scene.centres.windows(2).enumerate() {
        let (de, vers) = (paire[0], paire[1]);
        if scene.disposition.en_bout(i) {
            retour(&mut fil, scene.zone, &scene.disposition, de, vers);
            continue;
        }
        let avance = i as f32 / bouts as f32;
        let niveau = niveaux.micro * (1.0 - avance) + niveaux.sortie * avance;
        let amplitude = niveau.min(1.0).powf(0.6) * 15.0 * scene.echelle + 0.6;
        vibrer(&mut fil, &mut parcouru, scene.instant, amplitude, de, vers);
    }
    fil
}

fn vibrer(
    fil: &mut Vec<Pos2>,
    parcouru: &mut f32,
    instant: f32,
    amplitude: f32,
    de: Pos2,
    vers: Pos2,
) {
    let ecart = vers - de;
    // Deux pastilles qui se croisent pendant un déplacement : un trait droit suffit.
    if ecart.x < PAS {
        fil.extend([de, vers]);
        return;
    }
    for i in 0..=(ecart.x / PAS) as usize {
        let avance = i as f32 * PAS;
        *parcouru += PAS;
        let x = *parcouru;
        let onde = (x * 0.085 - instant * 9.0).sin() + 0.5 * (x * 0.19 + instant * 7.0).sin();
        // Rien ne bouge aux deux bouts, là où le câble est branché.
        let part = avance / ecart.x;
        let ventre = (part * PI).sin();
        fil.push(de + part * ecart + vec2(0.0, amplitude * ventre * onde));
    }
    fil.push(vers);
}

/// Le câble longe le bord et revient à gauche, pour la ligne suivante.
fn retour(fil: &mut Vec<Pos2>, zone: Rect, disposition: &Disposition, de: Pos2, vers: Pos2) {
    const ARRONDI: f32 = 14.0;
    const COIN: f32 = ARRONDI * 0.3;
    let (droite, gauche) = (zone.right() - 12.0, zone.left() + 12.0);
    let milieu = de.y + disposition.pas.y * 0.585;
    fil.extend([
        de,
        pos2(droite - ARRONDI, de.y),
        pos2(droite - COIN, de.y + COIN),
        pos2(droite, de.y + ARRONDI),
        pos2(droite, milieu - ARRONDI),
        pos2(droite - COIN, milieu - COIN),
        pos2(droite - ARRONDI, milieu),
        pos2(gauche + ARRONDI, milieu),
        pos2(gauche + COIN, milieu + COIN),
        pos2(gauche, milieu + ARRONDI),
        pos2(gauche, vers.y - ARRONDI),
        pos2(gauche + COIN, vers.y - COIN),
        pos2(gauche + ARRONDI, vers.y),
        vers,
    ]);
}
