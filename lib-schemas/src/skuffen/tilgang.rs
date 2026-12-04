use crate::error::{ParseError, Result, SchemasError};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String", into = "String")]
pub struct Tilgangskode(String);

impl Tilgangskode {
    /// Opprett en tilgangskode, validerer at den ikke er tom.
    ///
    /// # Errors
    /// [`SchemasError::ParseError`] når `kode` er tom eller bare whitespace.
    pub fn new(kode: impl Into<String>) -> Result<Self> {
        let kode = kode.into();
        if kode.trim().is_empty() {
            return Err(SchemasError::ParseError(ParseError::Message(
                "tilgangskode er tom".to_string(),
            )));
        }
        Ok(Self(kode))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Tilgangskode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Tilgangskode {
    type Error = SchemasError;
    fn try_from(value: String) -> Result<Self> {
        Self::new(value)
    }
}

impl From<Tilgangskode> for String {
    fn from(value: Tilgangskode) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String", into = "String")]
pub struct Tilgangshjemmel(String);

impl Tilgangshjemmel {
    /// Opprett en tilgangshjemmel, validerer at den ikke er tom.
    ///
    /// # Errors
    /// [`SchemasError::ParseError`] når `hjemmel` er tom eller bare whitespace.
    pub fn new(hjemmel: impl Into<String>) -> Result<Self> {
        let hjemmel = hjemmel.into();
        if hjemmel.trim().is_empty() {
            return Err(SchemasError::ParseError(ParseError::Message(
                "tilgangshjemmel er tom".to_string(),
            )));
        }
        Ok(Self(hjemmel))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Tilgangshjemmel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Tilgangshjemmel {
    type Error = SchemasError;
    fn try_from(value: String) -> Result<Self> {
        Self::new(value)
    }
}

impl From<Tilgangshjemmel> for String {
    fn from(value: Tilgangshjemmel) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tilgjengelighet {
    Offentlig,
    Skjermet {
        tilgangskode: Tilgangskode,
        tilgangshjemmel: Tilgangshjemmel,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tilgangskode_validering_og_bare_string_serde() {
        assert!(Tilgangskode::new("").is_err());
        assert!(Tilgangskode::new("   ").is_err());
        let kode = Tilgangskode::new("UO").expect("gyldig tilgangskode");
        assert_eq!(kode.as_str(), "UO");
        assert_eq!(kode.to_string(), "UO");
        assert_eq!(
            serde_json::to_value(&kode).expect("serialisering av tilgangskode skal lykkes"),
            json!("UO")
        );
        let back: Tilgangskode = serde_json::from_value(json!("UO"))
            .expect("deserialisering av tilgangskode skal lykkes");
        assert_eq!(back, kode);
        assert!(serde_json::from_value::<Tilgangskode>(json!("")).is_err());
    }

    #[test]
    fn tilgangshjemmel_validering_og_bare_string_serde() {
        assert!(Tilgangshjemmel::new("").is_err());
        let h = Tilgangshjemmel::new("Offl. § 13").expect("gyldig tilgangshjemmel");
        assert_eq!(h.as_str(), "Offl. § 13");
        assert_eq!(
            serde_json::to_value(&h).expect("serialisering av tilgangshjemmel skal lykkes"),
            json!("Offl. § 13")
        );
        let back: Tilgangshjemmel = serde_json::from_value(json!("Offl. § 13"))
            .expect("deserialisering av tilgangshjemmel skal lykkes");
        assert_eq!(back, h);
    }

    #[test]
    fn tilgjengelighet_offentlig_er_bare_streng() {
        let t = Tilgjengelighet::Offentlig;
        let value = serde_json::to_value(&t).expect("serialisering av tilgjengelighet skal lykkes");
        assert_eq!(value, json!("Offentlig"));
        let back: Tilgjengelighet =
            serde_json::from_value(value).expect("deserialisering av tilgjengelighet skal lykkes");
        assert_eq!(back, t);
    }

    #[test]
    fn tilgjengelighet_skjermet_er_eksternt_tagget() {
        let t = Tilgjengelighet::Skjermet {
            tilgangskode: Tilgangskode::new("UO").expect("gyldig tilgangskode"),
            tilgangshjemmel: Tilgangshjemmel::new("Offl. § 13").expect("gyldig tilgangshjemmel"),
        };
        let value = serde_json::to_value(&t).expect("serialisering av tilgjengelighet skal lykkes");
        assert_eq!(
            value,
            json!({
                "Skjermet": {
                    "tilgangskode": "UO",
                    "tilgangshjemmel": "Offl. § 13"
                }
            })
        );
        let back: Tilgjengelighet =
            serde_json::from_value(value).expect("deserialisering av tilgjengelighet skal lykkes");
        assert_eq!(back, t);
    }

    #[test]
    fn skjermet_uten_gyldig_kode_avvises_ved_deserialisering() {
        let bad = json!({
            "Skjermet": { "tilgangskode": "", "tilgangshjemmel": "Offl. § 13" }
        });
        assert!(serde_json::from_value::<Tilgjengelighet>(bad).is_err());
    }
}
