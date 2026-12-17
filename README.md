# junction

[![GitHub](https://img.shields.io/badge/github-smearor%2Fjunction-blue)](https://github.com/smearor/junction)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Fonts: OFL-1.1](https://img.shields.io/badge/fonts-OFL--1.1-orange)](crates/junction/assets/FONT-LICENSE.txt)

The [Junction](https://www.theleagueofmoveabletype.com/junction) typeface by Caroline Hadilaksono ([The League of Moveable Type](https://www.theleagueofmoveabletype.com/)) as Rust embedded-font constants - a humanist sans-serif in three weights.

## Usage

```toml
[dependencies]
junction = { git = "https://github.com/smearor/junction", features = ["all"] }
```

```rust
// install all three weights into fontconfig's per-app font dir
junction::JUNCTION.install_app("my-app");

// or single weights into a directory of your choice
junction::JUNCTION_REGULAR.install(dir);
```

Each weight is an [`EmbeddedFont`](https://github.com/smearor/smearor-commons) constant behind its own feature flag, so the binary only carries the weights it uses. `JUNCTION` is the [`EmbeddedFonts`] set of all weights (feature `all`).

| Feature | Constant | File |
|---|---|---|
| `light` | `JUNCTION_LIGHT` | `Junction-light.otf` |
| `regular` | `JUNCTION_REGULAR` | `Junction-regular.otf` |
| `bold` | `JUNCTION_BOLD` | `Junction-bold.otf` |

## Font License

The font files in `crates/junction/assets/` are licensed under the [SIL Open Font License 1.1](crates/junction/assets/FONT-LICENSE.txt) (c) 2010 Caroline Hadilaksono, Reserved Font Name "Junction".

## Crate License

The crate source is licensed under [MIT](LICENSE).
