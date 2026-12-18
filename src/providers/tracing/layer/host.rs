use crate::providers::tracing::sink::LogSink;
use dashmap::DashMap;
use std::sync::Arc;
use tracing::{Event, Subscriber, level_filters::LevelFilter, span};
use tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};

/// Configuração completa de logging para um hostname específico
pub(crate) struct HostLogConfig<S> {
    pub level: LevelFilter,
    pub sinks: Vec<LogSink<S>>, // Permite 1 ou N appenders simultâneos para o mesmo host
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
            self.host = Some(format!("{:?}", value).trim_matches('"').to_string());
        }
    }
}

struct Inner<S> {
    server_config: HostLogConfig<S>,
    hosts: DashMap<String, HostLogConfig<S>>,
}

pub struct HostRoutingLayer<S> {
    inner: Arc<Inner<S>>,
}

impl<S> Clone for HostRoutingLayer<S> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<S> HostRoutingLayer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    pub fn new(server_config: HostLogConfig<S>) -> Self {
        Self {
            inner: Arc::new(Inner {
                server_config,
                hosts: DashMap::new(),
            }),
        }
    }

    pub fn configure_host(&self, host: impl Into<String>, config: HostLogConfig<S>) {
        self.inner.hosts.insert(host.into(), config);
    }

    pub fn remove_host(&self, host: &str) {
        self.inner.hosts.remove(host);
    }
}

impl<S> Layer<S> for HostRoutingLayer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, S>) {
        let mut visitor = HostVisitor { host: None };
        attrs.record(&mut visitor);

        if let Some(host) = visitor.host {
            if let Some(span) = ctx.span(id) {
                span.extensions_mut().insert(HostTag(host));
            }
        }

        // Forward span lifecycle to server and host sinks so fmt::Layer (Json/Pretty)
        // can record span fields and names properly.
        for sink in &self.inner.server_config.sinks {
            if let LogSink::Fmt { layer, .. } = sink {
                layer.on_new_span(attrs, id, ctx.clone());
            }
        }
        for entry in self.inner.hosts.iter() {
            for sink in &entry.value().sinks {
                if let LogSink::Fmt { layer, .. } = sink {
                    layer.on_new_span(attrs, id, ctx.clone());
                }
            }
        }
    }

    fn on_record(&self, id: &span::Id, values: &span::Record<'_>, ctx: Context<'_, S>) {
        let mut visitor = HostVisitor { host: None };
        values.record(&mut visitor);

        if let Some(host) = visitor.host {
            if let Some(span) = ctx.span(id) {
                span.extensions_mut().insert(HostTag(host));
            }
        }

        for sink in &self.inner.server_config.sinks {
            if let LogSink::Fmt { layer, .. } = sink {
                layer.on_record(id, values, ctx.clone());
            }
        }
        for entry in self.inner.hosts.iter() {
            for sink in &entry.value().sinks {
                if let LogSink::Fmt { layer, .. } = sink {
                    layer.on_record(id, values, ctx.clone());
                }
            }
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let host = ctx.event_scope(event).and_then(|scope| {
            scope
                .from_root()
                .find_map(|span| span.extensions().get::<HostTag>().map(|tag| tag.0.clone()))
        });

        let meta = event.metadata();
        if meta.target().starts_with("opentelemetry") || meta.target().starts_with("tonic") {
            return;
        }

        let host_entry = host.as_deref().and_then(|h| self.inner.hosts.get(h));
        let active_config: &HostLogConfig<S> = match &host_entry {
            Some(entry) => entry.value(),
            None => &self.inner.server_config,
        };

        if LevelFilter::from_level(*meta.level()) > active_config.level {
            return;
        }

        for sink in &active_config.sinks {
            sink.on_event(event, ctx.clone());
        }
    }
}
