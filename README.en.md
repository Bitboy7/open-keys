<p align="center">
  <img src="docs/img/logo.svg" alt="Open Keys logo" width="160">
</p>

<h1 align="center">Open Keys</h1>

<p align="center"><a href="README.md">Español</a> · English</p>

<p align="center">A desktop app for learning piano by playing, with a MIDI keyboard or your computer keyboard.</p>

## About

Open Keys started as an **open platform for music lovers**, made mainly for beginners looking for a **free** way to practise.

Learning an instrument should not depend on paying a subscription or owning a piano. A computer is enough: if you have a MIDI keyboard, even a small one, you can use it; if not, you can start with your computer keyboard.

The idea is simple:

- **Free:** no subscriptions, payments or accounts.
- **Open:** MIT-licensed code that you can use, change and share.
- **Start from zero:** songs by grade, short lessons and tips that tell you what to repeat.
- **Yours:** load your own MIDI files; your progress stays on your computer.

The project is at an early stage (MVP) and there is a lot to improve.

## The problem

People who start playing piano at home often run into three things:

- **They do not know what went wrong.** They repeat the whole song without knowing which bar or note to fix.
- **Theory stays on paper.** They read it, but do not connect it with the keys.
- **Their keyboard is small.** Many pieces do not fit on a 25-key controller such as the Arturia MiniLab 3.

## How it helps

- **Specific tips:** after each take it points to the bar, the note or the timing gap in milliseconds, and lets you loop that part.
- **Theory you play:** every step of a lesson ends on the keys.
- **One colour per note:** the same in the note lane, on the keyboard and in the lessons.
- **Fits your keyboard:** works from 25 keys up; it transposes by octaves and can play the hand you are not practising.

## Features

- Songs graded from 1 to 5, with search and filters by artist, status and BPM.
- **Wait** mode (the song waits for the right note) and **Tempo** mode.
- **Horizontal** or **falling** note view.
- A **Listen** button to hear the piece before playing it.
- Four sampled pianos: grand, upright, honky-tonk and electric.
- Songs adapt to the chosen keyboard (25, 37, 49 or 61 keys), moving what does not fit by an octave.
- Tips in a floating card that you can hide.
- Pieces from the [Mutopia Project](https://www.mutopiaproject.org/), with their licence shown.
- Import your own `.mid` files: choose the tracks and which hand plays each one.
- A timeline to jump to any point (or drag the note lane), and repeat while listening.
- Shortcuts: **Space** starts or pauses, **Esc** stops.
- A starry sparkle on every key you play.
- Synthesised metronome.
- Spanish and English; note names as Do Re Mi or C D E.
- Night and Midnight themes.

Practising works offline and without accounts. Internet is only used to download pieces (and, if you build from source, to fetch the pianos the first time).

The app interface is available in English: choose it under **Ajustes → Idioma**.

## Download

Installers for macOS (Apple Silicon) and Windows are on the [releases](https://github.com/Bitboy7/open-keys/releases/latest) page.

## Run from source

You need [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/), [pnpm](https://pnpm.io/) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```bash
pnpm install
pnpm sounds                             # downloads the pianos (~55 MB, once)
pnpm tauri dev                          # development
pnpm tauri build --bundles app,dmg      # macOS installer
```

It has been used on macOS with Apple Silicon. The Windows version is built automatically but has not been tried on real hardware yet; Linux is untested.

## Tests

```bash
pnpm sounds                             # the pianos must be there before compiling
cargo test                              # Rust core
cargo test -p openkeys-core -- --ignored  # sound of the four pianos
cargo test -p open-keys -- --ignored    # downloads (uses internet)
pnpm test                               # interface
```

## Layout

| Folder | Contents |
|---|---|
| `crates/core` | Practice, scoring, MIDI reading and synthesiser |
| `src-tauri` | MIDI ports, audio, files and downloads |
| `src` | Svelte interface |
| `scripts` | Piano download |
| `docs` | Requirements and plan (in Spanish) |

## Contributing

Ideas and bug reports are welcome in the [issues](https://github.com/Bitboy7/open-keys/issues). Some ways to help:

- Try the app with other MIDI keyboards and report what works.
- Build and test it on Windows or Linux.
- Suggest public-domain songs and theory lessons.
- Fix or add translations.

## Credits

Downloadable pieces come from the Mutopia Project and keep their own licence (public domain or CC BY-SA). The practice experience is inspired by [Melodics](https://melodics.com/).

## Licence

Piano samples come from [FreePats](https://freepats.zenvoid.org/): the YDP grand piano by Zenph Studios ([CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)); upright, honky-tonk and electric are CC0.

Photo credits for the pianos are in [src/assets/pianos](src/assets/pianos/CREDITOS.md).

Open Keys code is released under the [MIT licence](LICENSE). Pieces downloaded from the Mutopia Project keep their own licence.
