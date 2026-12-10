//! Mattilsynets designsystem (<https://github.com/Mattilsynet/design>) for server-rendret HTML.
//!
//! ```
//! let html = format!(
//!     "<head>{}</head><body><button class=\"{}\">Lagre</button></body>",
//!     lib_design::STYLE_TAG,
//!     lib_design::STYLES.button,
//! );
//! ```

include!(concat!(env!("OUT_DIR"), "/styles.rs"));

pub const CSS: &str = include_str!("../assets/styles.css");

pub const STYLE_TAG: &str = concat!("<style>", include_str!("../assets/styles.css"), "</style>");
