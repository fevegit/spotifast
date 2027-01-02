# Spotifast (unofficial Windows fork)

**English** · [Español](README.es.md)

[Download](https://github.com/fevegit/spotifast/releases/latest) · [Original project](https://github.com/crmne/spotifast) · [Contribute](#contributing)

A native Spotify client for Windows, written in Rust, based on
[Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino and restyled
to look closer to Spotify's desktop app.

> This is an unofficial project. It is not affiliated with, endorsed by or
> sponsored by Spotify. Spotify is a trademark of Spotify AB.

![Liked Songs](customization/screenshots/liked-en.jpg)

## Why this fork

I made this fork because I liked Spotifast's performance and philosophy, but its
interface did not quite convince me. I wanted a native, lightweight alternative
with a visual experience as close as possible to the official Spotify. So I
decided to customise it and share the result with the community.

I do not intend to actively maintain this fork. Anyone who wants to improve it,
fix bugs or add features is welcome to contribute. I will review contributions
occasionally, with no commitment to support or regular updates.

## What changes

- Top bar, library, playlist and Liked Songs pages, player bar and context menus
  laid out like Spotify's desktop app.
- A "Now playing" panel with the cover, the artist, credits and the next song.
- Figtree as the interface typeface.
- Fixes for the volume slider jumping and for missing artist pictures.

Everything else, including playback, Spotify Connect, the Winamp mini player and
MilkDrop, comes from Spotifast. See its
[documentation](https://spotifast.rocks/) for those.

| Home | Artist |
|---|---|
| ![Home](customization/screenshots/home-en.jpg) | ![Artist page](customization/screenshots/artist-en.jpg) |

The screenshots are the application itself running with its built-in sample
library, not a real account.

## Install

You need Windows 10 or 11 (x64) and Spotify Premium.

1. From the [latest release](https://github.com/fevegit/spotifast/releases/latest),
   download the `.msi` installer, or the `.zip` for a portable copy. The binaries
   are not code-signed, so SmartScreen may warn you. `checksums.txt` lists their
   SHA-256.
2. Create an app in the
   [Spotify developer dashboard](https://developer.spotify.com/dashboard) with the
   redirect URI `http://127.0.0.1:8989/login` and **Web API** ticked, then paste
   its Client ID into Spotifast and sign in.
   [Step-by-step guide](https://spotifast.rocks/getting-started/#make-a-spotify-app).
3. To play on this computer, follow the
   [Spotify Soloist](https://spotifast.rocks/soloist/) setup the app offers, or
   choose the built-in player.

The installer **replaces an installed copy of the original Spotifast** and keeps
its settings and sign-in. The app only updates from this repository's releases.

## Performance

Against the original Spotifast 0.19.0, both built from source with the demo
library, on an i7-12700KF, RTX 3070, 32 GB, Windows 11. Medians of 5 runs (7 for
navigation and scrolling).

| Original → this fork | Window shown (ms) | Resident RAM (MiB) | Private RAM (MiB) | CPU (% of one core) | GPU (%) |
|---|---|---|---|---|---|
| Idle | 266 → 269 | 133 → 133 | 124 → 125 | 0.0 → 0.0 | 0.0 → 0.0 |
| Minimised | 261 → 264 | 131 → 133 | 125 → 127 | 0.4 → 0.4 | 0.0 → 0.0 |
| Navigation | 254 → 249 | 136 → 137 | 133 → 135 | 3.6 → 2.8 | 0.0 → 0.0 |
| Scrolling | 250 → 254 | 135 → 135 | 126 → 128 | 15.5 → 13.1 | 1.4 → 1.2 |
| Playback (demo) | 264 → 259 | 132 → 133 | 122 → 127 | 0.0 → 0.0 | 0.0 → 0.0 |

In short: performance is about the same as the original. These runs simulate
activity and play no audio. To repeat them, see
[customization/](customization/README.md).

## Known limitations

- Windows x64 only. The other platforms of the original are not built or tested here.
- It is close to Spotify's interface, not identical. Liked Songs has no genre
  filters, there is no download button, and search and sort look different.
- Context menus lack some of Spotify's entries, such as Jam.
- The artist panel shows no upcoming concerts, and credits only the main artist.
- Upstream changes are not merged automatically.

## Building

With Rust 1.98 or newer and `glew:x64-windows-static` from
[vcpkg](https://vcpkg.io) (set `VCPKG_INSTALLATION_ROOT`):

```powershell
cargo build --release --locked
```

## Contributing

Pull requests are welcome. Keep them focused, describe what you tested and run
`cargo test` first. I review them occasionally.

## Credits and licence

- [Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino, which does
  the hard work.
- [librespot](https://github.com/librespot-org/librespot),
  [egui](https://www.egui.rs), [fastframe](https://fastframe.dev),
  [projectM](https://github.com/projectM-visualizer/projectm) and the
  [Figtree](https://github.com/erikdkennedy/figtree) typeface.

[MIT](LICENSE), as the original. Bundled components keep their own licences:
see [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
