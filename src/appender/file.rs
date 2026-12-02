use crate::DEFAULT_LOG_LEVEL;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vetis::{Str, log::LogConfig};

/// Builder for creating `FileLogConfig` instances.
pub struct FileLogConfigBuilder {
    pub(crate) log_level: Str,
    log_path: PathBuf,
    roll_strategy: Str,
    size: usize,
}

impl FileLogConfigBuilder {
    /// Allow set the log level.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Allow set log path.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn log_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.log_path = path.into();
        self
    }

    /// Allow set roll strategy.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn roll_strategy(mut self, strategy: &str) -> Self {
        self.roll_strategy = strategy.into();
        self
    }

    /// Allow set the lo size for size based roll strategy.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn size(mut self, size: usize) -> Self {
        self.size = size;
        self
    }

    /// Build SysLogConfig instance
    pub fn build(self) -> FileLogConfig {
        FileLogConfig {
            log_level: self.log_level,
            log_path: self.log_path,
            roll_strategy: self.roll_strategy,
            size: self.size,
        }
    }
}

/// Configuration for file logging.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct FileLogConfig {
    log_level: Str,
    log_path: PathBuf,
    roll_strategy: Str,
    size: usize,
}

impl Default for FileLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
            log_path: ".".into(),
            roll_strategy: "daily".into(),
            size: 0,
        }
    }
}

#[typetag::serde(name = "file")]
impl LogConfig for FileLogConfig {
    fn log_level(&mut self, log_level: &str) {
        self.log_level = log_level.into();
    }

    fn boxed_clone(&self) -> Box<dyn LogConfig> {
        Box::new(self.clone())
    }
}

impl FileLogConfig {
    /// Allow create a new `FileLogConfig` with default settings.
    ///
    /// # Returns
    ///
    /// * `SysLogConfig` - The builder.
    pub fn builder() -> FileLogConfigBuilder {
        FileLogConfigBuilder {
            log_level: DEFAULT_LOG_LEVEL.into(),
            log_path: ".".into(),
            roll_strategy: "daily".into(),
            size: 0,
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

    /// Allow get log path
    ///
    /// # Returns
    ///
    /// * `&PathBuf` - Log path
    pub fn log_path(&self) -> &PathBuf {
        &self.log_path
    }

    /// Allow get log roll stragegy
    ///
    /// # Returns
    ///
    /// * `&Str` - Roll strategy (eg. daily, weekly, etc...)
    pub fn roll_strategy(&self) -> &Str {
        &self.roll_strategy
    }

    /// Allow get log size
    ///
    /// # Returns
    ///
    /// * `usize` - Log size
    pub fn size(&self) -> usize {
        self.size
    }
}
