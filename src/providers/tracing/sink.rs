use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use std::io::{self, Write};
use tracing::Subscriber;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{Layer, fmt, registry::LookupSpan};

use crate::appender::LogFormat;

pub enum LogSink<S> {
    Fmt {
        layer: Box<dyn Layer<S> + Send + Sync>,
        _guard: WorkerGuard,
    },
    OpenTelemetry {
        bridge: Box<dyn Layer<S> + Send + Sync>,
        provider: SdkLoggerProvider,
    },
}

impl<S> LogSink<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    /// Creates a formatted writer sink (Compact, Pretty, or Json)
    pub fn writer<W>(writer: W, format: LogFormat) -> Self
    where
        W: Write + Send + 'static,
    {
        let (non_blocking, guard) = tracing_appender::non_blocking(writer);

        let layer: Box<dyn Layer<S> + Send + Sync> = match format {
            LogFormat::Compact => Box::new(
                fmt::layer()
                    .compact()
                    .with_ansi(false)
                    .with_writer(non_blocking),
            ),
            LogFormat::Pretty => Box::new(
                fmt::layer()
                    .pretty()
                    .with_ansi(false)
                    .with_writer(non_blocking),
            ),
            LogFormat::Json => Box::new(
                fmt::layer()
                    .json()
                    .flatten_event(true) // Flattens event fields to the root JSON object
                    .with_current_span(true) // Includes active span fields (like `host`)
                    .with_writer(non_blocking),
            ),
        };

        Self::Fmt {
            layer,
            _guard: guard,
        }
    }

    pub fn rolling_file(dir: &str, filename: &str, rotation: Rotation, format: LogFormat) -> Self {
        Self::writer(RollingFileAppender::new(rotation, dir, filename), format)
    }

    pub fn stdout(format: LogFormat) -> Self {
        Self::stdwriter(format, io::stdout())
    }

    pub fn stderr(format: LogFormat) -> Self {
        Self::stdwriter(format, io::stderr())
    }

    fn stdwriter<W>(format: LogFormat, writter: W) -> Self
    where
        W: Write + Send + 'static,
    {
        let (non_blocking, guard) = tracing_appender::non_blocking(writter);

        let layer: Box<dyn Layer<S> + Send + Sync> = match format {
            LogFormat::Compact => Box::new(fmt::layer().compact().with_writer(non_blocking)),
            LogFormat::Pretty => Box::new(fmt::layer().pretty().with_writer(non_blocking)),
            LogFormat::Json => Box::new(
                fmt::layer()
                    .json()
                    .flatten_event(true)
                    .with_current_span(true)
                    .with_writer(non_blocking),
            ),
        };

        Self::Fmt {
            layer,
            _guard: guard,
        }
    }

    pub fn opentelemetry(provider: SdkLoggerProvider) -> Self {
        let bridge = OpenTelemetryTracingBridge::new(&provider);
        Self::OpenTelemetry {
            bridge: Box::new(bridge),
            provider,
        }
    }

    /// Helper to forward `on_event` to the underlying layer
    pub fn on_event(
        &self,
        event: &tracing::Event<'_>,
        ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        match self {
            LogSink::Fmt { layer, .. } => layer.on_event(event, ctx),
            LogSink::OpenTelemetry { bridge, .. } => bridge.on_event(event, ctx),
        }
    }
}
