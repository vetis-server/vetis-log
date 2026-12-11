use serde::{Deserialize, Serialize};
use vetis::{Str, log::LogConfig};

use crate::DEFAULT_LOG_LEVEL;

/// Builder for creating `StdoutLogConfig` instances.
pub struct StdoutLogConfigBuilder {
    log_level: Str,
}

impl StdoutLogConfigBuilder {
    /// Allow set the log level.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Build StdoutLogConfig instance
    pub fn build(self) -> StdoutLogConfig {
        StdoutLogConfig {
            log_level: self.log_level,
        }
    }
}

/// Configuration for stdout logging.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct StdoutLogConfig {
    pub(crate) log_level: Str,
}

impl Default for StdoutLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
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
    ///
    /// # Returns
    ///
    /// * `StdoutLogConfigBuilder` - The builder.
    pub fn builder() -> StdoutLogConfigBuilder {
        StdoutLogConfigBuilder {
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
