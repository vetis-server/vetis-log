use serde::{Deserialize, Serialize};
use vetis::{Str, log::LogConfig};

use crate::{DEFAULT_LOG_LEVEL, appender::LogFormat};

/// Builder for creating `StderrLogConfig` instances.
pub struct StderrLogConfigBuilder {
    log_level: Str,
    format: LogFormat,
}

impl StderrLogConfigBuilder {
    /// Allow set the log level.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Build StderrLogConfig instance
    pub fn build(self) -> StderrLogConfig {
        StderrLogConfig {
            log_level: self.log_level,
            format: self.format,
        }
    }
}

/// Configuration for stderr logging.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct StderrLogConfig {
    pub(crate) log_level: Str,
    format: LogFormat,
}

impl Default for StderrLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
            format: LogFormat::Json,
        }
    }
}

#[typetag::serde(name = "stderr")]
impl LogConfig for StderrLogConfig {
    fn log_level(&mut self, log_level: &str) {
        self.log_level = log_level.into();
    }

    fn boxed_clone(&self) -> Box<dyn LogConfig> {
        Box::new(self.clone())
    }
}

impl StderrLogConfig {
    /// Allow create a new `StderrLogConfigBuilder` with default settings.
    pub fn builder() -> StderrLogConfigBuilder {
        StderrLogConfigBuilder {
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
