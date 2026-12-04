use crate::bilde::response::ImageMetaData;
use crate::client::ApiClient;
use crate::error::ApiError;
use crate::error::Result;
use tracing::{error, info};

pub struct BildeClient {
    api_client: ApiClient,
}

impl BildeClient {
    pub async fn new() -> Self {
        BildeClient {
            api_client: ApiClient::new("BILDE_API", "KEYCLOAK").await,
        }
    }

    /// Henter et bilde og returnerer bytes sammen med innholdstypen.
    ///
    /// # Errors
    /// [`ApiError::ClientError`] ved nettverks-, HTTP- (inkl. ikke-2xx-svar) eller respons-lesingsfeil,
    /// [`ApiError::AuthError`] når token-refresh ikke gir gyldig autentisering.
    pub async fn hent_bilde(
        &self,
        bilde_id: String,
        storrelse: String,
        filter: String,
    ) -> Result<(Vec<u8>, String)> {
        let url = format!(
            "{}/kategorier/bilder/{}/{}?filter.app={}",
            self.api_client.get_base_url(),
            bilde_id,
            storrelse,
            filter,
        );
        info!("Henter bilde fra: {url:?}");
        let request = self
            .api_client
            .get_client()
            .get(&url)
            .bearer_auth(self.api_client.get_token().await);
        let response = self.api_client.send_request_with_refresh(request).await?;

        if response.status().is_success() {
            let content_type = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("application/octet-stream")
                .to_string();

            let bilde_data = response.bytes().await.map_err(|e| ApiError::ClientError {
                resource: "reqwest".to_string(),
                error_message: e.to_string(),
            })?;

            Ok((bilde_data.to_vec(), content_type))
        } else {
            let status = response.status();
            let error_message = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            error!(
                "Klarte ikke hente bilde. bilde_id {bilde_id}, error code {status}, error message {error_message}"
            );
            Err(ApiError::ClientError {
                resource: "bilde-api".to_string(),
                error_message: format!(
                    "Failed to fetch bilde. HTTP Status: {status}, response: {error_message}"
                ),
            })
        }
    }

    /// Henter et hvittkjøtt-bilde med filteret `MAKKS_HK`.
    ///
    /// # Errors
    /// [`ApiError::ClientError`] ved nettverks-, HTTP- (inkl. ikke-2xx-svar) eller respons-lesingsfeil,
    /// [`ApiError::AuthError`] når token-refresh ikke gir gyldig autentisering.
    pub async fn hent_bilde_hvittkjott(
        &self,
        bilde_id: String,
        storrelse: String,
    ) -> Result<(Vec<u8>, String)> {
        let bilder = self
            .hent_bilde(bilde_id, storrelse, "MAKKS_HK".to_string())
            .await?;
        Ok(bilder)
    }

    /// Henter et rødtkjøtt-bilde med filteret `MAKKS`.
    ///
    /// # Errors
    /// [`ApiError::ClientError`] ved nettverks-, HTTP- (inkl. ikke-2xx-svar) eller respons-lesingsfeil,
    /// [`ApiError::AuthError`] når token-refresh ikke gir gyldig autentisering.
    pub async fn hent_bilde_rodtkjott(
        &self,
        bilde_id: String,
        storrelse: String,
    ) -> Result<(Vec<u8>, String)> {
        let bilder = self
            .hent_bilde(bilde_id, storrelse, "MAKKS".to_string())
            .await?;
        Ok(bilder)
    }

    /// Henter metadata for et bilde.
    ///
    /// # Errors
    /// [`ApiError::ClientError`] ved nettverks- eller HTTP-feil (inkl. ikke-2xx-svar),
    /// [`ApiError::ParseError`] når responsen ikke kan deserialiseres til [`ImageMetaData`].
    pub async fn hent_bilde_metadata(
        &self,
        bilde_id: String,
        filter: String,
    ) -> Result<ImageMetaData> {
        let url = format!(
            "{}/kategorier/bilder/{}?filter.app={}",
            self.api_client.get_base_url(),
            bilde_id,
            filter,
        );
        info!("Henter bilde metadata fra: {url:?}");
        let response = self.api_client.api_get(&url).await?;

        if response.status().is_success() {
            let metadata: ImageMetaData = response
                .json()
                .await
                .map_err(|e| ApiError::ParseError(e.to_string()))?;
            info!("Hentet bilde metadata {metadata:?} fra bilde api.");
            Ok(metadata)
        } else {
            let status = response.status();
            let error_message = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            error!(
                "Klarte ikke hente bilde medtadata. bilde_id {bilde_id}, error code {status}, error message {error_message}"
            );
            Err(ApiError::ClientError {
                resource: "bilde-api".to_string(),
                error_message: format!(
                    "Failed to fetch bilde metadata. HTTP Status: {status}, response: {error_message}"
                ),
            })
        }
    }

    /// Henter metadata for et rødtkjøtt-bilde med filteret `MAKKS`.
    ///
    /// # Errors
    /// [`ApiError::ClientError`] ved nettverks- eller HTTP-feil (inkl. ikke-2xx-svar),
    /// [`ApiError::ParseError`] når responsen ikke kan deserialiseres til [`ImageMetaData`].
    pub async fn hent_bilde_metadata_rodtkjott(&self, bilde_id: String) -> Result<ImageMetaData> {
        let bilde_meta_data = self
            .hent_bilde_metadata(bilde_id, "MAKKS".to_string())
            .await?;
        Ok(bilde_meta_data)
    }

    /// Henter metadata for et hvittkjøtt-bilde med filteret `MAKKS_HK`.
    ///
    /// # Errors
    /// [`ApiError::ClientError`] ved nettverks- eller HTTP-feil (inkl. ikke-2xx-svar),
    /// [`ApiError::ParseError`] når responsen ikke kan deserialiseres til [`ImageMetaData`].
    pub async fn hent_bilde_metadata_hvittkjott(&self, bilde_id: String) -> Result<ImageMetaData> {
        let bilde_meta_data = self
            .hent_bilde_metadata(bilde_id, "MAKKS_HK".to_string())
            .await?;
        Ok(bilde_meta_data)
    }
}
