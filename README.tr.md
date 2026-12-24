# Stash

[English](README.md)

Kopyaladığın her şeyi ekranın altında açılan bir kart destesinde tutar. Desteyi kısayolla aç, kartı seç, imlecin olduğu yere yapışsın. KDE Plasma 6 (Wayland) içindir.

![Açık deste](ekran/deste.png)

Yazı, biçimli yazı, bağlantı, kod, renk, resim ve dosya listelerini tanır; her kart kendi içeriğini gösterir. Bir uygulama kapanınca kopyaladığın şey panoda kalır.

## Kurulum

Güncel Arch ya da CachyOS'ta derlenmiş paketle:

```sh
curl -L https://github.com/oktayyavuz/stash/releases/latest/download/stash-x86_64.tar.gz | tar xz
./stash/kur.sh --otomatik
```

Kaynaktan:

```
./kur.sh --otomatik      # kur, oturum açılınca kendiliğinden başlasın
~/.local/bin/stash       # hemen başlat
```

Yalnız senin kullanıcına kurulur, yönetici yetkisi istemez. Güncellemek için `./kur.sh` yeniden çalıştırılır; geçmişin ve ayarların durur. Kaynaktan derlemek için Rust (`cargo`) gerekir.

## Tuşlar

| | |
|---|---|
| `Meta+Shift+V` | desteyi aç, kapat |
| yazmaya başla | ara (içerik, ad, tür ve uygulama) |
| `←` `→` ya da tekerlek | kartlar arasında gez |
| `Enter`, `1`–`9` ya da tık | yapıştır |
| `Shift+Enter` | düz metin olarak yapıştır |
| `Ctrl+C` | yalnız panoya koy |
| `Boşluk` | büyük göster |
| `Ctrl+P`, `F2` | iğnele, ad ver |
| `Delete`, `Ctrl+Z` | sil, geri al |
| `Tab` | tür süzgeci |
| `Esc` | kapat |

Sağ tık bu işlerin menüsünü açar. Kart tutulup başka bir pencereye sürüklenebilir. İğneli kartlar sınırlara takılmaz; "İğneli" süzgecinde `Ctrl+←` `Ctrl+→` ile sıralanır.

![Büyük gösterim](ekran/onizleme.png)

### Meta+V'yi Stash'e vermek

Meta+V, Plasma'nın kendi pano geçmişindedir; Stash ona dokunmaz. Değiştirmek için Sistem Ayarları > Klavye > Kısayollar bölümünde Meta+V'yi Pano'nun (Klipper) satırından kaldır, sonra aynı yerde Stash'in "Desteyi aç" satırına ata. İkisi yan yana çalışabilir.

## Gizlilik

- Hiçbir ağ bağlantısı kurmaz. Geçmiş `~/.local/state/stash` içinde, yalnız senin okuyabileceğin izinlerle durur; şifrelenmez.
- Parola olarak işaretlenen içerik hiç saklanmaz. Parola yöneticilerinden ve ayarlarda seçtiğin uygulamalardan kopyalananlar da saklanmaz.
- Kayıt destedeki düğmeyle ya da `stash duraklat` ile durur, `stash surdur` ile sürer.
- "Yalnız bellekte tut" açıkken geçmiş diske yazılmaz, oturum kapanınca gider. İğneli kartlar yine diskte durur.

## Ayarlar

![Ayarlar](ekran/ayarlar.png)

Destedeki ayar düğmesi ya da `stash ayarlar` açar: kart sayısı (300), süre (1 ay), kendiliğinden yapıştırma, resimler, hareketi azaltma, saklanmayacak uygulamalar, geçmişi silme. Dosyası `~/.config/stash.json`. Listede olmayan bir uçbirim `Ctrl+Shift+V` istiyorsa uygulama kimliğini oradaki `ucbirimler` listesine ekle.

## Kaldırma

```
./kaldir.sh              # program gider, geçmiş ve ayarlar kalır
./kaldir.sh --hepsi      # hepsi gider
```

## Bilinen sınırlar

- Kaynak uygulama, kopyalama anında etkin olan pencereden anlaşılır. Arka planda kopyalayan bir uygulama yanlış görünebilir, uygulamaya göre saklamama da buna bağlıdır.
- Parolayı işaretlemeden panoya koyan ve listede olmayan bir uygulama tanınmaz; onu ayarlardan ekle.
- `Ctrl+V` ile yapıştırmayan uygulamalarda kart panoya konur, yapıştırmayı sen yaparsın.
- 8 MB'tan büyük yazı ve 64 MB'tan büyük resim saklanmaz. Geçmişin tamamı 600 MB'ı aşınca en eski iğnesiz kartlar gider. Uzun yazılarda arama ilk 20.000 harfe bakar.
- Plasma 6.8 ile denendi. X11 oturumunda çalışmaz.

`testler/calistir.sh` bütün testleri çalıştırır. Lisans: GPL-3.0-or-later. Yazı tipi: Onest (SIL OFL 1.1).
