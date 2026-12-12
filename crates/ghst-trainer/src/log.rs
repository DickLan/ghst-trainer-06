//! The trainer's one log file, `ghst-trainer.log` beside the DLL: what was found in the title, what is
//! missing, what was done. Started anew on every run; nothing is written before [`init`].

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Log {
    path: PathBuf,
    start: Instant,
}

static LOG: OnceLock<Log> = OnceLock::new();
/// Lines are written whole, one thread at a time.
static WRITE: Mutex<()> = Mutex::new(());

/// The log's name, beside the DLL.
pub const FILE_NAME: &str = "ghst-trainer.log";

/// Starts the log at `path` (once; a later call changes nothing), emptying what an earlier run left.
pub fn init(path: &Path) {
    if LOG
        .set(Log {
            path: path.to_owned(),
            start: Instant::now(),
        })
        .is_ok()
    {
        let _ = std::fs::write(path, b"");
    }
}

/// The log file, once [`init`] ran.
pub fn path() -> Option<&'static Path> {
    LOG.get().map(|log| log.path.as_path())
}

/// One line, with the seconds since [`init`].
pub fn line(text: &str) {
    let Some(log) = LOG.get() else { return };
    let _one = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log.path)
    {
        let _ = writeln!(file, "{}", stamped(log.start.elapsed().as_secs_f64(), text));
    }
}

fn stamped(seconds: f64, text: &str) -> String {
    format!("[{seconds:9.3}] {text}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_go_to_the_file_with_the_time_since_the_start() {
        assert_eq!(stamped(1.5, "hello"), "[    1.500] hello");
        let dir =
            std::env::temp_dir().join(format!("ghst-trainer-log-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE_NAME);
        std::fs::write(&file, "an earlier run\n").unwrap();
        init(&file);
        line("one");
        line("two");
        let text = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        assert!(lines[0].ends_with("] one") && lines[1].ends_with("] two"));
        assert_eq!(path(), Some(file.as_path()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
