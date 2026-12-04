use crate::error::{Error, Result};
use async_nats::jetstream::consumer::PullConsumer;
use async_nats::jetstream::stream::{self, Source, Stream};
use async_nats::jetstream::{Context, Message, consumer};
use futures::{StreamExt, TryStreamExt};
use std::time::Duration;

/// Henter eller oppretter en durable pull consumer i `stream_name`.
///
/// # Errors
/// [`Error::StreamError`] når strømmen ikke kan hentes,
/// [`Error::ConsumerError`] når consumeren ikke kan opprettes.
pub async fn get_or_create_durable_consumer(
    context: &Context,
    stream_name: &str,
    filter_subject: String,
    name: &str,
    durable_name: &str,
) -> Result<PullConsumer> {
    let consumer: PullConsumer = context
        .get_stream(stream_name)
        .await?
        .get_or_create_consumer(
            name,
            consumer::pull::Config {
                durable_name: Some(durable_name.to_string()),
                deliver_policy: consumer::DeliverPolicy::All,
                filter_subject,
                ..Default::default()
            },
        )
        .await?;
    Ok(consumer)
}

/// Oppretter streamen `stream_name` hvis den mangler, og en pull consumer i den.
///
/// # Errors
/// [`Error::StreamError`] når streamen ikke kan hentes eller opprettes,
/// [`Error::ConsumerError`] når consumeren ikke kan opprettes.
pub async fn get_or_create_stream_and_consumer(
    context: &Context,
    stream_name: &str,
    subjects: Vec<String>,
    durable_name: &str,
    num_replicas: usize,
    consumer_subject: &str,
) -> Result<PullConsumer> {
    let consumer: PullConsumer = context
        .get_or_create_stream(stream::Config {
            name: stream_name.to_string(),
            subjects,
            num_replicas,
            ..Default::default()
        })
        .await?
        .get_or_create_consumer(
            "pull",
            consumer::pull::Config {
                durable_name: Some(durable_name.to_string()),
                ack_policy: consumer::AckPolicy::Explicit,
                filter_subject: consumer_subject.to_string(),
                ..Default::default()
            },
        )
        .await?;
    Ok(consumer)
}

/// Henter eller oppretter en WorkQueue-stream.
///
/// # Errors
/// [`Error::StreamError`] når streamen ikke kan hentes eller opprettes.
pub async fn get_or_create_workque_stream(
    context: &Context,
    stream_name: &str,
    subjects: Vec<String>,
    num_replicas: usize,
) -> Result<Stream> {
    let stream = context
        .get_or_create_stream(stream::Config {
            name: stream_name.to_string(),
            subjects,
            num_replicas,
            retention: stream::RetentionPolicy::WorkQueue,
            discard: stream::DiscardPolicy::New,
            max_messages: 10000,
            ..Default::default()
        })
        .await?;
    Ok(stream)
}

/// Oppretter en ephemeral pull consumer med `LastPerSubject`-policy.
///
/// # Errors
/// [`Error::StreamError`] når strømmen ikke kan hentes,
/// [`Error::ConsumerError`] når consumeren ikke kan opprettes.
pub async fn create_ephemeral_consumer_last_per_subject(
    context: &Context,
    stream_name: &str,
    filter_subject: String,
) -> Result<PullConsumer> {
    let consumer: PullConsumer = context
        .get_stream(stream_name)
        .await?
        .get_or_create_consumer(
            "bm_api_ephemeral_consumer_last",
            consumer::pull::Config {
                deliver_policy: consumer::DeliverPolicy::LastPerSubject,
                filter_subject,
                ..Default::default()
            },
        )
        .await?;
    Ok(consumer)
}

/// Oppretter en ephemeral pull consumer med `All`-policy.
///
/// # Errors
/// [`Error::StreamError`] når strømmen ikke kan hentes,
/// [`Error::ConsumerError`] når consumeren ikke kan opprettes.
pub async fn create_ephemeral_consumer_all_per_subject(
    context: &Context,
    stream_name: &str,
    filter_subject: String,
) -> Result<PullConsumer> {
    let consumer: PullConsumer = context
        .get_stream(stream_name)
        .await?
        .get_or_create_consumer(
            "bm_api_ephemeral_consumer_all",
            consumer::pull::Config {
                deliver_policy: consumer::DeliverPolicy::All,
                filter_subject,
                ..Default::default()
            },
        )
        .await?;
    Ok(consumer)
}

/// Henter eller oppretter `bekymringsmeldinger_all` med de fire sourcene.
///
/// # Errors
/// [`Error::StreamError`] når streamen ikke kan hentes eller opprettes.
pub async fn get_or_create_bm_sourced_stream(context: &Context) -> Result<Stream> {
    let stream = context
        .get_or_create_stream(stream::Config {
            name: "bekymringsmeldinger_all".to_string(),
            num_replicas: 3,
            subjects: vec![],
            // Configure sources
            sources: vec![
                Source {
                    name: "bekymringsmeldinger_rodtkjott".to_string(),
                    filter_subject: Some("bekymringsmeldinger.rodtkjott.v1.>".to_string()),
                    ..Default::default()
                },
                Source {
                    name: "bekymringsmeldinger_publikum".to_string(),
                    filter_subject: Some("bekymringsmeldinger.publikum.v1.>".to_string()),
                    ..Default::default()
                },
                Source {
                    name: "bekymringsmeldinger_rodtkjott".to_string(),
                    filter_subject: Some("bekymringsmeldinger.rodtkjott.v2.>".to_string()),
                    ..Default::default()
                },
                Source {
                    name: "bekymringsmeldinger_hvittkjott".to_string(),
                    filter_subject: Some("bekymringsmeldinger.hvittkjott.v1.>".to_string()),
                    ..Default::default()
                },
            ]
            .into(),
            ..Default::default()
        })
        .await?;
    Ok(stream)
}

/// Slår opp en eksisterende consumer by navn i en stream.
///
/// # Errors
/// [`Error::ConsumerError`] når consumeren ikke finnes eller ikke kan hentes.
pub async fn get_consumer_from_stream(
    jetstream: &Context,
    consumer_name: &str,
    stream_name: &str,
) -> Result<PullConsumer> {
    let consumer: PullConsumer = jetstream
        .get_consumer_from_stream(consumer_name, stream_name)
        .await?;
    Ok(consumer)
}

/// Oppretter streamen hvis den mangler.
///
/// # Errors
/// [`Error::StreamError`] når streamen ikke kan hentes eller opprettes.
pub async fn get_or_create_stream(
    context: &Context,
    stream_name: &str,
    subjects: Vec<String>,
    num_replicas: usize,
) -> Result<()> {
    context
        .get_or_create_stream(stream::Config {
            name: stream_name.to_string(),
            subjects,
            num_replicas,
            ..Default::default()
        })
        .await?;
    Ok(())
}

/// Oppretter en stream med `Limits`-retention og valgfri `max_age` (default 60 dager).
///
/// # Errors
/// [`Error::StreamError`] når streamen ikke kan hentes eller opprettes.
pub async fn get_or_create_stream_timed_discard(
    context: &Context,
    stream_name: &str,
    subjects: Vec<String>,
    num_replicas: usize,
    max_age: Option<Duration>,
) -> Result<Stream> {
    // 60 days in seconds = 60 * 24 * 3600 = 5_184_000
    let max_age_60_days = Duration::from_secs(5_184_000);

    let stream = context
        .get_or_create_stream(stream::Config {
            name: stream_name.to_string(),
            subjects,
            num_replicas,
            retention: stream::RetentionPolicy::Limits,
            discard: stream::DiscardPolicy::Old,
            max_messages: 10_000,
            max_age: max_age.unwrap_or(max_age_60_days),
            ..Default::default()
        })
        .await?;

    Ok(stream)
}

/// Henter eller oppretter en durable consumer med `max_deliver` og backoff.
///
/// # Errors
/// [`Error::StreamError`] når strømmen ikke kan hentes,
/// [`Error::ConsumerError`] når consumeren ikke kan opprettes.
pub async fn get_or_create_durable_max_deliveries_consumer(
    context: &Context,
    stream_name: &str,
    subject: String,
    durable_name: &str,
    ack_wait: Option<Duration>,
    max_deliver: Option<i64>,
    backoff: Option<Vec<Duration>>,
) -> Result<PullConsumer> {
    let consumer: PullConsumer = context
        .get_stream(stream_name)
        .await?
        .get_or_create_consumer(
            "pull",
            consumer::pull::Config {
                durable_name: Some(durable_name.to_string()),
                ack_policy: consumer::AckPolicy::Explicit,
                ack_wait: ack_wait.unwrap_or(Duration::from_secs(30)),
                max_deliver: max_deliver.unwrap_or(4),
                backoff: backoff.unwrap_or(vec![
                    Duration::from_secs(120),
                    Duration::from_secs(240),
                    Duration::from_secs(3 * 60 * 60), // 3 timer i sekunder
                ]),
                filter_subject: subject,
                ..Default::default()
            },
        )
        .await?;
    Ok(consumer)
}

/// Henter alle meldinger på `subject` fra `bekymringsmeldinger_all`.
///
/// # Errors
/// [`Error::StreamError`] når consumer-søk (via `create_ephemeral_consumer_all_per_subject`)
/// eller `fetch()` feiler,
/// [`Error::ConsumerError`] når den ephemeral consumeren ikke kan opprettes.
///
/// Feil på individuelle batch-meldinger i den indre `try_next`-løkka svelges.
pub async fn get_all_messages_from_subject(
    jetstream: &Context,
    subject: String,
) -> Result<Vec<Message>> {
    let mut all_messages = Vec::new();
    let consumer =
        create_ephemeral_consumer_all_per_subject(jetstream, "bekymringsmeldinger_all", subject)
            .await?;

    loop {
        let mut messages = consumer
            .fetch()
            .max_messages(100)
            .messages()
            .await
            .map_err(|err| Error::StreamError(err.to_string()))?;

        let mut found_messages = false;

        while let Ok(Some(message)) = messages.try_next().await {
            found_messages = true;
            all_messages.push(message);
        }

        if !found_messages {
            break;
        }
    }
    Ok(all_messages)
}

/// Henter alle meldinger på `subject` fra en gitt stream.
///
/// # Errors
/// [`Error::StreamError`] når consumer-søk (via `create_ephemeral_consumer_all_per_subject`)
/// eller `fetch()` feiler,
/// [`Error::ConsumerError`] når den ephemeral consumeren ikke kan opprettes.
///
/// Feil på individuelle batch-meldinger i den indre `try_next`-løkka svelges.
pub async fn get_all_messages_from_subject_and_stream(
    jetstream: &Context,
    subject: String,
    stream: &str,
) -> Result<Vec<Message>> {
    let mut all_messages = Vec::new();
    let consumer = create_ephemeral_consumer_all_per_subject(jetstream, stream, subject).await?;

    loop {
        let mut messages = consumer
            .fetch()
            .max_messages(100)
            .messages()
            .await
            .map_err(|err| Error::StreamError(err.to_string()))?;

        let mut found_messages = false;

        while let Ok(Some(message)) = messages.try_next().await {
            found_messages = true;
            all_messages.push(message);
        }

        if !found_messages {
            break;
        }
    }
    Ok(all_messages)
}

/// Henter siste melding på `subject`, eller [`Error::NotFoundError`] når ingen finnes.
///
/// # Errors
/// [`Error::StreamError`] når consumer-søk eller `fetch()` feiler,
/// [`Error::ConsumerError`] når den ephemeral consumeren ikke kan opprettes,
/// [`Error::FetchError`] når batch-lesing av meldingen feiler,
/// [`Error::NotFoundError`] når ingen melding finnes.
pub async fn get_last_message_from_subject(
    jetstream: &Context,
    subject: String,
) -> Result<Message> {
    let consumer =
        create_ephemeral_consumer_last_per_subject(jetstream, "bekymringsmeldinger_all", subject)
            .await?;

    let mut messages = consumer
        .fetch()
        .max_messages(1)
        .messages()
        .await
        .map_err(|err| Error::StreamError(err.to_string()))?;

    if let Ok(Some(message)) = messages
        .try_next()
        .await
        .map_err(|err| Error::FetchError(err.to_string()))
    {
        Ok(message)
    } else {
        Err(Error::NotFoundError("No message found".to_string()))
    }
}

/// Henter alle meldinger på `subject` fra `bekymringsmeldinger_all`.
///
/// # Errors
/// [`Error::StreamError`] når consumer-søk (via `create_ephemeral_consumer_all_per_subject`)
/// eller `fetch()` feiler,
/// [`Error::ConsumerError`] når den ephemeral consumeren ikke kan opprettes.
///
/// Feil på individuelle batch-meldinger i den indre `try_next`-løkka svelges.
pub async fn get_all_messages_from_bm_stream_subject(
    jetstream: &Context,
    subject: String,
) -> Result<Vec<Message>> {
    let mut all_messages = Vec::new();
    let consumer =
        create_ephemeral_consumer_all_per_subject(jetstream, "bekymringsmeldinger_all", subject)
            .await?;

    loop {
        let mut messages = consumer
            .fetch()
            .max_messages(100)
            .messages()
            .await
            .map_err(|err| Error::StreamError(err.to_string()))?
            .take(100);

        let mut found_messages = false;

        while let Ok(Some(message)) = messages.try_next().await {
            found_messages = true;
            all_messages.push(message);
        }

        if !found_messages {
            break;
        }
    }
    Ok(all_messages)
}

/// Oppretter et KV-bucket.
///
/// # Errors
/// [`Error::ConfigError`] når bucketet ikke kan opprettes.
pub async fn create_kv_bucket(
    jetstream: &Context,
    bucket_name: String,
    description: String,
) -> Result<()> {
    jetstream
        .create_key_value(async_nats::jetstream::kv::Config {
            bucket: bucket_name,
            history: 1,
            num_replicas: 3,
            description,
            ..Default::default()
        })
        .await?;
    Ok(())
}
