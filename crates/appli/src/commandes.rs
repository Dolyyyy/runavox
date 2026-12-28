//! Commandes sans fenêtre : diagnostic et vérifications de l'exe.
use crate::{
    audio::Choix,
    coeur::{Partage, liaison},
    psola::FE,
    voix,
};

pub fn lancer(a: &[String]) -> bool {
    let Some(q) = a.get(1) else { return false };
    match q.as_str() {
        "--diagnostic" => {
            // ouvre les vraies cartes son trois secondes et note ce qui se passe
            let mut o = format!("Runavox {}\r\n", env!("CARGO_PKG_VERSION"));
            let l = crate::audio::lister();
            let (m, k) = (l.micro_normal(), l.casque_normal());
            let j = l.cable().map(|x| x.id.clone()).unwrap_or_default();
            for (t, v, choisi) in [
                ("Micro", &l.micros, vec![&m]),
                ("Sortie", &l.sorties, vec![&k, &j]),
            ] {
                for x in v {
                    o += &format!(
                        "{t} : {}{}\r\n",
                        x.nom,
                        if choisi.contains(&&x.id) {
                            "  <- choisi"
                        } else {
                            ""
                        }
                    )
                }
            }
            o += if j.is_empty() {
                "Micro virtuel : absent\r\n"
            } else {
                "Micro virtuel : present\r\n"
            };
            let (_commande, reception) = liaison();
            let p = Partage::new();
            let choix = Choix {
                micro: m,
                jeu: j,
                casque: k,
            };
            match crate::audio::ouvrir(&choix, reception, p.clone(), &voix::livrees()[0].recette) {
                Err(e) => o += &format!("ERREUR : {e}\r\n"),
                Ok(f) => {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    use std::sync::atomic::Ordering::Relaxed;
                    o += &format!(
                        "Son recu : {:.2} s sur 3, charge {:.1} %, avis : {}, panne : {}\r\n",
                        p.recus.load(Relaxed) as f32 / FE,
                        p.charge.load(Relaxed) as f32 / 10.0,
                        f.avis.clone().unwrap_or("aucun".into()),
                        f.panne.load(Relaxed)
                    )
                }
            }
            let f = crate::etat::dossier().join("diagnostic.txt");
            let _ = std::fs::write(f, &o);
            println!("{o}")
        }
        #[cfg(windows)]
        "--installer" => {
            let p = crate::cable::installer(false);
            let l = crate::audio::lister();
            let d = crate::cable::mettre_par_defaut(&l.casque_normal());
            let _ = std::fs::write(
                crate::etat::dossier().join("installation.txt"),
                format!("{p:?}, cable {:?}, remise du casque {d}", l.cable()),
            );
        }
        #[cfg(windows)]
        "--deballage" => {
            // vérifie le paquet VB-CABLE embarqué, sans rien installer
            let r = crate::cable::deballer().map(|d| {
                let n = std::fs::read_dir(&d).map_or(0, |l| l.count());
                let t = std::fs::metadata(d.join("VBCABLE_Setup_x64.exe")).map_or(0, |m| m.len());
                let _ = std::fs::remove_dir_all(&d);
                format!("{n} fichiers, installeur de {t} octets")
            });
            let _ = std::fs::write(
                crate::etat::dossier().join("deballage.txt"),
                format!("{r:?}"),
            );
        }
        "--icone" => {
            // fichier .ico contenant un PNG de 256 pixels
            let p = crate::ui::png(&crate::ui::icone_appli(256), 256, 256).unwrap();
            let mut o = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
            o.extend((p.len() as u32).to_le_bytes());
            o.extend(22u32.to_le_bytes());
            o.extend(p);
            std::fs::write(&a[2], o).unwrap()
        }
        _ => return false,
    }
    true
}
