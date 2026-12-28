//! Outils de développement, sans carte son ni fenêtre.
use runavox_moteur::{
    effets::Chaine,
    noeuds::{MODELES, Noeud, Recette},
    psola::FE,
    sons, voix,
};
use std::time::Instant;

fn lire(f: &str) -> Vec<f32> {
    let mut r = hound::WavReader::open(f).expect("wav");
    r.samples::<i16>()
        .map(|s| s.unwrap() as f32 / 32768.0)
        .collect()
}
fn ecrire(f: &str, s: &[f32]) {
    ecrire_wav(std::path::Path::new(f), s).expect("ecriture")
}
pub fn ecrire_wav(f: &std::path::Path, s: &[f32]) -> Result<(), hound::Error> {
    let mut w = hound::WavWriter::create(
        f,
        hound::WavSpec {
            channels: 1,
            sample_rate: 48000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for x in s {
        w.write_sample((x.clamp(-1.0, 1.0) * 32767.0) as i16)?
    }
    w.finalize()
}
/// Volume pendant la parole seulement, pour ne pas compter les silences.
fn volume(s: &[f32]) -> f32 {
    let mut b: Vec<f32> = s
        .chunks(2400)
        .map(|c| c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32)
        .collect();
    b.sort_by(|a, b| b.total_cmp(a));
    let k = (b.len() / 2).max(1);
    10.0 * (b[..k].iter().sum::<f32>() / k as f32).max(1e-12).log10()
}
fn f0(s: &[f32]) -> f32 {
    let mut p = runavox_moteur::psola::Psola::new();
    let mut l = vec![];
    let q = runavox_moteur::psola::Gorge::default();
    for c in s.chunks(240) {
        let mut b = c.to_vec();
        p.traiter(&mut b, &q);
        if p.f0 > 0.0 {
            l.push(p.f0)
        }
    }
    if l.is_empty() {
        return 0.0;
    }
    l.sort_by(f32::total_cmp);
    l[l.len() / 2]
}
fn passer(s: &[f32], p: &Recette) -> (Vec<f32>, f32) {
    let mut c = Chaine::new(p);
    let t = Instant::now();
    let mut o = Vec::with_capacity(s.len());
    for b in s.chunks(480) {
        let mut b = b.to_vec();
        c.traiter(&mut b);
        o.extend(b)
    }
    (o, t.elapsed().as_secs_f32() / (s.len() as f32 / FE) * 100.0)
}

fn lancer(a: &[String]) -> bool {
    let Some(q) = a.get(1) else { return false };
    match q.as_str() {
        "--niveaux" => {
            // mesure le volume de chaque voix et l'écrit dans voix/*.json
            let s: Vec<Vec<f32>> = a[2..].iter().map(|f| lire(f)).collect();
            for v in voix::livrees() {
                let mut p = v.recette.clone();
                p.gain = 0.0;
                p.noeuds.retain(|n| {
                    !matches!(
                        n.modele.genre,
                        runavox_moteur::genres::Genre::Fond | runavox_moteur::genres::Genre::Repos
                    )
                });
                let g = s
                    .iter()
                    .map(|s| (volume(s) - volume(&passer(s, &p).0)).clamp(-18.0, 18.0))
                    .sum::<f32>()
                    / s.len() as f32;
                let f = format!("voix/{}.json", v.id);
                let mut j: voix::Fiche = serde_json::from_slice(
                    &std::fs::read(&f).expect("à lancer depuis la racine du projet"),
                )
                .expect("fiche");
                j.volume = runavox_moteur::unites::Decibels(g).arrondi();
                std::fs::write(f, serde_json::to_string_pretty(&j).unwrap() + "\n").unwrap();
                println!("{} {:.1}", v.id, g)
            }
        }
        "--catalogue" => {
            // rassemble communaute/*.json dans un seul fichier
            let mut l = vec![];
            let mut n: Vec<_> = std::fs::read_dir(&a[2])
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .collect();
            n.sort();
            for p in n {
                let mut f: voix::Fiche = serde_json::from_slice(&std::fs::read(&p).unwrap())
                    .unwrap_or_else(|e| panic!("{} : {e}", p.display()));
                f.id = p.file_stem().unwrap().to_string_lossy().into();
                f.vers_voix(&f.id)
                    .unwrap_or_else(|e| panic!("{} : {e}", p.display()));
                l.push(f)
            }
            std::fs::write(&a[3], serde_json::to_string(&l).unwrap()).unwrap();
            println!("{} voix", l.len())
        }
        "--recevoir" => {
            // ticket GitHub accepté -> communaute/<nom>.json
            let v = |n: &str| std::env::var(n).unwrap_or_default();
            match runavox_moteur::tickets::recevoir(&v("TICKET"), &v("COMPTE")) {
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1)
                }
                Ok(recue) => {
                    let (id, f) = (recue.nom_de_fichier, recue.fiche);
                    let d = std::path::Path::new(&a[2]);
                    let mut nom = id.clone();
                    let mut k = 2;
                    while d.join(format!("{nom}.json")).exists() {
                        nom = format!("{id}-{k}");
                        k += 1
                    }
                    std::fs::write(
                        d.join(format!("{nom}.json")),
                        serde_json::to_string_pretty(&f).unwrap() + "\n",
                    )
                    .unwrap();
                    println!("{nom}")
                }
            }
        }
        "--rendre" => {
            let s = lire(&a[2]);
            let d = &a[3];
            std::fs::create_dir_all(d).unwrap();
            println!(
                "{:<18}{:>8}{:>8}{:>8}{:>8}{:>8}",
                "voix", "f0", "attendu", "volume", "crete", "cpu%"
            );
            let base = f0(&s);
            println!(
                "{:<18}{:>8.0}{:>8}{:>8.1}",
                "(origine)",
                base,
                "",
                volume(&s)
            );
            for v in voix::livrees() {
                let (o, cpu) = passer(&s, &v.recette);
                assert!(o.iter().all(|x| x.is_finite()));
                let crete = o.iter().fold(0f32, |m, x| m.max(x.abs()));
                println!(
                    "{:<18}{:>8.0}{:>8.0}{:>8.1}{:>8.2}{:>8.2}",
                    v.id,
                    f0(&o),
                    base * runavox_moteur::psola::ratio(
                        v.recette
                            .noeuds
                            .iter()
                            .filter(|n| n.modele.genre == runavox_moteur::genres::Genre::Hauteur)
                            .map(|n| n.valeurs[0])
                            .sum::<f32>()
                    ),
                    volume(&o),
                    crete,
                    cpu
                );
                ecrire(&format!("{d}/{}.wav", v.id), &o)
            }
            for b in sons::LIVRES {
                let id = b.id;
                let x = sons::fabriquer(id);
                assert!(x.iter().all(|v| v.is_finite()), "{id}");
                println!(
                    "{id:<18} {:.1}s vol {:.1} crete {:.2}",
                    x.len() as f32 / FE,
                    volume(&x),
                    x.iter().fold(0f32, |m, v| m.max(v.abs()))
                );
                ecrire(&format!("{d}/{id}.wav"), &x)
            }
        }
        "--pastilles" => {
            // chaque effet de la palette, seul, en service puis réglé aux deux bouts
            let s = lire(&a[2]);
            let s = &s[..s.len().min(48000 * 3)];
            for m in MODELES.iter() {
                let mut n = Noeud::de(m);
                let (o, cpu) = passer(
                    s,
                    &Recette {
                        noeuds: vec![n],
                        gain: 0.0,
                    },
                );
                assert!(o.iter().all(|x| x.is_finite()), "{}", m.id);
                let crete = o.iter().fold(0f32, |m, x| m.max(x.abs()));
                let mut pire = 0f32;
                for haut in [false, true] {
                    for (i, r) in m.genre.reglages().iter().enumerate() {
                        n.valeurs[i] = if haut { r.max } else { r.min }
                    }
                    let (o, _) = passer(
                        &s[..48000],
                        &Recette {
                            noeuds: vec![n],
                            gain: 0.0,
                        },
                    );
                    assert!(o.iter().all(|x| x.is_finite()), "{} aux bornes", m.id);
                    pire = pire.max(o.iter().fold(0f32, |m, x| m.max(x.abs())))
                }
                println!(
                    "{:<14} volume {:>6.1} (origine {:.1})  crete {crete:.2}  cpu {cpu:.2} %  crete aux bornes {pire:.2}",
                    m.id,
                    volume(&o),
                    volume(s)
                )
            }
        }
        _ => return false,
    }
    true
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if !lancer(&a) {
        eprintln!("runavox-outils --niveaux|--rendre|--pastilles|--catalogue|--recevoir");
        std::process::exit(2)
    }
}
