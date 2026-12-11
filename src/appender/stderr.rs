use serde::{Deserialize, Serialize};
use vetis::{Str, log::LogConfig};

use crate::DEFAULT_LOG_LEVEL;

/// Builder for creating `StderrLogConfig` instances.
pub struct StderrLogConfigBuilder {
    log_level: Str,
}

impl StderrLogConfigBuilder {
    /// Allow set the log level.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Build StderrLogConfig instance
    pub fn build(self) -> StderrLogConfig {
        StderrLogConfig {
            log_level: self.log_level,
        }
    }
}

/// Configuration for stderr logging.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct StderrLogConfig {
    pub(crate) log_level: Str,
}

impl Default for StderrLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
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
    ///
    /// # Returns
    ///
    /// * `StderrLogConfigBuilder` - The builder.
    pub fn builder() -> StderrLogConfigBuilder {
        StderrLogConfigBuilder {
            log_level: DEFAULT_LOG_LEVEL.into(),
        }
    }

    /// Allow get log level
    ///
    /// # Returns
    ///
    /// * `&Str` - Log level (eg. INFO, DEBUG, etc...)
    pub fn log_level(&self) -> &Str {
        &self.log_level
    }
}
