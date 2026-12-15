//! Ніч 7: читання логів персоналу без паніки.
//! Кожен битий чи відсутній файл — це `Err`, а не аварійне завершення.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};

#[derive(Debug)]
pub enum ReadLogError {
    NotFound(String),
    PermissionDenied,
    Corrupted { offset: usize },
    Io(String),
}

impl std::fmt::Display for ReadLogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadLogError::NotFound(path) => write!(f, "NOT_FOUND {path}"),
            ReadLogError::PermissionDenied => write!(f, "PERMISSION_DENIED"),
            ReadLogError::Corrupted { offset } => write!(f, "CORRUPTED offset={offset}"),
            ReadLogError::Io(msg) => write!(f, "IO {msg}"),
        }
    }
}

/// Перетворює `io::Error` у нашу помилку. Шлях передаємо окремо,
/// бо сам `io::Error` його не зберігає — саме тому тут не `impl From`.
fn classify_io_error(path: &str, err: io::Error) -> ReadLogError {
    match err.kind() {
        ErrorKind::NotFound => ReadLogError::NotFound(path.to_string()),
        ErrorKind::PermissionDenied => ReadLogError::PermissionDenied,
        _ => ReadLogError::Io(err.to_string()),
    }
}

/// Рівень 2: та сама поведінка, що й у minefield, але через `?`.
pub fn read_log(path: &str) -> Result<String, ReadLogError> {
    let bytes = fs::read(path).map_err(|e| classify_io_error(path, e))?;
    let text = String::from_utf8(bytes).map_err(|e| ReadLogError::Corrupted {
        offset: e.utf8_error().valid_up_to(),
    })?;
    Ok(text)
}

/// Рівень 3: при помилці дописує рядок у журнал інцидентів і повертає той самий `Err`.
/// Якщо сам журнал записати не вдалося — це не зупиняє обробку.
pub fn read_log_logged(path: &str, log_path: &str) -> Result<String, ReadLogError> {
    let result = read_log(path);
    if let Err(err) = &result {
        let _ = append_incident(log_path, path, err);
    }
    result
}

fn append_incident(log_path: &str, path: &str, err: &ReadLogError) -> io::Result<()> {
    let mut log = OpenOptions::new().create(true).append(true).open(log_path)?;
    writeln!(log, "[INCIDENT] {path}: {err}")?;
    Ok(())
}

/// Проходить увесь список і повертає кількість успішно прочитаних файлів.
pub fn process_all(paths: &[&str], log_path: &str) -> usize {
    let mut ok = 0;
    for path in paths {
        if read_log_logged(path, log_path).is_ok() {
            ok += 1;
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        format!("{}/fixtures/{}", env!("CARGO_MANIFEST_DIR"), name)
    }

    /// Битий файл генеруємо під час тесту: невалідні байти UTF-8 після 8 нормальних.
    fn corrupted(tag: &str) -> String {
        let path = std::env::temp_dir().join(format!("sidkit_corrupted_{tag}.bin"));
        fs::write(&path, b"ok-line\n\xff\xfe\x00bad").unwrap();
        path.to_string_lossy().to_string()
    }

    #[test]
    fn reads_clean_file_ok() {
        assert!(matches!(read_log(&fixture("clean_log.txt")), Ok(_)));
    }

    #[test]
    fn missing_file_returns_not_found() {
        assert!(matches!(
            read_log(&fixture("missing_log.txt")),
            Err(ReadLogError::NotFound(_))
        ));
    }

    #[test]
    fn corrupted_file_returns_corrupted() {
        assert!(matches!(
            read_log(&corrupted("single")),
            Err(ReadLogError::Corrupted { offset: 8 })
        ));
    }

    #[test]
    fn process_all_logs_every_failure_and_reaches_end() {
        let log = std::env::temp_dir().join("sidkit_incidents_test.log");
        let _ = fs::remove_file(&log);
        let log = log.to_string_lossy().to_string();

        let clean = fixture("clean_log.txt");
        let missing = fixture("missing_log.txt");
        let bad = corrupted("batch");
        let paths = [clean.as_str(), missing.as_str(), bad.as_str(), clean.as_str()];

        assert_eq!(process_all(&paths, &log), 2);
        let text = fs::read_to_string(&log).unwrap();
        assert_eq!(text.lines().count(), 2);
    }
}
