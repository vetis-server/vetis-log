use crate::{
    appender::{FileLogConfig, LogFormat, RollStrategy, StderrLogConfig, StdoutLogConfig},
    providers::tracing::{
        layer::host::{HostLogConfig, HostRoutingLayer},
        sink::LogSink,
    },
};
use std::{any::Any, str::FromStr};
use tracing::level_filters::LevelFilter;
use tracing_appender::rolling::Rotation;
use tracing_subscriber::{Registry, layer::SubscriberExt, util::SubscriberInitExt};
use vetis::{ToCompactString, VetisResult, errors::VetisError, log::LogConfig};
use vetis_tokio::ServerConfig;

mod layer;
mod sink;

fn create_log_config(
    name: &str,
    log_config: &dyn LogConfig,
) -> VetisResult<HostLogConfig<Registry>> {
    let log_ref: &dyn Any = log_config;

    let mut level = LevelFilter::OFF;
    let mut sinks = Vec::new();
    if let Some(log_config) = log_ref.downcast_ref::<StdoutLogConfig>() {
        sinks.push(LogSink::stdout(*log_config.format()));
        level = LevelFilter::from_str(log_config.log_level())
            .map_err(|e| VetisError::log(e.to_compact_string()))?;
    }

    if let Some(log_config) = log_ref.downcast_ref::<StderrLogConfig>() {
        sinks.push(LogSink::stderr(*log_config.format()));
        level = LevelFilter::from_str(log_config.log_level())
            .map_err(|e| VetisError::log(e.to_compact_string()))?;
    }

    if let Some(log_config) = log_ref.downcast_ref::<FileLogConfig>() {
        let rotation = match log_config.roll_strategy() {
            RollStrategy::Minutely => Rotation::MINUTELY,
            RollStrategy::Hourly => Rotation::HOURLY,
            RollStrategy::Daily => Rotation::DAILY,
            RollStrategy::Weekly => Rotation::WEEKLY,
            RollStrategy::Never => Rotation::NEVER,
        };

        sinks.push(LogSink::rolling_file(
            &log_config.path().to_string_lossy(),
            &format!("{}.log", name),
            rotation,
            *log_config.format(),
        ));

        level = LevelFilter::from_str(log_config.log_level())
            .map_err(|e| VetisError::log(e.to_compact_string()))?;
    }

    Ok(HostLogConfig::<Registry> { level, sinks })
}

/// Initialize tracing provider
///
/// # Argiments
///
/// * `config` = A server configuration
pub fn init(config: &ServerConfig) -> VetisResult<()> {
    let server_config = if let Some(server_config) = config.log() {
        create_log_config("server", server_config)?
    } else {
        HostLogConfig {
            level: LevelFilter::ERROR,
            sinks: vec![LogSink::stdout(LogFormat::Json)],
        }
    };

    let host_layer = HostRoutingLayer::new(server_config);

    for host in config.hosts() {
        if let Some(log_config) = host.log() {
            let host_config = create_log_config(host.hostname(), log_config)?;
            host_layer.configure_host(host.hostname(), host_config);
        }
    }

    tracing_subscriber::registry() // or .pretty() or .json()
        .with(host_layer)
        .init();

    Ok(())
}
