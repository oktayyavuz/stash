//! Pencere kimliğinden uygulamanın adı ve simgesi (.desktop dosyasından).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Uygulama {
    pub kimlik: String,
    pub ad: String,
    pub simge: String,
}

pub fn bul(kimlik: &str) -> Uygulama {
    let mut yerler = vec![crate::ayar::klasor("XDG_DATA_HOME", ".local/share")];
    let sistem = std::env::var("XDG_DATA_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or("/usr/local/share:/usr/share".into());
    yerler.extend(sistem.split(':').map(PathBuf::from));
    let guvenli = !kimlik.contains('/') && !kimlik.is_empty();
    let icerik = guvenli.then(|| {
        [kimlik.to_string(), kimlik.to_lowercase()].iter().find_map(|k| yerler.iter().find_map(|y| std::fs::read_to_string(y.join("applications").join(format!("{k}.desktop"))).ok()))
    });
    let dil = std::env::var("LANG").unwrap_or_default().get(..2).unwrap_or("tr").to_string();
    let (ad, simge) = icerik.flatten().map(|s| coz(&s, &dil)).unwrap_or_default();
    Uygulama {
        ad: ad.unwrap_or_else(|| guzel_ad(kimlik)),
        simge: simge.unwrap_or_default(),
        kimlik: kimlik.to_string(),
    }
}

fn coz(s: &str, dil: &str) -> (Option<String>, Option<String>) {
    let (mut ad, mut yerel, mut simge) = (None, None, None);
    let mut icinde = false;
    for l in s.lines() {
        if l.starts_with('[') {
            icinde = l.trim() == "[Desktop Entry]";
        } else if icinde && let Some((k, v)) = l.split_once('=') {
            match k.trim() {
                "Name" => ad = Some(v.trim().to_string()),
                "Icon" => simge = Some(v.trim().to_string()),
                k if k == format!("Name[{dil}]") => yerel = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }
    (yerel.or(ad), simge)
}

fn guzel_ad(kimlik: &str) -> String {
    let son = kimlik.rsplit('.').next().unwrap_or(kimlik);
    let mut h = son.chars();
    h.next().map(|c| c.to_uppercase().chain(h).collect()).unwrap_or_default()
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn masaustu_dosyasi() {
        let s = "[Desktop Entry]\nName=Files\nName[tr]=Dosyalar\nIcon=dolphin\n[Desktop Action yeni]\nName=Yeni\nIcon=x\n";
        assert_eq!(coz(s, "tr"), (Some("Dosyalar".into()), Some("dolphin".into())));
        assert_eq!(coz(s, "de").0.unwrap(), "Files");
        assert_eq!(guzel_ad("org.kde.kate"), "Kate");
        assert_eq!(bul("../../etc/passwd").simge, "");
    }
}
