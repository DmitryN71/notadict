# LutraDict (рабочее название)

Офлайн-словарь с открытым кодом: Android и браузер сейчас, iOS, Windows, macOS и Linux из того же кода позже.
Написан с нуля. Читает словари напрямую, без конвертации, и ничего никуда не отправляет: у приложения для Android нет даже разрешения на интернет.

План и состояние: [docs/PLAN.md](docs/PLAN.md). Чужой код и лицензии: [THIRD_PARTY.md](THIRD_PARTY.md).

| Формат | Файлы | Что читается |
|---|---|---|
| DSL | `.dsl`, `.dsl.dz`, `.files.zip` | UTF-8, UTF-16, Windows-125x; варианты заголовков, подстатьи, картинки, звук |
| LSD | `.lsd` | Lingvo 11, 12, x3, x5, x6, картинки внутри файла |
| MDict | `.mdx`, `.mdd` | версии 1.x и 2.x, zlib и LZO, скрытый индекс; стили, скрипты, картинки, звук |
| StarDict | `.ifo`, `.idx`, `.dict(.dz)`, `.syn` | текст, HTML, XDXF |

## Устройство

| Папка | Что там |
|---|---|
| `crates/core` | Ядро на Rust: форматы, индекс, поиск, сборка страницы статьи. Не знает, где работает |
| `crates/wasm` | То же ядро для браузера |
| `crates/host` | То, что нужно от системы: выбор папки, озвучка, ссылки (Kotlin для Android) |
| `src-tauri` | Приложение на Tauri 2. Название меняется в `tauri.conf.json` |
| `ui` | Интерфейс на Svelte, один для всех платформ |

Каждый словарь показывается в своём изолированном фрейме. Его стили и скрипты не видят ни приложение, ни соседей, ни сеть.

## Сборка

Нужны Rust, Node 22 и `wasm-bindgen-cli` той же версии, что в `crates/wasm/Cargo.toml`. Для Android ещё JDK 17+, SDK и NDK.

```sh
npm ci
cargo test                                # тесты ядра
npm run dev:web                           # браузер: http://localhost:1420
npm run build:web                         # статический сайт в dist/web
npm run tauri android build -- --apk --target aarch64
cargo run --release --example dictcli -p dict-core -- <папка> <кэш> suggest '{"query":"horse"}'
```
