#![doc = include_str!("../README.md")]
#![deny(missing_docs)]
/// Appender module
pub mod appender;
/// Providers module
pub mod providers;
#[cfg(test)]
/// Unit tests for the logging configuration builders and filters.
pub mod tests;

const DEFAULT_LOG_LEVEL: &str = "INFO";
