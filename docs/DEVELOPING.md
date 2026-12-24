# Developing

## How the code is arranged

| Folder | What is there |
|---|---|
| `crates/core` | The core in Rust: formats, index, search, morphology, pages of articles. It does not know where it runs |
| `crates/wasm` | The same core for the browser |
| `crates/host` | What is needed from the system: choosing a folder, speech, windows, links (Kotlin on Android) |
| `src-tauri` | The Tauri 2 app. Its name is in `tauri.conf.json` and `strings.xml` |
| `ui` | The interface in Svelte, the same everywhere |
| `scripts` | Tools: translations, test files, the emulator |

The app serves articles and their files from the address `http://dict.localhost`; the browser version puts them into the page.

Places to know in `ui/src/lib`:

- `options/options.svelte.ts`: every setting is a line there, and the search finds it by itself;
- `bars.svelte.ts`: buttons that can stand on the bars; what they do is in `act()` in `App.svelte`;
- `i18n.ts`: texts, see [TRANSLATING.md](TRANSLATING.md);
- `backend.ts`: the only place that knows whether this is an app or a browser.

## Building

You need Rust 1.95 or newer, Node 22, and `wasm-bindgen-cli` of the version in `crates/wasm/Cargo.toml`. For Android also JDK 17 or newer, the SDK and the NDK.

```sh
npm ci
npm run dev:web        # the browser version at http://localhost:1420
npm run build:web      # a static site in dist/web
npm run tauri android build -- --apk --target aarch64   # armv7 for 32 bits
```

The APK is not signed. Android accepts an update only with the same key as before; keys do not belong in the repository.

After a change of dependencies run `node scripts/licenses.mjs`: it collects the texts of licences for the app and refuses what does not fit the GPL 3.

The icon is drawn in `src-tauri/icons/source`. After a change copy `icon.svg` there to `ui/public/icon.svg` and run `npx tauri icon src-tauri/icons/source/icon.json`: it makes all sizes, for Android in `src-tauri/gen/android`.

## Checking

```sh
cargo test             # the core
npm run check          # types of the interface, after `npm run wasm`
npm run i18n           # translations
cargo run --release --example dictcli -p dict-core -- <folder> <cache> suggest '{"query":"horse"}'
```

`cargo test --workspace` also builds the desktop app and needs GTK on Linux.

## Old WebViews

The app has to work in WebView 52, which came with Android 7.

- JavaScript is compiled for Chrome 51 into one plain script. What is missing at run time comes from `ui/old.js`, which newer WebViews do not load.
- CSS is not compiled. `gap` in flex rows does nothing before Chrome 84: rows that need it have margins under `.nogap` in `app.css`. `inset`, `:is()` and `aspect-ratio` are missing too.
- Files in `crates/core/assets` go into articles as they are, without any compilation.
- WebView 83 and older do not tell the page about the theme of the system, so the app asks Android.

## Emulator without KVM

Where there is no hardware virtualisation the app shows a white page in the emulator because of a mistake in the emulator itself. `scripts/patch_emulator.py` fixes it in the emulator 37.3.10; phones do not have it. Start Android 7 with two cores, with four it hangs.
