use crate::providers::tracing::sink::LogSink;
use dashmap::DashMap;
use std::fmt::Write as FmtWrite;
use std::io::Write;
use tracing::{Event, Subscriber, level_filters::LevelFilter, span};
use tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};

/// Configuração completa de logging para um hostname específico
pub(crate) struct HostLogConfig {
    pub level: LevelFilter,
    pub sinks: Vec<LogSink>, // Permite 1 ou N appenders simultâneos para o mesmo host
}

// Estrutura armazenada dentro das extensions de cada Span
pub(crate) struct HostTag(String);

// Visitor para extrair o campo "host" do span
pub(crate) struct HostVisitor {
    host: Option<String>,
}

impl tracing::field::Visit for HostVisitor {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "host" {
            self.host = Some(value.to_string());
        }
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "host" {
            self.host = Some(
                format!("{:?}", value)
                    .trim_matches('"')
                    .to_string(),
            );
        }
    }
}

pub(crate) struct HostRoutingLayer {
    server_config: HostLogConfig,
    hosts: DashMap<String, HostLogConfig>,
}

impl HostRoutingLayer {
    pub fn new(server_config: HostLogConfig) -> Self {
        Self { hosts: DashMap::new(), server_config }
    }

    pub fn configure_host(&self, host: impl Into<String>, config: HostLogConfig) {
        self.hosts
            .insert(host.into(), config);
    }

    #[allow(unused)]
    pub fn remove_host(&self, host: &str) {
        self.hosts
            .remove(host);
    }
}

impl<S> Layer<S> for HostRoutingLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, S>) {
        let mut visitor = HostVisitor { host: None };
        attrs.record(&mut visitor);

        if let Some(host) = visitor.host {
            if let Some(span) = ctx.span(id) {
                span.extensions_mut()
                    .insert(HostTag(host));
            }
        }
    }

    fn on_record(&self, id: &span::Id, values: &span::Record<'_>, ctx: Context<'_, S>) {
        let mut visitor = HostVisitor { host: None };
        values.record(&mut visitor);

        if let Some(host) = visitor.host {
            if let Some(span) = ctx.span(id) {
                span.extensions_mut()
                    .insert(HostTag(host));
            }
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let host = ctx
            .event_scope(event)
            .and_then(|scope| {
                scope
                    .from_root()
                    .find_map(|span| {
                        span.extensions()
                            .get::<HostTag>()
                            .map(|tag| tag.0.clone())
                    })
            });

        let target_host = host
            .as_deref()
            .unwrap_or("server");
        let meta = event.metadata();

        let host_entry = host
            .as_deref()
            .and_then(|h| self.hosts.get(h));

        let active_config: &HostLogConfig = match &host_entry {
            Some(entry) => entry.value(),
            None => &self.server_config,
        };

        if LevelFilter::from_level(*meta.level()) > active_config.level {
            return;
        }

        let mut msg = String::new();
        let _ = write!(&mut msg, "[{}] [{}] ", target_host, meta.level());
        let mut msg_visitor = MessageVisitor(&mut msg);
        event.record(&mut msg_visitor);
        msg.push('\n');

        let bytes = msg.as_bytes();

        for sink in &active_config.sinks {
            let mut writer = sink.writer.clone();
            let _ = writer.write_all(bytes);
        }
    }
}

pub(crate) struct MessageVisitor<'a>(&'a mut String);

impl<'a> tracing::field::Visit for MessageVisitor<'a> {
    fn record_debug(&mut self, _field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        let _ = write!(self.0, "{:?} ", value);
    }
}
