use crate::DEFAULT_LOG_LEVEL;
use serde::{Deserialize, Serialize};
#[cfg(target_family = "unix")]
use vetis::Str;
use vetis::log::LogConfig;

#[cfg(target_family = "unix")]
/// Builder for creating `SysLogConfig` instances.
pub struct SysLogConfigBuilder {
    log_level: Str,
}

#[cfg(target_family = "unix")]
impl SysLogConfigBuilder {
    /// Allow set the log level.
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn log_level(mut self, level: &str) -> Self {
        self.log_level = level.into();
        self
    }

    /// Build SysLogConfig instance
    pub fn build(self) -> SysLogConfig {
        SysLogConfig {
            log_level: self.log_level,
            socket_path: "/var/log/syslog".into(),
        }
    }
}

#[cfg(target_family = "unix")]
#[derive(Clone, Serialize, Deserialize, Debug)]
/// Configuration for stderr logging.
pub struct SysLogConfig {
    log_level: Str,
    // TODO: Expand to beyond local syslog
    socket_path: Str,
}

#[cfg(target_family = "unix")]
impl Default for SysLogConfig {
    fn default() -> Self {
        Self {
            log_level: DEFAULT_LOG_LEVEL.into(),
            socket_path: "/var/log/syslog".into(),
        }
    }
}

#[cfg(target_family = "unix")]
#[typetag::serde(name = "syslog")]
impl LogConfig for SysLogConfig {
    fn log_level(&mut self, log_level: &str) {
        self.log_level = log_level.into();
    }

    fn boxed_clone(&self) -> Box<dyn LogConfig> {
        Box::new(self.clone())
    }
}

#[cfg(target_family = "unix")]
impl SysLogConfig {
    /// Allow create a new `SysLogConfig` with default settings.
    ///
    /// # Returns
    ///
    /// * `SysLogConfig` - The builder.
    pub fn builder() -> SysLogConfigBuilder {
        SysLogConfigBuilder {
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
