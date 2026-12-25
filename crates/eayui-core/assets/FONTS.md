# Bundled fonts

All fonts are licensed under the SIL Open Font License 1.1 and shipped as subsets.

| File | Upstream | Subset |
| --- | --- | --- |
| `Geist-*.ttf` | [Geist](https://github.com/vercel/geist-font) 1.9.2, static instances, unhinted | Latin UI text; features `case ccmp frac kern locl mark mkmk pnum tnum` |
| `JetBrainsMono-Regular.ttf` | [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) | Latin + arrows, technical symbols (`⌘⌥⇧⌫⏎`), box drawing, geometric shapes, dingbats, math operators; features `calt ccmp frac locl` |
| `NotoSansArabic-Regular.ttf` | [Noto Sans Arabic](https://github.com/notofonts/arabic) | Arabic + presentation forms, full shaping features |
| `../../eayui-emoji-font/src/NotoColorEmoji.ttf` | [Noto Color Emoji](https://github.com/googlefonts/noto-emoji) (Debian `fonts-noto-color-emoji` 2.051, CBDT bitmaps) | Full, unsubset; WASM only (`LICENSE-OFL.txt` in that crate) |

WASM builds use only these fonts; native builds also load system fonts. The colour emoji face is included only in WASM builds, and emoji runs on WASM are shaped with it.

The docs site registers [Manrope](https://github.com/googlefonts/manrope) for itself, from `crates/eayui-docs/assets/fonts`: static instances with the character set of the Geist files. Apps do not get it.
