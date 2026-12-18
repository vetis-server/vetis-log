use crate::{DEFAULT_LOG_LEVEL, appender::LogFormat};
use serde::{Deserialize, Serialize};
use vetis::{Str, log::LogConfig};

/// Builder for creating `StdoutLogConfig` instances.
pub struct StdoutLogConfigBuilder {
    log_level: Str,
    format: LogFormat,
}

impl StdoutLogConfigBuilder {
    /// Allow set the log level.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Allow set the log format.
    pub fn format(mut self, format: LogFormat) -> Self {
        self.format = format;
        self
    }

    /// Build StdoutLogConfig instance
    pub fn build(self) -> StdoutLogConfig {
        StdoutLogConfig {
            log_level: self.log_level,
            format: self.format,
        }
    }
}

/// Configuration for stdout logging.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct StdoutLogConfig {
    pub(crate) log_level: Str,
    format: LogFormat,
}

impl Default for StdoutLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
            format: LogFormat::Json,
        }
    }
}

#[typetag::serde(name = "stdout")]
impl LogConfig for StdoutLogConfig {
    fn log_level(&mut self, log_level: &str) {
        self.log_level = log_level.into();
    }

    fn boxed_clone(&self) -> Box<dyn LogConfig> {
        Box::new(self.clone())
    }
}

impl StdoutLogConfig {
    /// Allow create a new `StdoutLogConfigBuilder` with default settings.
    pub fn builder() -> StdoutLogConfigBuilder {
        StdoutLogConfigBuilder {
            log_level: DEFAULT_LOG_LEVEL.into(),
            format: LogFormat::Json,
        }
    }

    /// Returns log level
    pub fn log_level(&self) -> &Str {
        &self.log_level
    }

    /// Returns log format
    pub fn format(&self) -> &LogFormat {
        &self.format
    }
}
