use async_nats::Client;
use secrecy::{ExposeSecret, SecretString};

use crate::error::Result;

#[derive(Debug, Clone)]
pub struct NatsConfiguration {
    url: String,
    credentials: SecretString,
    connection_name: String,
}

impl NatsConfiguration {
    #[allow(clippy::unused_async)]
    pub async fn new(url: &str, credentials: &str, connection_name: &str) -> NatsConfiguration {
        NatsConfiguration {
            url: url.to_string(),
            credentials: SecretString::new(credentials.into()),
            connection_name: connection_name.to_string(),
        }
    }

    /// Bygger en [`NatsConfiguration`] fra `NATS_URL` og `NATS_CREDENTIALS`.
    ///
    /// # Errors
    /// [`Error::ConfigError`] når `NATS_URL` eller `NATS_CREDENTIALS` mangler.
    #[allow(clippy::unused_async)]
    pub async fn build(connection_name: &str) -> Result<NatsConfiguration> {
        let url = std::env::var("NATS_URL")?;
        let credentials = std::env::var("NATS_CREDENTIALS")?;

        Ok(NatsConfiguration {
            credentials: SecretString::new(credentials.into_boxed_str()),
            url,
            connection_name: connection_name.to_string(),
        })
    }
}

/// Oppretter en tilkoblet NATS-klient.
///
/// # Errors
/// [`Error::ConnectionError`] når tilkoblingen til `config.url` feiler. Merk: parsing av
/// credentials bruker `expect` og kan panikere.
pub async fn create_client(config: NatsConfiguration) -> Result<Client> {
    let client = async_nats::ConnectOptions::with_credentials(config.credentials.expose_secret())
        .expect("Failed to parse static Nats credentials")
        .name(config.connection_name)
        .connect(config.url)
        .await?;
    Ok(client)
}

#[allow(clippy::unused_async)]
pub async fn create_jetstream_instance(client: Client) -> async_nats::jetstream::Context {
    async_nats::jetstream::new(client)
}
