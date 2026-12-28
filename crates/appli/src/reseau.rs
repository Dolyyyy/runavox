//! Les seuls accès à Internet de l'appli : la version publiée et le catalogue de voix, tous
//! deux sur GitHub. Rien n'est jamais envoyé.
use std::{io::Read, time::Duration};

pub fn lire(url: &str, max: u64, secondes: u64, suivi: impl Fn(u64)) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(secondes)))
        .user_agent("Runavox")
        .build()
        .into();
    let mut r = agent.get(url).call().map_err(|e| match e {
        ureq::Error::StatusCode(c) => format!("GitHub répond {c}"),
        _ => "pas de connexion à GitHub".to_string(),
    })?;
    let mut flux = r.body_mut().as_reader();
    let (mut tout, mut b) = (Vec::new(), [0u8; 65536]);
    loop {
        let n = flux
            .read(&mut b)
            .map_err(|_| "connexion coupée".to_string())?;
        if n == 0 {
            return Ok(tout);
        }
        tout.extend_from_slice(&b[..n]);
        if tout.len() as u64 > max {
            return Err("fichier plus gros que prévu".into());
        }
        suivi(tout.len() as u64);
    }
}
