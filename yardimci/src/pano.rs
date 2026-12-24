//! Wayland tarafı: panoyu dinler ve doldurur, etkin pencereyi izler, yapıştırma tuşunu gönderir.
//!
//! Tek iş parçacığı; Wayland bağlantısı ile emir kuyruğunu birlikte bekler, boştayken hiç uyanmaz.

use crate::depo::{EN_BUYUK_METIN, EN_BUYUK_RESIM, Veri, Yeni};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::{self, ExtDataControlOfferV1},
    ext_data_control_source_v1::{self, ExtDataControlSourceV1},
};
use wayland_protocols_plasma::plasma_window_management::client::{
    org_kde_plasma_window::{self, OrgKdePlasmaWindow},
    org_kde_plasma_window_management::{self, OrgKdePlasmaWindowManagement},
};

/// KWin 6'daki sahte girdi protokolünün 6. sürümü (harfi klavye düzeninden bağımsız gönderebilir).
pub mod girdi {
    use wayland_client;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        wayland_scanner::generate_interfaces!("protokol/fake-input.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protokol/fake-input.xml");
}
use girdi::org_kde_kwin_fake_input::OrgKdeKwinFakeInput;

/// Panoya bizim koyduğumuz içeriğin işareti; değeri kartın kimliğidir.
const BIZIM: &str = "application/x-stash-kart";
/// Klipper'ın "yalnız boşsa doldur" işareti; KWin buna uyar, iki program çekişmez.
const YALNIZ_BOSSA: &str = "application/x-kde-onlyReplaceEmpty";
const GIZLI: &str = "x-kde-passwordManagerHint";

pub enum Emir {
    /// İçeriği panoya koy; `yapistir` ise odak dönünce tuşu da gönder.
    Koy { kart: u64, parcalar: Vec<(Vec<String>, Veri)>, yapistir: bool },
    /// Panodaki bizim koyduğumuz kartsa panoyu boşalt (0: hangisi olursa).
    Bosalt(u64),
    /// Yeni kart işlendi: sahibi kapanırsa geri konacak içerik.
    Yedek { kart: u64, sira: u64 },
}

pub enum Olay {
    Kopya(Yeni, u64),
    /// Yapıştırma sonucu: gönderildi mi?
    Yapisti(bool),
    /// Etkin pencere değişti.
    Pencere(Option<String>),
}

/// Kopyalanan içerik saklanmalı mı? (etkin pencerenin kimliği) → karar
pub type Sorucu = Box<dyn Fn(Option<&str>) -> bool + Send>;
pub type Ucbirim = Box<dyn Fn(&str) -> bool + Send>;
/// Sahibi kapanan içeriği yeniden sunmak için depodan okur.
pub type Yedekci = Box<dyn Fn(u64) -> Option<Vec<(Vec<String>, Veri)>> + Send>;

#[derive(Clone)]
pub struct Kol {
    kuyruk: Sender<Emir>,
    zil: Arc<OwnedFd>,
}
impl Kol {
    pub fn gonder(&self, e: Emir) {
        let _ = self.kuyruk.send(e);
        let bir = 1u64.to_ne_bytes();
        unsafe { libc::write(self.zil.as_raw_fd(), bir.as_ptr().cast(), 8) };
    }
}

struct Pencere {
    kimlik: String,
    etkin: bool,
}

struct Sunulan {
    parcalar: Vec<(Vec<String>, Veri)>,
}

struct Yapistirma {
    son: Instant,
    gonder: Option<Instant>,
}

struct Hal {
    yonetici: ExtDataControlManagerV1,
    aygit: ExtDataControlDeviceV1,
    girdi: Option<OrgKdeKwinFakeInput>,
    pencere_var: bool,
    pencereler: HashMap<ObjectId, Pencere>,
    bildirilen: Option<String>,
    kaynak: Option<ExtDataControlSourceV1>,
    /// Kaçıncı kopyalama; okuma sürerken yenisi gelirse eskisi bırakılır.
    sira: Arc<AtomicU64>,
    /// Panonun son dolu halinin kartı. Gizli ya da saklanmayan içerikte `None`.
    son_kart: Option<u64>,
    yapistirma: Option<Yapistirma>,
    olay: Sender<Olay>,
    saklansin: Sorucu,
    ucbirim: Ucbirim,
    yedekci: Yedekci,
}

pub fn baslat(olay: Sender<Olay>, saklansin: Sorucu, ucbirim: Ucbirim, yedekci: Yedekci) -> Result<Kol, String> {
    let hat = Connection::connect_to_env().map_err(|e| format!("Wayland'a bağlanılamadı: {e}"))?;
    let (genel, mut sira) = registry_queue_init::<Hal>(&hat).map_err(|e| e.to_string())?;
    let q = sira.handle();
    let koltuk: wl_seat::WlSeat = genel.bind(&q, 1..=1, ()).map_err(|_| "Wayland oturumunda klavye/fare yok")?;
    let yonetici: ExtDataControlManagerV1 = genel.bind(&q, 1..=1, ()).map_err(|_| "Bu masaüstü ext-data-control protokolünü desteklemiyor (Plasma 6.4 ya da yenisi gerekir)")?;
    let aygit = yonetici.get_data_device(&koltuk, &q, ());
    let girdi = genel.bind::<OrgKdeKwinFakeInput, _, _>(&q, 4..=6, ()).ok();
    if let Some(g) = &girdi {
        g.authenticate("Stash".into(), "Seçilen kartı imlecin olduğu yere yapıştırmak".into());
    }
    // 13. sürüm uuid ile pencere verir; eski sıra numaralı yol KWin 6.8'de aynı nesneyi iki kez açıyor.
    let pencereler = genel.bind::<OrgKdePlasmaWindowManagement, _, _>(&q, 13..=13, ()).ok();
    if girdi.is_none() || pencereler.is_none() {
        eprintln!("stash: KWin kendiliğinden yapıştırmaya izin vermiyor; kartlar yalnız panoya konacak");
    }
    let (kuyruk, emirler) = channel();
    let zil = unsafe {
        let f = libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK);
        if f < 0 {
            return Err("eventfd açılamadı".into());
        }
        Arc::new(OwnedFd::from_raw_fd(f))
    };
    let mut h = Hal {
        yonetici,
        aygit,
        girdi,
        pencere_var: pencereler.is_some(),
        pencereler: HashMap::new(),
        bildirilen: None,
        kaynak: None,
        sira: Default::default(),
        son_kart: None,
        yapistirma: None,
        olay,
        saklansin,
        ucbirim,
        yedekci,
    };
    let kol = Kol { kuyruk, zil: zil.clone() };
    std::thread::Builder::new()
        .name("pano".into())
        .spawn(move || {
            let e = dongu(&hat, &mut sira, &q, &mut h, &emirler, &zil);
            eprintln!("stash: Wayland bağlantısı kapandı: {}", e.unwrap_err());
            crate::kapan(1)
        })
        .map_err(|e| e.to_string())?;
    Ok(kol)
}

fn dongu(hat: &Connection, sira: &mut wayland_client::EventQueue<Hal>, q: &QueueHandle<Hal>, h: &mut Hal, emirler: &Receiver<Emir>, zil: &OwnedFd) -> Result<(), String> {
    let m = |e: &dyn std::fmt::Display| e.to_string();
    loop {
        sira.dispatch_pending(h).map_err(|e| m(&e))?;
        while let Ok(e) = emirler.try_recv() {
            h.emir(e, q);
        }
        let bekle = h.yapistirma_ilerle(hat);
        sira.flush().map_err(|e| m(&e))?;
        let Some(okuma) = sira.prepare_read() else { continue };
        let mut f = [
            libc::pollfd { fd: okuma.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 },
            libc::pollfd { fd: zil.as_raw_fd(), events: libc::POLLIN, revents: 0 },
        ];
        let sure = bekle.map_or(-1, |d| d.as_millis() as i32 + 1);
        let n = unsafe { libc::poll(f.as_mut_ptr(), 2, sure) };
        if n > 0 && f[1].revents != 0 {
            let mut b = [0u8; 8];
            unsafe { libc::read(zil.as_raw_fd(), b.as_mut_ptr().cast(), 8) };
        }
        if n > 0 && f[0].revents != 0 {
            match okuma.read() {
                Ok(_) => {}
                Err(wayland_client::backend::WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(m(&e)),
            }
        }
    }
}

impl Hal {
    fn etkin(&self) -> Option<&str> {
        self.pencereler.values().find(|p| p.etkin).map(|p| p.kimlik.as_str())
    }
    fn pencere_bildir(&mut self) {
        let simdi = self.etkin().map(String::from);
        // Deste açılınca etkin pencere kalmaz; son gerçek pencereyi hedef olarak koru.
        if simdi != self.bildirilen {
            self.bildirilen = simdi.clone();
            let _ = self.olay.send(Olay::Pencere(simdi));
        }
    }
    fn sun(&mut self, kart: u64, mut parcalar: Vec<(Vec<String>, Veri)>, yalniz_bossa: bool, q: &QueueHandle<Hal>) {
        parcalar.push((vec![BIZIM.into()], Veri::Bellek(Arc::new(kart.to_string().into_bytes()))));
        if yalniz_bossa {
            parcalar.push((vec![YALNIZ_BOSSA.into()], Veri::Bellek(Arc::new(b"1".to_vec()))));
        }
        let mimeler: Vec<String> = parcalar.iter().flat_map(|p| p.0.clone()).collect();
        let k = self.yonetici.create_data_source(q, Arc::new(Sunulan { parcalar }));
        mimeler.into_iter().for_each(|m| k.offer(m));
        self.aygit.set_selection(Some(&k));
        self.kaynak = Some(k);
    }
    fn emir(&mut self, e: Emir, q: &QueueHandle<Hal>) {
        match e {
            Emir::Koy { kart, parcalar, yapistir } => {
                self.sun(kart, parcalar, false, q);
                self.son_kart = Some(kart);
                if yapistir {
                    self.yapistirma = Some(Yapistirma { son: Instant::now() + Duration::from_millis(900), gonder: None });
                }
            }
            Emir::Bosalt(k) => {
                if self.son_kart.is_some() && (k == 0 || self.son_kart == Some(k)) {
                    if self.kaynak.is_some() {
                        self.aygit.set_selection(None);
                    }
                    self.son_kart = None;
                }
            }
            Emir::Yedek { kart, sira } => {
                if self.sira.load(Ordering::SeqCst) == sira {
                    self.son_kart = Some(kart);
                }
            }
        }
    }
    /// Odak eski pencereye dönünce Ctrl+V gönderir. Beklenecek süreyi döner.
    fn yapistirma_ilerle(&mut self, hat: &Connection) -> Option<Duration> {
        let y = self.yapistirma.as_ref()?;
        let simdi = Instant::now();
        let bitir = |h: &mut Hal, oldu| {
            h.yapistirma = None;
            let _ = h.olay.send(Olay::Yapisti(oldu));
        };
        if self.girdi.is_none() || !self.pencere_var {
            bitir(self, false);
            return None;
        }
        let Some(kimlik) = self.etkin().map(String::from) else {
            if simdi >= y.son {
                bitir(self, false);
                return None;
            }
            return Some(y.son - simdi);
        };
        // Pencere etkin; uygulama odağı işlesin diye çok kısa bekle.
        let Some(gonder) = y.gonder else {
            self.yapistirma.as_mut().unwrap().gonder = Some(simdi + Duration::from_millis(45));
            return Some(Duration::from_millis(45));
        };
        if simdi < gonder {
            return Some(gonder - simdi);
        }
        let g = self.girdi.as_ref().unwrap();
        // XKB adları: Control_L, Shift_L, v; eski KWin'de tuş numaraları (29, 42, 47).
        let simge = g.version() >= 6;
        let bas = |s: u32, n: u32, d: u32| if simge { g.keyboard_keysym(s, d) } else { g.keyboard_key(n, d) };
        let ucbirim = (self.ucbirim)(&kimlik);
        bas(0xffe3, 29, 1);
        if ucbirim {
            bas(0xffe1, 42, 1);
        }
        bas(0x76, 47, 1);
        bas(0x76, 47, 0);
        if ucbirim {
            bas(0xffe1, 42, 0);
        }
        bas(0xffe3, 29, 0);
        let _ = hat.flush();
        bitir(self, true);
        None
    }

    fn secim(&mut self, sunulan: Option<ExtDataControlOfferV1>, hat: &Connection, q: &QueueHandle<Hal>) {
        let no = self.sira.fetch_add(1, Ordering::SeqCst) + 1;
        let Some(o) = sunulan else {
            // Kopyalayan uygulama kapandı. KWin bunu bilerek boşaltmadan ayırır; Klipper önce davranırsa bizimki düşer.
            if let Some(k) = self.son_kart
                && let Some(p) = (self.yedekci)(k)
            {
                self.sun(k, p, true, q);
            }
            return;
        };
        let mimeler = o.data::<Mutex<Vec<String>>>().unwrap().lock().unwrap().clone();
        let var = |m: &str| mimeler.iter().any(|x| x == m);
        if var(BIZIM) {
            o.destroy();
            return;
        }
        self.kaynak = None;
        // Klipper'ın geri koyduğu içerik zaten bizde; yeni bir kopyalama değildir.
        if var(YALNIZ_BOSSA) {
            o.destroy();
            return;
        }
        let etkin = self.etkin().map(String::from);
        self.son_kart = None;
        if mimeler.is_empty() || !(self.saklansin)(etkin.as_deref()) {
            o.destroy();
            return;
        }
        let (hat, sira, olay) = (hat.clone(), self.sira.clone(), self.olay.clone());
        std::thread::spawn(move || {
            let mut y = oku(&o, &mimeler, &hat, &|| sira.load(Ordering::SeqCst) == no);
            o.destroy();
            let _ = hat.flush();
            if let Some(y) = &mut y {
                // Spectacle gibi araçlar resmi pencereleri arkadayken koyar; etkin pencereyi kaynak sanma.
                let kimlik = if mimeler.iter().any(|m| m == "x-kde-force-image-copy") { Some("org.kde.spectacle".to_string()) } else { etkin };
                y.uyg = kimlik.map(|k| crate::uygulama::bul(&k));
            }
            if let Some(y) = y {
                let _ = olay.send(Olay::Kopya(y, no));
            }
        });
    }
}

/// Hangi biçimlerin okunacağını seçer: (metin, html, rtf, resim, dosya listesi)
fn sec(m: &[String]) -> [Option<&str>; 5] {
    let ilk = |l: &[&str]| l.iter().find_map(|a| m.iter().find(|x| x.eq_ignore_ascii_case(a)).map(String::as_str));
    let metin = ilk(&["text/plain;charset=utf-8", "UTF8_STRING", "text/plain;charset=unicode", "text/plain", "STRING", "TEXT"]);
    let liste = ilk(&["text/uri-list"]);
    let resim = ilk(&["image/png", "image/jpeg", "image/webp", "image/gif", "image/bmp", "image/x-bmp", "image/tiff", "image/svg+xml"]).or(m.iter().find(|x| x.starts_with("image/")).map(String::as_str));
    let zorla = m.iter().any(|x| x == "x-kde-force-image-copy");
    if liste.is_some() {
        [metin, None, None, None, liste]
    } else if resim.is_some() && (metin.is_none() || zorla) {
        [None, None, None, resim, None]
    } else {
        [metin, ilk(&["text/html"]), ilk(&["text/rtf", "application/rtf", "text/richtext"]), None, None]
    }
}

fn oku(o: &ExtDataControlOfferV1, mimeler: &[String], hat: &Connection, guncel: &dyn Fn() -> bool) -> Option<Yeni> {
    // Parola yöneticisinin işareti her şeyden önce bakılır; okunamıyorsa da gizli say.
    if mimeler.iter().any(|m| m.eq_ignore_ascii_case(GIZLI)) {
        let d = al(o, GIZLI, 256, hat, guncel)?;
        if d.is_empty() || crate::tur::metne(&d).trim() == "secret" {
            return None;
        }
    }
    let [metin, html, rtf, resim, liste] = sec(mimeler);
    let al = |m: Option<&str>, n: usize| m.and_then(|m| Some((m.to_string(), al(o, m, n, hat, guncel)?))).filter(|x| !x.1.is_empty());
    let metne = |x: Option<(String, Vec<u8>)>| x.map(|(_, b)| crate::tur::metne(&b));
    let y = Yeni {
        metin: metne(al(metin, EN_BUYUK_METIN)),
        html: al(html, EN_BUYUK_METIN),
        rtf: al(rtf, EN_BUYUK_METIN),
        resim: al(resim, EN_BUYUK_RESIM),
        liste: metne(al(liste, EN_BUYUK_METIN)),
        uyg: None,
    };
    guncel().then_some(y)
}

/// Tek biçimi okur. Sınırı aşarsa, 5 sn ses çıkmazsa ya da yeni kopyalama olursa bırakır.
fn al(o: &ExtDataControlOfferV1, mime: &str, en_cok: usize, hat: &Connection, guncel: &dyn Fn() -> bool) -> Option<Vec<u8>> {
    let mut b = [0i32; 2];
    if unsafe { libc::pipe2(b.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        return None;
    }
    let (mut oku, yaz) = unsafe { (File::from_raw_fd(b[0]), OwnedFd::from_raw_fd(b[1])) };
    o.receive(mime.to_string(), yaz.as_fd());
    hat.flush().ok()?;
    drop(yaz);
    let (mut v, mut t) = (Vec::new(), vec![0u8; 1 << 16]);
    let mut sessiz = 0;
    loop {
        let mut p = libc::pollfd { fd: oku.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let n = unsafe { libc::poll(&mut p, 1, 250) };
        if !guncel() {
            return None;
        }
        if n == 0 {
            sessiz += 1;
            if sessiz >= 20 {
                return None;
            }
            continue;
        }
        sessiz = 0;
        match oku.read(&mut t) {
            Ok(0) => return Some(v),
            Ok(n) => v.extend_from_slice(&t[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
        if v.len() > en_cok {
            eprintln!("stash: {mime} çok büyük, saklanmadı");
            return None;
        }
    }
}

fn dok(v: Veri, fd: OwnedFd) {
    // Alıcı boruyu "beklemesiz" açmış olabilir; yazmadan önce normale çevir.
    unsafe {
        let b = libc::fcntl(fd.as_raw_fd(), libc::F_GETFL);
        libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, b & !libc::O_NONBLOCK);
    }
    let mut c = File::from(fd);
    match v {
        Veri::Bellek(b) => {
            let _ = c.write_all(&b);
        }
        Veri::Dosya(d) => {
            let (mut yer, mut t) = (0, vec![0u8; 1 << 16]);
            while let Ok(n @ 1..) = d.read_at(&mut t, yer) {
                if c.write_all(&t[..n]).is_err() {
                    break;
                }
                yer += n as u64;
            }
        }
    }
}

macro_rules! sessiz {
    ($($t:ty),*) => { $(impl Dispatch<$t, ()> for Hal {
        fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
    })* };
}
sessiz!(wl_seat::WlSeat, ExtDataControlManagerV1, OrgKdeKwinFakeInput);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Hal {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ExtDataControlDeviceV1, ()> for Hal {
    fn event(h: &mut Self, _: &ExtDataControlDeviceV1, e: ext_data_control_device_v1::Event, _: &(), hat: &Connection, q: &QueueHandle<Self>) {
        use ext_data_control_device_v1::Event as E;
        match e {
            E::Selection { id } => h.secim(id, hat, q),
            E::PrimarySelection { id: Some(o) } => o.destroy(),
            _ => {}
        }
    }
    event_created_child!(Hal, ExtDataControlDeviceV1, [
        ext_data_control_device_v1::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, Mutex::new(Vec::new())),
    ]);
}

impl Dispatch<ExtDataControlOfferV1, Mutex<Vec<String>>> for Hal {
    fn event(_: &mut Self, _: &ExtDataControlOfferV1, e: ext_data_control_offer_v1::Event, l: &Mutex<Vec<String>>, _: &Connection, _: &QueueHandle<Self>) {
        if let ext_data_control_offer_v1::Event::Offer { mime_type } = e {
            l.lock().unwrap().push(mime_type);
        }
    }
}

impl Dispatch<ExtDataControlSourceV1, Arc<Sunulan>> for Hal {
    fn event(h: &mut Self, k: &ExtDataControlSourceV1, e: ext_data_control_source_v1::Event, s: &Arc<Sunulan>, _: &Connection, _: &QueueHandle<Self>) {
        use ext_data_control_source_v1::Event as E;
        match e {
            E::Send { mime_type, fd } => {
                if let Some((_, v)) = s.parcalar.iter().find(|p| p.0.contains(&mime_type)) {
                    let v = v.clone();
                    std::thread::spawn(move || dok(v, fd));
                }
            }
            E::Cancelled => {
                k.destroy();
                if h.kaynak.as_ref() == Some(k) {
                    h.kaynak = None;
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<OrgKdePlasmaWindowManagement, ()> for Hal {
    fn event(h: &mut Self, y: &OrgKdePlasmaWindowManagement, e: org_kde_plasma_window_management::Event, _: &(), _: &Connection, q: &QueueHandle<Self>) {
        if let org_kde_plasma_window_management::Event::WindowWithUuid { uuid, .. } = e {
            let p = y.get_window_by_uuid(uuid, q, ());
            h.pencereler.insert(p.id(), Pencere { kimlik: String::new(), etkin: false });
        }
    }
}

impl Dispatch<OrgKdePlasmaWindow, ()> for Hal {
    fn event(h: &mut Self, p: &OrgKdePlasmaWindow, e: org_kde_plasma_window::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use org_kde_plasma_window::Event as E;
        match e {
            E::AppIdChanged { app_id } => {
                if let Some(x) = h.pencereler.get_mut(&p.id()) {
                    x.kimlik = app_id;
                }
            }
            E::StateChanged { flags } => {
                if let Some(x) = h.pencereler.get_mut(&p.id()) {
                    x.etkin = flags & 1 != 0;
                }
            }
            E::Unmapped => {
                h.pencereler.remove(&p.id());
                p.destroy();
            }
            _ => return,
        }
        h.pencere_bildir();
    }
}

#[cfg(test)]
mod testler {
    use super::sec;
    fn s(m: &[&str]) -> [Option<String>; 5] {
        sec(&m.iter().map(|x| x.to_string()).collect::<Vec<_>>()).map(|x| x.map(String::from))
    }
    #[test]
    fn bicim_secimi() {
        let a = |x: &str| Some(x.to_string());
        // Firefox'tan resim: metin yok, html var
        assert_eq!(s(&["text/html", "image/jpeg", "image/png"]), [None, None, None, a("image/png"), None]);
        // Hesap tablosu: hem metin hem resim verir, metin kazanır
        assert_eq!(s(&["text/plain", "text/html", "image/png"]), [a("text/plain"), a("text/html"), None, None, None]);
        assert_eq!(s(&["text/plain", "image/png", "x-kde-force-image-copy"])[3], a("image/png"));
        assert_eq!(s(&["text/uri-list", "text/plain;charset=utf-8", "image/png"]), [a("text/plain;charset=utf-8"), None, None, None, a("text/uri-list")]);
        assert_eq!(s(&["TARGETS", "UTF8_STRING", "STRING"])[0], a("UTF8_STRING"));
        assert_eq!(s(&["x-ozel/bicim"]), [None, None, None, None, None]);
    }
}
