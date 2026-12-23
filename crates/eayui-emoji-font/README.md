# eayui-emoji-font

[Noto Color Emoji](https://github.com/googlefonts/noto-emoji) for web builds of [eayui](https://github.com/Eay-Core/eayui). It is a crate of its own because the font is about 11 MB, and only web builds with the `color-emoji` feature need it.

Do not depend on it directly; turn on the `color-emoji` feature of `eayui`.

The font is licensed under the SIL Open Font License 1.1 (`LICENSE-OFL.txt`).
