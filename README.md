# Stash

[Türkçe](README.tr.md)

Keeps everything you copy in a deck of cards that opens at the bottom of the screen. Open the deck with a shortcut, pick a card, and it is pasted where your cursor is. For KDE Plasma 6 (Wayland).

![Open deck](ekran/deste.png)

It recognises text, rich text, links, code, colours, images and file lists, and each card shows its own content. What you copied stays on the clipboard after the app you copied it from closes. The interface is in Turkish.

## Installation

With the prebuilt package, on an up-to-date Arch or CachyOS:

```sh
curl -L https://github.com/oktayyavuz/stash/releases/latest/download/stash-x86_64.tar.gz | tar xz
./stash/kur.sh --otomatik
```

From source:

```sh
./kur.sh --otomatik      # install and start at login
~/.local/bin/stash       # start now
```

It installs for your user only and needs no administrator rights. To update, run `./kur.sh` again; your history and settings are kept. Building from source needs Rust (`cargo`).

## Keys

| | |
|---|---|
| `Meta+Shift+V` | open or close the deck |
| start typing | search (content, name, type and app) |
| `←` `→` or the wheel | move between cards |
| `Enter`, `1`–`9` or click | paste |
| `Shift+Enter` | paste as plain text |
| `Ctrl+C` | copy to the clipboard only |
| `Space` | large preview |
| `Ctrl+P`, `F2` | pin, name |
| `Delete`, `Ctrl+Z` | delete, undo |
| `Tab` | filter by type |
| `Esc` | close |

Right-click opens a menu with the same actions. You can drag a card into another window. Pinned cards are exempt from the limits; in the "İğneli" (pinned) filter, `Ctrl+←` `Ctrl+→` reorder them.

![Large preview](ekran/onizleme.png)

### Giving Meta+V to Stash

Meta+V belongs to Plasma's own clipboard history, and Stash leaves it alone. To change that, go to System Settings > Keyboard > Shortcuts, remove Meta+V from the clipboard (Klipper) entry, then assign it to Stash's "Desteyi aç" (open the deck) entry. The two can run side by side.

## Privacy

- It makes no network connections. The history is in `~/.local/state/stash`, readable only by you; it is not encrypted.
- Content marked as a password is never stored. Neither is anything copied from password managers or from apps you choose in the settings.
- Recording stops with the button in the deck or `stash duraklat`, and resumes with `stash surdur`.
- With "Yalnız bellekte tut" (keep in memory only) on, the history is not written to disk and is gone when you log out. Pinned cards still stay on disk.

## Settings

![Settings](ekran/ayarlar.png)

Open them from the button in the deck or with `stash ayarlar`: number of cards (300), age (1 month), automatic pasting, images, reduced motion, apps to ignore, clearing the history. The file is `~/.config/stash.json`. If a terminal that is not on the list needs `Ctrl+Shift+V`, add its application ID to the `ucbirimler` list there.

## Uninstalling

```sh
./kaldir.sh              # removes the program, keeps history and settings
./kaldir.sh --hepsi      # removes everything
```

## Known limits

- The source app is taken from the window that was active when you copied. An app that copies in the background may be misattributed, and ignoring by app depends on this too.
- An app that puts a password on the clipboard without marking it, and is not on the list, is not recognised; add it in the settings.
- In apps that do not paste with `Ctrl+V`, the card goes to the clipboard and you paste it yourself.
- Text over 8 MB and images over 64 MB are not stored. When the whole history passes 600 MB, the oldest unpinned cards go. In long texts, search covers the first 20,000 characters.
- Tested with Plasma 6.8. It does not work in an X11 session.

`testler/calistir.sh` runs all tests. License: GPL-3.0-or-later. Font: Onest (SIL OFL 1.1).
