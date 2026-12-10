use std::{any::Any, str::FromStr};

use crate::{
    appender::{FileLogConfig, RollStrategy, StderrLogConfig, StdoutLogConfig},
    providers::tracing::{
        layer::host::{HostLogConfig, HostRoutingLayer},
        sink::LogSink,
    },
};
use tracing::level_filters::LevelFilter;
use tracing_appender::rolling::Rotation;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use vetis::{ToCompactString, VetisResult, errors::VetisError, log::LogConfig};
use vetis_tokio::ServerConfig;

mod layer;
mod sink;

fn create_log_config(name: &str, log_config: &dyn LogConfig) -> VetisResult<HostLogConfig> {
    let log_ref: &dyn Any = log_config;

    let mut level = LevelFilter::OFF;
    let mut sinks = Vec::new();
    if let Some(stdout) = log_ref.downcast_ref::<StdoutLogConfig>() {
        sinks.push(LogSink::stdout());
        level = LevelFilter::from_str(stdout.log_level())
            .map_err(|e| VetisError::log(e.to_compact_string()))?;
    }

    if let Some(stdout) = log_ref.downcast_ref::<StderrLogConfig>() {
        sinks.push(LogSink::stderr());
        level = LevelFilter::from_str(stdout.log_level())
            .map_err(|e| VetisError::log(e.to_compact_string()))?;
    }

    if let Some(file) = log_ref.downcast_ref::<FileLogConfig>() {
        let rotation = match file.roll_strategy() {
            RollStrategy::Minutely => Rotation::MINUTELY,
            RollStrategy::Hourly => Rotation::HOURLY,
            RollStrategy::Daily => Rotation::DAILY,
            RollStrategy::Weekly => Rotation::WEEKLY,
            RollStrategy::Never => Rotation::NEVER,
        };

        sinks.push(LogSink::rolling_file(
            &file
                .log_path()
                .to_string_lossy(),
            &format!("{}.log", name),
            rotation,
        ));

        level = LevelFilter::from_str(file.log_level())
            .map_err(|e| VetisError::log(e.to_compact_string()))?;
    }

    Ok(HostLogConfig { level, sinks })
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
        HostLogConfig { level: LevelFilter::ERROR, sinks: vec![LogSink::stdout()] }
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
