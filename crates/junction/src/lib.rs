//! The Junction typeface, embedded.
//!
//! All three cuts of [Junction](https://www.theleagueofmoveabletype.com/junction)
//! by Caroline Hadilaksono (The League of Moveable Type) ship as
//! [`EmbeddedFont`] entries, feature-gated per weight (`light`,
//! `regular`, `bold`) so a binary only carries what it declares -
//! plus `all` for the set. Junction is a humanist sans-serif that
//! reads well at card-UI sizes. The font is licensed under the SIL
//! Open Font License 1.1 (`assets/FONT-LICENSE.txt`), upstream at
//! <https://github.com/theleagueof/junction>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `Junction-light.otf` - light weight.
#[cfg(feature = "light")]
pub const JUNCTION_LIGHT: EmbeddedFont = EmbeddedFont {
    name: "Junction-light.otf",
    bytes: include_bytes!("../assets/Junction-light.otf"),
};

/// `Junction-regular.otf` - regular weight.
#[cfg(feature = "regular")]
pub const JUNCTION_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "Junction-regular.otf",
    bytes: include_bytes!("../assets/Junction-regular.otf"),
};

/// `Junction-bold.otf` - bold weight.
#[cfg(feature = "bold")]
pub const JUNCTION_BOLD: EmbeddedFont = EmbeddedFont {
    name: "Junction-bold.otf",
    bytes: include_bytes!("../assets/Junction-bold.otf"),
};

/// All three weights - install with `JUNCTION.install_app(app)`.
#[cfg(feature = "all")]
pub const JUNCTION: EmbeddedFonts = EmbeddedFonts::new(&[JUNCTION_LIGHT, JUNCTION_REGULAR, JUNCTION_BOLD]);
