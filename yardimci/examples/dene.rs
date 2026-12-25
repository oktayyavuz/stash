//! Deneme oturumu için yardımcı: sahte tuş ve fare, panoya koyma, panoyu okuma.
//! Kurulmaz; gerçek oturumda çalıştırma.
//!
//!   dene kopyala mime§metin|mime§@dosya ...   (öldürülene ya da başkası kopyalayana dek durur)
//!   dene oku [mime]
//!   dene tus meta+shift+v enter ...
//!   dene yaz "metin"
//!   dene fare x y [sol|sag|bas|birak|asagi|yukari] ...

use std::io::{Read, Write};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::sync::Mutex;
use std::time::Duration;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::{self, ExtDataControlOfferV1},
    ext_data_control_source_v1::{self, ExtDataControlSourceV1},
};

mod girdi {
    use wayland_client;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        wayland_scanner::generate_interfaces!("protokol/fake-input.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protokol/fake-input.xml");
}
use girdi::org_kde_kwin_fake_input::OrgKdeKwinFakeInput;

#[derive(Default)]
struct H {
    secim: Option<ExtDataControlOfferV1>,
    bitti: bool,
}
macro_rules! sessiz { ($($t:ty),*) => { $(impl Dispatch<$t, ()> for H {
    fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} })* }; }
sessiz!(wl_seat::WlSeat, ExtDataControlManagerV1, OrgKdeKwinFakeInput);
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for H {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ExtDataControlDeviceV1, ()> for H {
    fn event(h: &mut Self, _: &ExtDataControlDeviceV1, e: ext_data_control_device_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_data_control_device_v1::Event::Selection { id } = e {
            h.secim = id;
        }
    }
    event_created_child!(H, ExtDataControlDeviceV1, [ext_data_control_device_v1::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, Mutex::new(Vec::new()))]);
}
impl Dispatch<ExtDataControlOfferV1, Mutex<Vec<String>>> for H {
    fn event(_: &mut Self, _: &ExtDataControlOfferV1, e: ext_data_control_offer_v1::Event, l: &Mutex<Vec<String>>, _: &Connection, _: &QueueHandle<Self>) {
        if let ext_data_control_offer_v1::Event::Offer { mime_type } = e {
            l.lock().unwrap().push(mime_type);
        }
    }
}
type Veriler = Vec<(String, Vec<u8>)>;
impl Dispatch<ExtDataControlSourceV1, Veriler> for H {
    fn event(h: &mut Self, _: &ExtDataControlSourceV1, e: ext_data_control_source_v1::Event, v: &Veriler, _: &Connection, _: &QueueHandle<Self>) {
        match e {
            ext_data_control_source_v1::Event::Send { mime_type, fd } => {
                if let Some((_, b)) = v.iter().find(|x| x.0 == mime_type) {
                    let _ = std::fs::File::from(fd).write_all(b);
                }
            }
            ext_data_control_source_v1::Event::Cancelled => h.bitti = true,
            _ => {}
        }
    }
}

fn simge(t: &str) -> u32 {
    match t {
        "meta" => 0xffeb,
        "shift" => 0xffe1,
        "ctrl" => 0xffe3,
        "alt" => 0xffe9,
        "enter" => 0xff0d,
        "esc" => 0xff1b,
        "tab" => 0xff09,
        "f11" => 0xffc8,
        "sil" => 0xffff,
        "geri" => 0xff08,
        "sol" => 0xff51,
        "yukari" => 0xff52,
        "sag" => 0xff53,
        "asagi" => 0xff54,
        "bas" => 0xff50,
        "son" => 0xff57,
        "bosluk" => 0x20,
        "print" => 0xff61,
        "f2" => 0xffbf,
        t => harf(t.chars().next().unwrap()),
    }
}
fn harf(c: char) -> u32 {
    match c {
        'ı' => 0x2b9,
        'İ' => 0x2a9,
        'ş' => 0x2ba,
        'ğ' => 0x2bb,
        c if (c as u32) < 0x100 => c as u32,
        c => 0x0100_0000 | c as u32,
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let hat = Connection::connect_to_env().unwrap();
    let (genel, mut sira) = registry_queue_init::<H>(&hat).unwrap();
    let q = sira.handle();
    let mut h = H::default();
    let bekle = |ms: u64| {
        hat.flush().unwrap();
        std::thread::sleep(Duration::from_millis(ms));
    };
    let pano = || {
        let s: wl_seat::WlSeat = genel.bind(&q, 1..=1, ()).unwrap();
        let y: ExtDataControlManagerV1 = genel.bind(&q, 1..=1, ()).unwrap();
        (y.get_data_device(&s, &q, ()), y)
    };
    let girdi = || {
        let g: OrgKdeKwinFakeInput = genel.bind(&q, 6..=6, ()).unwrap();
        g.authenticate("dene".into(), "deneme".into());
        g
    };
    match a[0].as_str() {
        "kopyala" => {
            let (d, y) = pano();
            let v: Veriler = a[1..]
                .iter()
                .map(|x| {
                    let (m, i) = x.split_once("§").unwrap();
                    (m.to_string(), i.strip_prefix('@').map_or_else(|| i.as_bytes().to_vec(), |f| std::fs::read(f).unwrap()))
                })
                .collect();
            let k = y.create_data_source(&q, v.clone());
            v.iter().for_each(|x| k.offer(x.0.clone()));
            d.set_selection(Some(&k));
            while !h.bitti {
                sira.blocking_dispatch(&mut h).unwrap();
            }
        }
        "oku" => {
            let _d = pano();
            sira.roundtrip(&mut h).unwrap();
            let Some(o) = &h.secim else { return println!("(pano boş)") };
            let l = o.data::<Mutex<Vec<String>>>().unwrap().lock().unwrap().clone();
            let Some(m) = a.get(1) else { return println!("{}", l.join("\n")) };
            let mut b = [0; 2];
            assert_eq!(unsafe { libc::pipe2(b.as_mut_ptr(), libc::O_CLOEXEC) }, 0);
            let (mut r, w) = unsafe { (std::fs::File::from_raw_fd(b[0]), OwnedFd::from_raw_fd(b[1])) };
            o.receive(m.clone(), w.as_fd());
            hat.flush().unwrap();
            drop(w);
            let mut v = vec![];
            r.read_to_end(&mut v).unwrap();
            std::io::stdout().write_all(&v).unwrap();
        }
        "tus" => {
            let g = girdi();
            sira.roundtrip(&mut h).unwrap();
            for t in &a[1..] {
                if let Some(ms) = t.strip_prefix(':') {
                    bekle(ms.parse().unwrap());
                    continue;
                }
                // "_alt" basılı tutar, "^alt" bırakır
                if let Some(k) = t.strip_prefix('_').filter(|k| !k.is_empty()) {
                    g.keyboard_keysym(simge(k), 1);
                    bekle(35);
                    continue;
                }
                if let Some(k) = t.strip_prefix('^').filter(|k| !k.is_empty()) {
                    g.keyboard_keysym(simge(k), 0);
                    bekle(35);
                    continue;
                }
                let l: Vec<u32> = t.split('+').map(simge).collect();
                l.iter().for_each(|s| g.keyboard_keysym(*s, 1));
                bekle(12);
                l.iter().rev().for_each(|s| g.keyboard_keysym(*s, 0));
                bekle(35);
            }
            sira.roundtrip(&mut h).unwrap();
        }
        // Basılı tutup bırakma: "basili shift enter 400"
        "basili" => {
            let g = girdi();
            sira.roundtrip(&mut h).unwrap();
            g.keyboard_keysym(simge(&a[1]), 1);
            bekle(20);
            g.keyboard_keysym(simge(&a[2]), 1);
            g.keyboard_keysym(simge(&a[2]), 0);
            bekle(a[3].parse().unwrap());
            g.keyboard_keysym(simge(&a[1]), 0);
            bekle(30);
        }
        "yaz" => {
            let g = girdi();
            sira.roundtrip(&mut h).unwrap();
            for c in a[1].chars() {
                g.keyboard_keysym(harf(c), 1);
                g.keyboard_keysym(harf(c), 0);
                bekle(15);
            }
            sira.roundtrip(&mut h).unwrap();
        }
        "fare" => {
            let g = girdi();
            sira.roundtrip(&mut h).unwrap();
            let mut i = 1;
            while i < a.len() {
                match a[i].as_str() {
                    "sol" | "sag" => {
                        let d = if a[i] == "sol" { 0x110 } else { 0x111 };
                        g.button(d, 1);
                        bekle(25);
                        g.button(d, 0);
                    }
                    "bas" => g.button(0x110, 1),
                    "birak" => g.button(0x110, 0),
                    "asagi" => g.axis(0, 15.0),
                    "yukari" => g.axis(0, -15.0),
                    x if x.starts_with(':') => bekle(x[1..].parse().unwrap()),
                    x => {
                        g.pointer_motion_absolute(x.parse().unwrap(), a[i + 1].parse().unwrap());
                        i += 1;
                    }
                }
                bekle(25);
                i += 1;
            }
            sira.roundtrip(&mut h).unwrap();
        }
        x => panic!("bilinmeyen: {x}"),
    }
}
