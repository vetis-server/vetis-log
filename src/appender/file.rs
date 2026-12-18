use crate::{DEFAULT_LOG_LEVEL, appender::LogFormat};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vetis::{Str, log::LogConfig};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
/// File roll strategies.
pub enum RollStrategy {
    /// Per minute
    Minutely,
    /// Per hour
    Hourly,
    /// Per day
    Daily,
    /// Per week
    Weekly,
    /// Never roll
    Never,
}

/// Builder for creating `FileLogConfig` instances.
pub struct FileLogConfigBuilder {
    pub(crate) log_level: Str,
    format: LogFormat,
    path: PathBuf,
    roll_strategy: RollStrategy,
    size: usize,
}

impl FileLogConfigBuilder {
    /// Allow set the log level.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Allow set log path.
    pub fn path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = path.into();
        self
    }

    /// Allow set roll strategy.
    pub fn roll_strategy(mut self, strategy: RollStrategy) -> Self {
        self.roll_strategy = strategy;
        self
    }

    /// Allow set the lo size for size based roll strategy.
    pub fn size(mut self, size: usize) -> Self {
        self.size = size;
        self
    }

    /// Build SysLogConfig instance
    pub fn build(self) -> FileLogConfig {
        FileLogConfig {
            log_level: self.log_level,
            format: self.format,
            path: self.path,
            roll_strategy: self.roll_strategy,
            size: self.size,
        }
    }
}

/// Configuration for file logging.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct FileLogConfig {
    log_level: Str,
    format: LogFormat,
    path: PathBuf,
    roll_strategy: RollStrategy,
    size: usize,
}

impl Default for FileLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
            format: LogFormat::Json,
            path: ".".into(),
            roll_strategy: RollStrategy::Daily,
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
    pub fn builder() -> FileLogConfigBuilder {
        FileLogConfigBuilder {
            log_level: DEFAULT_LOG_LEVEL.into(),
            format: LogFormat::Json,
            path: ".".into(),
            roll_strategy: RollStrategy::Daily,
            size: 0,
        }
    }

    /// Allow get log level
    pub fn log_level(&self) -> &Str {
        &self.log_level
    }

    /// Returns log format
    pub fn format(&self) -> &LogFormat {
        &self.format
    }

    /// Allow get log path
    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    /// Allow get log roll stragegy
    pub fn roll_strategy(&self) -> &RollStrategy {
        &self.roll_strategy
    }

    /// Allow get log size
    pub fn size(&self) -> usize {
        self.size
    }
}
