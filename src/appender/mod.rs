pub(crate) mod file;
pub(crate) mod stderr;
pub(crate) mod stdout;
pub(crate) mod syslog;

pub use file::{FileLogConfig, FileLogConfigBuilder, RollStrategy};
use serde::{Deserialize, Serialize};
pub use stderr::{StderrLogConfig, StderrLogConfigBuilder};
pub use stdout::{StdoutLogConfig, StdoutLogConfigBuilder};
#[cfg(target_family = "unix")]
pub use syslog::{SysLogConfig, SysLogConfigBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
/// Log formats which are availble to Vetis
pub enum LogFormat {
    /// Show minimum information
    Compact,
    /// Humam readable format for easy debugging
    Pretty,
    /// NDJSON basef formatting
    Json,
}
