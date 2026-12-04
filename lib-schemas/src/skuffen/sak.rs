use crate::error::{Result, SchemasError};
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Sakstittel brukt ved opprettelse av saker i arkivet.
const SAKSTITTEL_MAX_LENGTH: usize = 256;

/// Tittel for en sak, validert for non-empty og max length.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(try_from = "String", into = "String")]
pub struct Sakstittel(String);

impl Sakstittel {
    /// Returner en redacted tittel for UO-handling.
    pub fn uo_tittel(&self) -> Sakstittel {
        Sakstittel("*****".to_string())
    }

    /// Rå tittel-string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<Sakstittel> for String {
    fn from(value: Sakstittel) -> Self {
        value.0
    }
}

impl FromStr for Sakstittel {
    type Err = SchemasError;

    fn from_str(s: &str) -> Result<Self> {
        let trimmed = s.trim();

        if trimmed.is_empty() {
            return Err(SakstittelError::Empty.into());
        }

        if trimmed.len() > SAKSTITTEL_MAX_LENGTH {
            return Err(SakstittelError::TooLong.into());
        }

        Ok(Sakstittel(trimmed.to_string()))
    }
}

impl TryFrom<&str> for Sakstittel {
    type Error = SchemasError;
    fn try_from(value: &str) -> Result<Self> {
        value.parse()
    }
}

impl TryFrom<String> for Sakstittel {
    type Error = SchemasError;
    fn try_from(value: String) -> Result<Self> {
        value.as_str().parse()
    }
}

impl fmt::Display for Sakstittel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Ordningsverdi i arkivnøkkel (Mattilsynet).
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(try_from = "String", into = "String")]
pub struct Ordningsverdi(String);

impl Ordningsverdi {
    /// Lag en ordningsverdi og sjekk non-empty og tillatte characters.
    ///
    /// # Errors
    /// [`SchemasError::ParseError`] når `s` er tom, inneholder tegn utenom sifre og
    /// `-`, eller har mer enn én `-`.
    pub fn new(s: String) -> Result<Self> {
        // non-empty
        if s.is_empty() {
            return Err(SchemasError::ParseError(
                "string is empty".to_string().into(),
            ));
        }

        // only digits or '-'
        if !s.chars().all(|c| c.is_ascii_digit() || c == '-') {
            return Err(SchemasError::ParseError(
                format!("invalid character in '{s}'").into(),
            ));
        }

        // max 1 '-'
        let hyphen_count = s.chars().filter(|&c| c == '-').count();
        if hyphen_count > 1 {
            return Err(SchemasError::ParseError(
                "more than one '-' found".to_string().into(),
            ));
        }

        Ok(Ordningsverdi(s))
    }

    /// Returner raw ordningsverdi string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Ordningsverdi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Ordningsverdi {
    type Error = SchemasError;
    fn try_from(value: String) -> Result<Self> {
        Self::new(value)
    }
}

impl From<Ordningsverdi> for String {
    fn from(value: Ordningsverdi) -> Self {
        value.0
    }
}

/// Saksstatus codes mappet til Skuffen conventions.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub enum Saksstatus {
    UnderBehandling,
    Ferdig,
    Avsluttet,
}

impl Saksstatus {
    /// Returner external code representation.
    pub fn code(self) -> char {
        match self {
            Saksstatus::UnderBehandling => 'B',
            Saksstatus::Ferdig => 'F',
            Saksstatus::Avsluttet => 'A',
        }
    }

    /// Parse fra external code representation.
    ///
    /// # Errors
    /// [`SchemasError::ParseError`] når `c` ikke er `'B'`, `'F'` eller `'A'`.
    pub fn from_char(c: char) -> Result<Self> {
        let saksstatus = match c {
            'B' => Self::UnderBehandling,
            'F' => Self::Ferdig,
            'A' => Self::Avsluttet,
            _ => {
                return Err(SchemasError::ParseError(
                    format!("Ukjent saksstatus: {c}").into(),
                ));
            }
        };
        Ok(saksstatus)
    }
}

/// Saksnummer formatert som `YYYY/<sequence>`.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct Saksnummer(String);

impl Saksnummer {
    /// Construct fra separate year og sequence parts.
    /// Resultatet formateres som `YYYY/<seq>`.
    ///
    /// # Errors
    /// [`SchemasError::ParseError`] når `year` ikke er i `[1000, 9999]`
    /// ([`SaksnummerError::UgyldigÅr`]) eller `sequence` er tom
    /// ([`SaksnummerError::ManglerSekvensnummer`]).
    pub fn new_from_parts(year: u16, sequence: impl AsRef<str>) -> Result<Self> {
        if !(1000..=9999).contains(&year) {
            return Err(SaksnummerError::UgyldigÅr(year).into());
        }
        let seq = sequence.as_ref();
        if seq.is_empty() {
            return Err(SaksnummerError::ManglerSekvensnummer.into());
        }
        Ok(Self(format!("{year}/{seq}")))
    }

    /// Construct fra en string med format `YYYY/<seq>`.
    /// - Year må være 4 digits og valid.
    /// - Sequence kan være en hvilken som helst non-empty string.
    ///
    /// # Errors
    /// [`SchemasError::ParseError`] når `s` ikke har formatet `YYYY/<seq>`
    /// ([`SaksnummerError::UgyldigFormat`]), `year` er utenfor `[1000, 9999]`
    /// ([`SaksnummerError::UgyldigÅr`]), eller `seq` er tom
    /// ([`SaksnummerError::ManglerSekvensnummer`]).
    pub fn new(s: impl Into<String>) -> Result<Self> {
        let s = s.into();
        let parts: Vec<&str> = s.splitn(2, '/').collect();
        if parts.len() != 2 {
            return Err(SaksnummerError::UgyldigFormat.into());
        }

        let year_str = parts[0];
        let seq_str = parts[1];

        let year: u16 = year_str
            .parse()
            .map_err(|_| SaksnummerError::UgyldigFormat)?;
        if !(1000..=9999).contains(&year) {
            return Err(SaksnummerError::UgyldigÅr(year).into());
        }

        if seq_str.is_empty() {
            return Err(SaksnummerError::ManglerSekvensnummer.into());
        }

        Ok(Self(s))
    }

    /// Returner raw saksnummer string.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returner parsed year part.
    pub fn year(&self) -> u16 {
        self.0[0..4].parse().expect("validated year")
    }

    /// Returner sequence part etter slash.
    pub fn sequence(&self) -> &str {
        &self.0[5..]
    }
}

impl fmt::Display for Saksnummer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Identifier for saker i arkivet (Sikri/Elements saksid).
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct ArkivSakId(pub String);

impl ArkivSakId {
    /// Returner raw arkiv-sak-id string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ArkivSakId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sakstittel_deserialisering_validerer() {
        // Gyldig tittel deserialiserer.
        assert!(serde_json::from_value::<Sakstittel>(serde_json::json!("Gyldig tittel")).is_ok());
        // Tom tittel avvises.
        assert!(serde_json::from_value::<Sakstittel>(serde_json::json!("")).is_err());
        assert!(serde_json::from_value::<Sakstittel>(serde_json::json!("   ")).is_err());
        // For lang tittel (> 256) avvises ved deserialisering.
        let long = "A".repeat(257);
        assert!(serde_json::from_value::<Sakstittel>(serde_json::json!(long)).is_err());
    }

    #[test]
    fn ordningsverdi_string_conversion() {
        let ordningsverdi = Ordningsverdi::new("123-45".to_string()).expect("gyldig ordningsverdi");
        assert_eq!(ordningsverdi.as_str(), "123-45");
        assert_eq!(ordningsverdi.to_string(), "123-45");
    }

    #[test]
    fn ordningsverdi_rejects_invalid_values() {
        assert!(Ordningsverdi::new("".to_string()).is_err());
        assert!(Ordningsverdi::new("12A".to_string()).is_err());
        assert!(Ordningsverdi::new("12-3-4".to_string()).is_err());
    }

    #[test]
    fn from_parts_valid() {
        let s = Saksnummer::new_from_parts(2025, "ABC123").expect("gyldig saksnummer");
        assert_eq!(s.as_str(), "2025/ABC123");
        assert_eq!(s.year(), 2025);
        assert_eq!(s.sequence(), "ABC123");
    }

    #[test]
    fn from_parts_rejects_invalid_year_or_empty_seq() {
        assert_eq!(
            Saksnummer::new_from_parts(999, "foo").expect_err("ugyldig år skal feile"),
            SaksnummerError::UgyldigÅr(999).into()
        );
        assert_eq!(
            Saksnummer::new_from_parts(2025, "").expect_err("tom sekvens skal feile"),
            SaksnummerError::ManglerSekvensnummer.into()
        );
    }

    #[test]
    fn from_string_valid_formats() {
        let s = Saksnummer::new("2025/123456").expect("gyldig saksnummer");
        assert_eq!(s.year(), 2025);
        assert_eq!(s.sequence(), "123456");

        let s = Saksnummer::new("2025/ABC-XYZ").expect("gyldig saksnummer");
        assert_eq!(s.sequence(), "ABC-XYZ");

        let s = Saksnummer::new("2025/foo_bar").expect("gyldig saksnummer");
        assert_eq!(s.sequence(), "foo_bar");
    }

    #[test]
    fn from_string_invalid_formats() {
        assert_eq!(
            Saksnummer::new("2025").expect_err("ugyldig format skal feile"),
            SaksnummerError::UgyldigFormat.into()
        );
        assert_eq!(
            Saksnummer::new("20a5/123").expect_err("ugyldig format skal feile"),
            SaksnummerError::UgyldigFormat.into()
        );
        assert_eq!(
            Saksnummer::new("2025/").expect_err("manglende sekvens skal feile"),
            SaksnummerError::ManglerSekvensnummer.into()
        );
        assert_eq!(
            Saksnummer::new("999/abc").expect_err("ugyldig år skal feile"),
            SaksnummerError::UgyldigÅr(999).into()
        );
    }

    #[test]
    fn display_roundtrip() {
        let s: Saksnummer = Saksnummer::new("2025/custom-seq").expect("gyldig saksnummer");
        assert_eq!(s.to_string(), "2025/custom-seq");
    }
}

/// Errors relatert til sakstittel validation.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub enum SakstittelError {
    Empty,
    TooLong,
}

impl fmt::Display for SakstittelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            SakstittelError::Empty => write!(f, "Sakstittel er tom."),
            SakstittelError::TooLong => write!(
                f,
                "Sakstittel er for lang. Max lengde: {SAKSTITTEL_MAX_LENGTH}"
            ),
        }
    }
}

impl std::error::Error for SakstittelError {}

/// Errors relatert til saksnummer parsing.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub enum SaksnummerError {
    UgyldigFormat,
    UgyldigÅr(u16),
    ManglerSekvensnummer,
}

impl fmt::Display for SaksnummerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            SaksnummerError::UgyldigFormat => write!(f, "must be formatted as <YYYY>/<seq>"),
            SaksnummerError::UgyldigÅr(y) => write!(
                f,
                "invalid year {y}; expected a 4-digit year in [1000, 9999]"
            ),
            SaksnummerError::ManglerSekvensnummer => write!(f, "missing sequence after slash"),
        }
    }
}

impl std::error::Error for SaksnummerError {}
