//! Kopyalanan metnin ne olduğunu anlayan saf işlevler: renk, bağlantı, kod, düz yazı.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tur {
    Yazi,
    Baglanti,
    Resim,
    Kod,
    Renk,
    Dosya,
}

impl Tur {
    pub fn ad(self) -> &'static str {
        match self {
            Tur::Yazi => "yazi",
            Tur::Baglanti => "baglanti",
            Tur::Resim => "resim",
            Tur::Kod => "kod",
            Tur::Renk => "renk",
            Tur::Dosya => "dosya",
        }
    }
    /// Arama kutusuna türün adı yazılınca da bulunsun.
    pub fn aranan(self) -> &'static str {
        match self {
            Tur::Yazi => "yazi metin",
            Tur::Baglanti => "baglanti link",
            Tur::Resim => "resim gorsel",
            Tur::Kod => "kod",
            Tur::Renk => "renk",
            Tur::Dosya => "dosya",
        }
    }
}

/// Metnin türü; kod ise sözdizimi adı da döner.
pub fn tani(metin: &str) -> (Tur, Option<&'static str>) {
    let t = metin.trim();
    if renk_oku(t).is_some() {
        (Tur::Renk, None)
    } else if baglanti(t).is_some() {
        (Tur::Baglanti, None)
    } else if let Some(d) = kod_dili(t) {
        (Tur::Kod, Some(d))
    } else {
        (Tur::Yazi, None)
    }
}

// --- Renk ------------------------------------------------------------------------------------

/// "#ff5c46", "rgb(255, 92, 70)", "hsl(7 100% 64%)" → [kırmızı, yeşil, mavi, opaklık]
pub fn renk_oku(s: &str) -> Option<[u8; 4]> {
    let s = s.trim().trim_end_matches(';').trim();
    if s.len() > 48 {
        return None;
    }
    if let Some(h) = s.strip_prefix('#') {
        if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        // "#123" büyük olasılıkla bir iş numarasıdır; "#000" ya da "#fa0" ise renktir.
        let sayi = h.bytes().all(|b| b.is_ascii_digit());
        let ayni = h.bytes().all(|b| Some(b) == h.bytes().next());
        let n = |i: usize, u: usize| u8::from_str_radix(&h[i..i + u], 16).ok();
        return match h.len() {
            3 | 4 if sayi && !ayni => None,
            3 => Some([n(0, 1)? * 17, n(1, 1)? * 17, n(2, 1)? * 17, 255]),
            4 => Some([n(0, 1)? * 17, n(1, 1)? * 17, n(2, 1)? * 17, n(3, 1)? * 17]),
            6 => Some([n(0, 2)?, n(2, 2)?, n(4, 2)?, 255]),
            8 => Some([n(0, 2)?, n(2, 2)?, n(4, 2)?, n(6, 2)?]),
            _ => None,
        };
    }
    let k = s.to_ascii_lowercase();
    let (ad, ic) = k.strip_suffix(')')?.split_once('(')?;
    let p: Vec<&str> = ic.split([',', ' ', '/']).filter(|x| !x.is_empty()).collect();
    if !(3..=4).contains(&p.len()) {
        return None;
    }
    let sayi = |x: &str| x.trim_end_matches('%').trim_end_matches("deg").parse::<f32>().ok();
    let oran = |x: &str| Some(if x.ends_with('%') { sayi(x)? / 100.0 } else { sayi(x)? });
    let op = p.get(3).map_or(Some(1.0), |x| oran(x))?;
    let sekiz = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    match ad.trim() {
        "rgb" | "rgba" => {
            let k = |x: &str| Some(if x.ends_with('%') { oran(x)? } else { sayi(x)? / 255.0 });
            Some([sekiz(k(p[0])?), sekiz(k(p[1])?), sekiz(k(p[2])?), sekiz(op)])
        }
        "hsl" | "hsla" => {
            if !p[1].ends_with('%') || !p[2].ends_with('%') {
                return None;
            }
            let (h, d, l) = (sayi(p[0])?.rem_euclid(360.0), oran(p[1])?.clamp(0.0, 1.0), oran(p[2])?.clamp(0.0, 1.0));
            let a = d * l.min(1.0 - l);
            let f = |n: f32| {
                let k = (n + h / 30.0) % 12.0;
                l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
            };
            Some([sekiz(f(0.0)), sekiz(f(8.0)), sekiz(f(4.0)), sekiz(op)])
        }
        _ => None,
    }
}

// --- Bağlantı --------------------------------------------------------------------------------

/// Tek başına bir web adresiyse (alan adı, kalan yol).
pub fn baglanti(s: &str) -> Option<(String, String)> {
    let s = s.trim();
    if s.len() > 4096 || s.chars().any(char::is_whitespace) {
        return None;
    }
    let kalan = ["https://", "http://", "ftp://"].iter().find_map(|o| s.get(..o.len()).filter(|b| b.eq_ignore_ascii_case(o)).map(|_| &s[o.len()..]));
    let kalan = match kalan {
        Some(k) => k,
        None if s.starts_with("www.") && s[4..].contains('.') => s,
        None => return None,
    };
    let son = kalan.find(['/', '?', '#']).unwrap_or(kalan.len());
    let (alan, yol) = kalan.split_at(son);
    // Adreste kullanıcı adı ya da parola varsa kartta gösterme.
    let alan = alan.rsplit('@').next()?.trim_start_matches("www.");
    if alan.is_empty() || !alan.chars().all(|c| c.is_alphanumeric() || ".-:[]_".contains(c)) {
        return None;
    }
    let yol = yuzde_coz(yol.trim_end_matches('/'));
    Some((alan.to_lowercase(), yol))
}

pub fn yuzde_coz(s: &str) -> String {
    let b = s.as_bytes();
    let (mut c, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if b[i] == b'%' && let Some(n) = s.get(i + 1..i + 3).and_then(|x| u8::from_str_radix(x, 16).ok()) {
            c.push(n);
            i += 3;
        } else {
            c.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(c).unwrap_or_else(|_| s.to_string())
}

pub fn yuzde_yaz(yol: &str) -> String {
    let mut c = String::with_capacity(yol.len() + 8);
    for b in yol.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~!$&'()*+,;=:@".contains(&b) {
            c.push(b as char);
        } else {
            c.push_str(&format!("%{b:02X}"));
        }
    }
    c
}

/// text/uri-list içindeki yerel dosyaların yolları.
pub fn dosya_yollari(liste: &str) -> Vec<String> {
    liste
        .lines()
        .map(str::trim)
        .filter(|s| !s.starts_with('#'))
        .filter_map(|s| s.strip_prefix("file://"))
        .filter_map(|s| s.find('/').map(|i| yuzde_coz(&s[i..])))
        .collect()
}

// --- Kod -------------------------------------------------------------------------------------

const KOMUTLAR: &[&str] = &[
    "sudo", "git", "npm", "npx", "pnpm", "yarn", "cargo", "rustup", "docker", "podman", "kubectl", "systemctl", "journalctl", "pacman", "paru",
    "yay", "apt", "dnf", "flatpak", "pip", "curl", "wget", "ssh", "scp", "rsync", "chmod", "chown", "mkdir", "grep", "sed", "awk", "tar", "cd",
    "ls", "cp", "mv", "rm", "echo", "export", "source", "make", "cmake", "ffmpeg", "magick", "node", "python", "python3", "bash", "fish", "adb",
];

/// Kod gibi duruyorsa KSyntaxHighlighting'deki dil adı.
pub fn kod_dili(s: &str) -> Option<&'static str> {
    let t = s.trim();
    if t.len() < 4 {
        return None;
    }
    let ilk = t.lines().next()?.trim();
    let kucuk = ilk.to_ascii_lowercase();
    if let Some(y) = kucuk.strip_prefix("#!") {
        return Some(if y.contains("python") { "Python" } else if y.contains("node") { "JavaScript" } else if y.contains("fish") { "Fish" } else { "Bash" });
    }
    if kucuk.starts_with("<?php") {
        return Some("PHP/PHP");
    }
    if kucuk.starts_with("<?xml") || kucuk.starts_with("<svg") {
        return Some("XML");
    }
    if kucuk.starts_with("<!doctype") || (t.starts_with('<') && t.ends_with('>') && t.contains("</")) {
        return Some("HTML");
    }
    if (ilk.starts_with("diff --git") || ilk.starts_with("--- ")) && t.contains("\n@@") {
        return Some("Diff");
    }
    if ((t.starts_with('{') && t.ends_with('}')) || (t.starts_with('[') && t.ends_with(']')))
        && let Ok(v) = serde_json::from_str::<serde_json::Value>(t)
        && (v.as_object().is_some_and(|o| !o.is_empty()) || v.as_array().is_some_and(|a| a.len() > 1))
    {
        return Some("JSON");
    }
    if sql_mi(t) {
        return Some("SQL");
    }
    // Tek ya da birkaç satırlık uçbirim komutu
    let satirlar: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    let komut = |l: &str| {
        let l = l.trim().trim_start_matches("$ ");
        let mut p = l.split_whitespace();
        let (Some(k), Some(a)) = (p.next(), p.next()) else { return false };
        KOMUTLAR.contains(&k) && (a.starts_with(['-', '.', '/', '~', '"', '\'', '$']) || a.bytes().all(|b| b.is_ascii_lowercase() || b"-_=:@/.0123456789".contains(&b))) && !l.ends_with(['.', '?', '!'])
    };
    if satirlar.len() <= 12 && satirlar.iter().filter(|l| komut(l) || l.trim_start().starts_with('#')).count() * 2 > satirlar.len() && satirlar.iter().any(|l| komut(l)) {
        return Some("Bash");
    }

    // Kalanı puanla: kod satırlarının oranı yeterliyse kod say.
    let mut puan = 0i32;
    for l in &satirlar {
        let k = l.trim();
        let s = if k.ends_with([';', '{', '}']) || k.ends_with("};") || k.ends_with("=> {") || k.ends_with("):") || k == ")" || k == ");" {
            2
        } else if k.starts_with("//") || k.starts_with("/*") || k.starts_with("#include") || k.starts_with('@') && !k.contains(' ') {
            2
        } else if (l.starts_with("    ") || l.starts_with('\t') || l.starts_with("  ")) && k.contains(['(', '=', ':', '<', '.']) {
            1
        } else {
            0
        };
        puan += s;
        let baslar = |a: &[&str]| a.iter().any(|x| k.starts_with(x));
        if baslar(&["fn ", "pub ", "impl ", "let ", "const ", "var ", "function ", "def ", "class ", "async ", "return ", "import ", "from ", "export ", "use ", "struct ", "enum ", "func ", "package ", "interface ", "type ", "if (", "for (", "while (", "else"])
            && k.contains(['(', '{', '=', ';', ':', '"', '\''])
        {
            puan += 2;
        }
        if k.contains("=>") || k.contains("->") || k.contains("::") || k.contains("===") || k.contains("&&") || k.contains("();") {
            puan += 1;
        }
    }
    if puan < 2 || puan < satirlar.len() as i32 {
        return None;
    }
    let var = |a: &[&str]| a.iter().any(|x| t.contains(x));
    Some(if var(&["fn ", "let mut ", "impl ", "println!", "pub struct", "unwrap()"]) {
        "Rust"
    } else if var(&["import QtQuick", "anchors.", "onClicked:"]) {
        "QML"
    } else if var(&["#include", "std::", "int main("]) {
        "C++"
    } else if var(&["def ", "elif ", "print(", "self."]) && !t.contains("};") {
        "Python"
    } else if var(&["package main", "func ", ":= "]) {
        "Go"
    } else if var(&["public class", "public static", "System.out"]) {
        "Java"
    } else if var(&["interface ", ": string", ": number", "<T>"]) {
        "TypeScript"
    } else if css_mi(t) {
        "CSS"
    } else {
        "JavaScript"
    })
}

fn sql_mi(t: &str) -> bool {
    let k = t.to_ascii_lowercase();
    let var = |a: &str| k.contains(a);
    (k.starts_with("select ") && var(" from ") && (var("*") || var(",") || var(" where ") || k.ends_with(';')))
        || (k.starts_with("insert into ") && var("values"))
        || (k.starts_with("update ") && var(" set ") && var("="))
        || k.starts_with("create table ")
        || k.starts_with("alter table ")
}

fn css_mi(t: &str) -> bool {
    !t.contains("=>")
        && !t.contains("const ")
        && !t.contains("function")
        && t.lines().filter(|l| l.trim().ends_with(';')).all(|l| l.contains(':'))
        && t.lines().any(|l| l.trim().ends_with(';') && !l.contains('='))
}

// --- Metin -----------------------------------------------------------------------------------

/// Aramada büyük/küçük harf ve Türkçe imler fark etmesin. Her harf tek harfe dönüşür.
pub fn sadelestir(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'İ' | 'I' | 'ı' | 'î' | 'Î' => 'i',
            'ş' | 'Ş' => 's',
            'ç' | 'Ç' => 'c',
            'ğ' | 'Ğ' => 'g',
            'ü' | 'Ü' | 'û' | 'Û' => 'u',
            'ö' | 'Ö' => 'o',
            'â' | 'Â' => 'a',
            'é' | 'É' => 'e',
            c if c.is_whitespace() => ' ',
            c if c.is_ascii() => c.to_ascii_lowercase(),
            c => c.to_lowercase().next().unwrap_or(c),
        })
        .collect()
}

/// Kartta gösterilecek baş kısım: baştaki ortak girinti ve boş satırlar atılır.
pub fn ozet(s: &str, en_cok: usize) -> String {
    let govde = s.trim_end().trim_start_matches(['\n', '\r', '\u{feff}']);
    let satirlar: Vec<&str> = govde.lines().take(40).collect();
    let girinti = satirlar.iter().filter(|l| !l.trim().is_empty()).map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count()).min().unwrap_or(0);
    let mut c = String::new();
    let mut bos = 0;
    for l in satirlar {
        let l: String = l.chars().skip(girinti).collect();
        bos = if l.trim().is_empty() { bos + 1 } else { 0 };
        if bos > 1 {
            continue;
        }
        if !c.is_empty() {
            c.push('\n');
        }
        c.push_str(&l.trim_end().replace('\t', "    "));
        if c.len() > en_cok * 4 {
            break;
        }
    }
    c.chars().filter(|k| *k == '\n' || !k.is_control()).take(en_cok).collect()
}

/// Yalnız HTML veren uygulamalar için düz metin.
pub fn htmlden_metin(h: &str) -> String {
    let mut c = String::new();
    let mut kalan = h;
    while let Some(i) = kalan.find('<') {
        metin_ekle(&mut c, &kalan[..i]);
        kalan = &kalan[i..];
        if let Some(y) = kalan.strip_prefix("<!--") {
            kalan = y.find("-->").map_or("", |s| &y[s + 3..]);
            continue;
        }
        let Some(son) = kalan.find('>') else { break };
        let etiket = &kalan[1..son];
        kalan = &kalan[son + 1..];
        let kapan = etiket.starts_with('/');
        let ad: String = etiket.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        match ad.as_str() {
            "style" | "script" | "head" | "title" if !kapan => {
                let bitis = format!("</{ad}");
                let yer = kalan.to_ascii_lowercase().find(&bitis);
                kalan = yer.map_or("", |i| &kalan[i..]);
            }
            "br" => c.push('\n'),
            "p" | "div" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "ul" | "ol" | "table" | "pre" | "blockquote" => {
                if !c.is_empty() && !c.ends_with('\n') {
                    c.push('\n');
                }
                if ad == "li" && !kapan {
                    c.push_str("- ");
                }
            }
            "td" | "th" if kapan => c.push('\t'),
            _ => {}
        }
    }
    metin_ekle(&mut c, kalan);
    c.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim().to_string()
}

fn metin_ekle(c: &mut String, s: &str) {
    let mut kalan = s;
    while !kalan.is_empty() {
        if let Some(y) = kalan.strip_prefix('&')
            && let Some(i) = y.find(';').filter(|i| *i < 10)
        {
            let k = match &y[..i] {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "nbsp" => Some(' '),
                "apos" => Some('\''),
                x => x.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32),
            };
            if let Some(k) = k {
                c.push(k);
                kalan = &y[i + 1..];
                continue;
            }
        }
        let k = kalan.chars().next().unwrap();
        kalan = &kalan[k.len_utf8()..];
        if k.is_whitespace() {
            if !c.is_empty() && !c.ends_with([' ', '\n', '\t']) {
                c.push(' ');
            }
        } else {
            c.push(k);
        }
    }
}

/// Baytları metne çevirir; Firefox'un bazen verdiği UTF-16'yı da tanır.
pub fn metne(b: &[u8]) -> String {
    let c16 = |p: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&p.chunks_exact(2).map(|x| f([x[0], x[1]])).collect::<Vec<_>>());
    let s = match b {
        [0xff, 0xfe, k @ ..] => c16(k, u16::from_le_bytes),
        [0xfe, 0xff, k @ ..] => c16(k, u16::from_be_bytes),
        [a, 0, c, 0, ..] if *a != 0 && *c != 0 => c16(b, u16::from_le_bytes),
        _ => String::from_utf8_lossy(b).into_owned(),
    };
    s.trim_end_matches('\0').to_string()
}

/// Dosya adına göre simge adı (KDE simge temasından).
pub fn dosya_simgesi(ad: &str) -> &'static str {
    let u = ad.rsplit_once('.').map(|(_, u)| u.to_ascii_lowercase()).unwrap_or_default();
    match u.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tif" | "tiff" | "avif" | "heic" | "svg" | "ico" => "image-x-generic",
        "mp4" | "mkv" | "webm" | "mov" | "avi" => "video-x-generic",
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" => "audio-x-generic",
        "pdf" => "application-pdf",
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "zst" | "bz2" => "application-x-archive",
        "doc" | "docx" | "odt" | "rtf" => "x-office-document",
        "xls" | "xlsx" | "ods" | "csv" => "x-office-spreadsheet",
        "ppt" | "pptx" | "odp" => "x-office-presentation",
        "html" | "htm" => "text-html",
        "rs" | "js" | "ts" | "py" | "c" | "cpp" | "h" | "qml" | "css" | "json" | "toml" | "yaml" | "yml" | "sh" | "go" | "java" | "php" => "text-x-script",
        "ttf" | "otf" | "woff2" => "font-x-generic",
        "exe" | "msi" | "appimage" => "application-x-executable",
        "txt" | "md" | "log" => "text-x-generic",
        _ => "unknown",
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn renkler() {
        assert_eq!(renk_oku("#FF8A70"), Some([255, 138, 112, 255]));
        assert_eq!(renk_oku("#fa0"), Some([255, 170, 0, 255]));
        assert_eq!(renk_oku(" #000; "), Some([0, 0, 0, 255]));
        assert_eq!(renk_oku("#11223380"), Some([17, 34, 51, 128]));
        assert_eq!(renk_oku("rgb(255, 92, 70)"), Some([255, 92, 70, 255]));
        assert_eq!(renk_oku("rgb(255 92 70 / 50%)"), Some([255, 92, 70, 128]));
        assert_eq!(renk_oku("hsl(0, 100%, 50%)"), Some([255, 0, 0, 255]));
        assert_eq!(renk_oku("hsla(120 100% 25% / 1)"), Some([0, 128, 0, 255]));
        for y in ["#123", "#1234", "#12", "#gggggg", "#", "rgb(1,2)", "rgb(a,b,c)", "renk", "", "#ğğ"] {
            assert_eq!(renk_oku(y), None, "{y}");
        }
    }

    #[test]
    fn baglantilar() {
        assert_eq!(baglanti("https://www.Ornek.com/a%20b/?x=1"), Some(("ornek.com".into(), "/a b/?x=1".into())));
        assert_eq!(baglanti("http://localhost:3000"), Some(("localhost:3000".into(), "".into())));
        assert_eq!(baglanti("www.ornek.com.tr/yol"), Some(("ornek.com.tr".into(), "/yol".into())));
        assert_eq!(baglanti("https://ali:parola@ornek.com/x").unwrap().0, "ornek.com");
        assert_eq!(baglanti("https://türkçe.com").unwrap().0, "türkçe.com");
        for y in ["https://", "bak: https://a.com", "ornek.com", "ftp:", "www.", "https://a b"] {
            assert_eq!(baglanti(y), None, "{y}");
        }
    }

    #[test]
    fn kodlar() {
        for (k, d) in [
            ("git switch -c yeni-sayfa", "Bash"),
            ("$ cargo build --release\n$ ls -la", "Bash"),
            ("#!/usr/bin/env bash\necho a", "Bash"),
            ("{\"ad\": \"Stash\", \"n\": 3}", "JSON"),
            ("SELECT ad, yas FROM kisi WHERE yas > 18", "SQL"),
            ("fn main() {\n    let mut a = 1;\n    println!(\"{a}\");\n}", "Rust"),
            ("const a = 5;\nfunction b() {\n  return a;\n}", "JavaScript"),
            ("def topla(a, b):\n    return a + b", "Python"),
            (".kart {\n  color: red;\n  margin: 0;\n}", "CSS"),
            ("<div class=\"a\">merhaba</div>", "HTML"),
            ("export type A = {\n  ad: string;\n};", "TypeScript"),
        ] {
            assert_eq!(kod_dili(k), Some(d), "{k}");
        }
        for y in [
            "Cumartesi 11.00, iskelenin önünde buluşuyoruz",
            "Yanına hırka al; dönüşte serin oluyor. (Belki yağmur yağar.)",
            "Alınacaklar:\n- süt\n- ekmek\n- peynir",
            "make sure you call me.",
            "import etmek zor değil",
            "Merhaba Ayşe,\n\nToplantı yarın saat 14:00'te.\n\nSelamlar",
            "cd çalar almak istiyorum",
            "[1]",
            "From the beginning: it was fine",
            "git",
        ] {
            assert_eq!(kod_dili(y), None, "{y}");
        }
    }

    #[test]
    fn tanima_sirasi() {
        assert_eq!(tani("#38C6A6").0, Tur::Renk);
        assert_eq!(tani("https://ornek.com").0, Tur::Baglanti);
        assert_eq!(tani("git status").0, Tur::Kod);
        assert_eq!(tani("Selam").0, Tur::Yazi);
    }

    #[test]
    fn arama_sadelestirme() {
        assert_eq!(sadelestir("IŞIK İÇİN Çağ"), "isik icin cag");
        assert_eq!(sadelestir("ıspanak\nİĞNE").chars().count(), 12);
    }

    #[test]
    fn ozetler() {
        assert_eq!(ozet("\n\n    a\n      b\n\n\n\n    c\n", 100), "a\n  b\n\nc");
        assert_eq!(ozet("çççççç", 3), "ççç");
        assert_eq!(ozet("   ", 9), "");
        assert_eq!(ozet("a\u{0}\u{7}b", 9), "ab");
    }

    #[test]
    fn html() {
        let h = "<html><head><style>p{color:red}</style></head><body><!-- x --><p>Bir &amp; iki</p><ul><li>üç</li></ul>dört&#33;</body>";
        assert_eq!(htmlden_metin(h), "Bir & iki\n- üç\ndört!");
        assert_eq!(htmlden_metin("a <b>b</b>\n   c & d"), "a b c & d");
        assert_eq!(htmlden_metin("<script>x"), "");
    }

    #[test]
    fn kodlamalar() {
        assert_eq!(metne(&[0xff, 0xfe, b'a', 0, b'b', 0]), "ab");
        assert_eq!(metne(b"a\0b\0"), "ab");
        assert_eq!(metne("çay\0".as_bytes()), "çay");
        assert_eq!(metne(b""), "");
    }

    #[test]
    fn dosyalar() {
        assert_eq!(dosya_yollari("# x\r\nfile:///a/b%20c.txt\r\nhttps://x.y\r\nfile://makine/d\r\n"), ["/a/b c.txt", "/d"]);
        assert_eq!(yuzde_yaz("/a b/ç"), "/a%20b/%C3%A7");
        assert_eq!(yuzde_coz(&yuzde_yaz("/50% ğ#?")), "/50% ğ#?");
        assert_eq!(dosya_simgesi("Tatil.JPG"), "image-x-generic");
    }
}
