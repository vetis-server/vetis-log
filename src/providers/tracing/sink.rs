use std::io::{self, Write};
use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_appender::rolling::{RollingFileAppender, Rotation};

pub(crate) struct LogSink {
    pub(crate) writer: NonBlocking,
    _guard: WorkerGuard,
}

impl LogSink {
    pub fn new<W>(writer: W) -> Self
    where
        W: Write + Send + 'static,
    {
        let (non_blocking, guard) = tracing_appender::non_blocking(writer);
        Self {
            writer: non_blocking,
            _guard: guard,
        }
    }

    pub fn rolling_file(dir: &str, filename: &str, rotation: Rotation) -> Self {
        let appender = RollingFileAppender::new(rotation, dir, filename);
        Self::new(appender)
    }

    pub fn stdout() -> Self {
        Self::new(io::stdout())
    }

    pub fn stderr() -> Self {
        Self::new(io::stderr())
    }
}
