//! Kart boyuna küçültülmüş resim ve içeriğin parmak izi.

use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageReader, Limits};
use std::io::Cursor;

pub struct Kucuk {
    pub g: u32,
    pub y: u32,
    /// Kartta gösterilecek küçük resim (JPEG, saydamlık varsa PNG).
    pub veri: Vec<u8>,
    /// Piksellerden hesaplanır: aynı resim başka sıkıştırmayla gelse de tanınır.
    pub ozut: u64,
}

pub fn kucult(b: &[u8]) -> Result<Kucuk, String> {
    let h = |e: image::ImageError| e.to_string();
    let mut o = ImageReader::new(Cursor::new(b)).with_guessed_format().map_err(|e| e.to_string())?;
    let mut s = Limits::default();
    s.max_image_width = Some(20_000);
    s.max_image_height = Some(20_000);
    s.max_alloc = Some(400 << 20);
    o.limits(s);
    let mut c = o.into_decoder().map_err(h)?;
    let yon = c.orientation().map_err(h)?;
    let mut r = DynamicImage::from_decoder(c).map_err(h)?;
    r.apply_orientation(yon);
    let (g, y) = (r.width(), r.height());
    if g == 0 || y == 0 {
        return Err("boş resim".into());
    }
    let mut p = Parmak::yeni();
    p.ekle(&g.to_le_bytes());
    p.ekle(&y.to_le_bytes());
    let saydam = match r.to_rgba8() {
        t => {
            p.ekle(t.as_raw());
            t.pixels().any(|p| p.0[3] < 250)
        }
    };
    // Kartı dolduracak kadar; çok uzun kenar 1000 pikseli geçmez.
    let oran = (330.0 / g as f32).max(410.0 / y as f32).min(1000.0 / g.max(y) as f32);
    if oran < 1.0 {
        r = r.thumbnail_exact(((g as f32 * oran) as u32).max(1), ((y as f32 * oran) as u32).max(1));
    }
    let mut veri = Vec::new();
    if saydam {
        r.to_rgba8().write_to(&mut Cursor::new(&mut veri), image::ImageFormat::Png).map_err(h)?;
    } else {
        let r = r.to_rgb8();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut veri, 88).write_image(r.as_raw(), r.width(), r.height(), image::ExtendedColorType::Rgb8).map_err(h)?;
    }
    Ok(Kucuk { g, y, veri, ozut: p.sonuc() })
}

/// FNV-1a; sürümden sürüme değişmez, dizinde saklanabilir.
pub struct Parmak(u64);
impl Parmak {
    pub fn yeni() -> Self {
        Parmak(0xcbf2_9ce4_8422_2325)
    }
    pub fn ekle(&mut self, b: &[u8]) {
        // Büyük resimlerde hızlı olsun diye sekizer sekizer
        let mut p = b.chunks_exact(8);
        for x in &mut p {
            self.0 = (self.0 ^ u64::from_le_bytes(x.try_into().unwrap())).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(23);
        }
        for x in p.remainder() {
            self.0 = (self.0 ^ *x as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.0 = (self.0 ^ b.len() as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    pub fn sonuc(self) -> u64 {
        self.0
    }
}

pub fn parmak(tur: &str, b: &[u8]) -> u64 {
    let mut p = Parmak::yeni();
    p.ekle(tur.as_bytes());
    p.ekle(b);
    p.sonuc()
}

#[cfg(test)]
mod testler {
    use super::*;
    use image::{ImageFormat, Rgba, RgbaImage};

    fn yaz(r: &RgbaImage, f: ImageFormat) -> Vec<u8> {
        let mut v = Vec::new();
        r.write_to(&mut Cursor::new(&mut v), f).unwrap();
        v
    }

    #[test]
    fn ayni_resim_ayni_parmak() {
        let r = RgbaImage::from_fn(900, 500, |x, y| Rgba([x as u8, y as u8, 40, 255]));
        let (a, b) = (kucult(&yaz(&r, ImageFormat::Png)).unwrap(), kucult(&yaz(&r, ImageFormat::Tiff)).unwrap());
        assert_eq!((a.g, a.y), (900, 500));
        assert_eq!(a.ozut, b.ozut);
        let k = image::load_from_memory(&a.veri).unwrap();
        assert_eq!((k.width(), k.height()), (738, 410));
        assert_eq!(image::guess_format(&a.veri).unwrap(), ImageFormat::Jpeg);
    }

    #[test]
    fn saydam_ve_bozuk() {
        let r = RgbaImage::from_pixel(8, 8, Rgba([1, 2, 3, 0]));
        assert_eq!(image::guess_format(&kucult(&yaz(&r, ImageFormat::Png)).unwrap().veri).unwrap(), ImageFormat::Png);
        assert!(kucult(b"\x89PNG\r\n\x1a\nbozuk").is_err());
        assert!(kucult(b"").is_err());
    }

    #[test]
    fn parmak_ayirir() {
        assert_ne!(parmak("yazi", b"a"), parmak("yazi", b"b"));
        assert_ne!(parmak("yazi", b"12345678"), parmak("yazi", b"123456780"));
        assert_ne!(parmak("yazi", b"a"), parmak("dosya", b"a"));
    }
}
