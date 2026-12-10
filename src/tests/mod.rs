use crate::appender::{
    file::{FileLogConfig, RollStrategy},
    stderr::StderrLogConfig,
    stdout::StdoutLogConfig,
};

#[test]
fn stdout_builder_keeps_log_level() {
    let config = StdoutLogConfig::builder()
        .log_level("DEBUG")
        .build();

    assert_eq!(config.log_level, "DEBUG");
}

#[test]
fn stderr_builder_keeps_log_level() {
    let config: StderrLogConfig = StderrLogConfig::builder()
        .log_level("WARN")
        .build();

    assert_eq!(config.log_level, "WARN");
}

#[test]
fn file_builder_keeps_values() {
    let config = FileLogConfig::builder()
        .log_level("TRACE")
        .log_path("/tmp/vetis.log")
        .roll_strategy(RollStrategy::Daily)
        .build();

    assert_eq!(config.log_level(), "TRACE");
    assert_eq!(config.log_path(), &std::path::PathBuf::from("/tmp/vetis.log"));
    assert_eq!(config.roll_strategy(), &RollStrategy::Daily);
}
