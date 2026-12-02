//! Session recording and history export.
//!
//! Recordings are streamed to disk as they happen, so their length does not
//! affect memory use. Only numeric sensor readings are written: no process
//! names, addresses or host names.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const FLUSH_INTERVAL: Duration = Duration::from_secs(5);
/// A forgotten recording stops here instead of filling the disk.
const MAX_BYTES: u64 = 200 * 1024 * 1024;

/// Columns that exist even if the first sample does not have them yet.
const CORE_COLUMNS: [&str; 19] = [
    "cpu.tempC",
    "cpu.loadPct",
    "cpu.clockGhz",
    "cpu.powerW",
    "gpu.tempC",
    "gpu.hotspotC",
    "gpu.memTempC",
    "gpu.loadPct",
    "gpu.coreClockMhz",
    "gpu.memClockMhz",
    "gpu.vramUsedGb",
    "gpu.powerW",
    "gpu.fanRpm",
    "memory.usedGb",
    "memory.usedPct",
    "storage.readBps",
    "storage.writeBps",
    "net.downBps",
    "net.upBps",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Csv,
    Json,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub active: bool,
    pub path: Option<String>,
    pub started_ms: Option<u64>,
    pub samples: u64,
    pub bytes: u64,
}

/// `2026-12-02T14:03:07.250Z`
fn iso8601(t_ms: u64) -> String {
    let seconds = t_ms / 1000;
    let (days, rest) = ((seconds / 86_400) as i64, seconds % 86_400);
    // Howard Hinnant's days-to-civil algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60,
        t_ms % 1000
    )
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or_default()
}

/// Creates a new file without ever overwriting an earlier one.
fn create(dir: &Path, stem: &str, format: Format) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(dir)?;
    let stamp = iso8601(now_ms())[..19].replace(':', "-");
    for attempt in 0..100 {
        let suffix = if attempt == 0 {
            String::new()
        } else {
            format!("-{attempt}")
        };
        let path = dir.join(format!(
            "thermion-{stem}-{stamp}Z{suffix}.{}",
            format.extension()
        ));
        match File::options().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free file name",
    ))
}

/// Three decimals: more than any sensor resolves, without float noise.
fn rounded(value: f32) -> f64 {
    (f64::from(value) * 1000.0).round() / 1000.0
}

/// Quotes a CSV field when it needs it.
fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

struct Writer {
    out: BufWriter<File>,
    format: Format,
    columns: Vec<String>,
    rows: u64,
    bytes: u64,
}

impl Writer {
    fn new(file: File, format: Format, columns: Vec<String>) -> io::Result<Self> {
        let mut writer = Self {
            out: BufWriter::new(file),
            format,
            columns,
            rows: 0,
            bytes: 0,
        };
        let header = match format {
            Format::Csv => {
                let columns: Vec<String> = writer.columns.iter().map(|c| csv_field(c)).collect();
                format!("time,{}\n", columns.join(","))
            }
            Format::Json => "[\n".to_string(),
        };
        writer.emit(&header)?;
        Ok(writer)
    }

    fn emit(&mut self, text: &str) -> io::Result<()> {
        self.out.write_all(text.as_bytes())?;
        self.bytes += text.len() as u64;
        Ok(())
    }

    /// `values` follows the column order.
    fn row(&mut self, t_ms: u64, values: &[Option<f32>]) -> io::Result<()> {
        let text = match self.format {
            Format::Csv => {
                let cells: Vec<String> = values
                    .iter()
                    .map(|v| v.map(|v| rounded(v).to_string()).unwrap_or_default())
                    .collect();
                format!("{},{}\n", iso8601(t_ms), cells.join(","))
            }
            Format::Json => {
                let mut object = serde_json::Map::new();
                object.insert("time".into(), iso8601(t_ms).into());
                for (column, value) in self.columns.iter().zip(values) {
                    object.insert(column.clone(), serde_json::json!(value.map(rounded)));
                }
                let separator = if self.rows == 0 { "" } else { ",\n" };
                format!("{separator}{}", serde_json::Value::Object(object))
            }
        };
        self.emit(&text)?;
        self.rows += 1;
        Ok(())
    }

    fn finish(&mut self) -> io::Result<()> {
        if self.format == Format::Json {
            self.emit("\n]\n")?;
        }
        self.out.flush()
    }
}

/// A live recording. Dropping it completes the file.
pub struct Recorder {
    writer: Writer,
    path: PathBuf,
    started_ms: u64,
    flushed_at: Instant,
}

impl Recorder {
    /// The columns are fixed now: the usual ones plus whatever `first` offers.
    pub fn start(dir: &Path, format: Format, first: &[(String, f32)]) -> io::Result<Self> {
        let mut columns: Vec<String> = CORE_COLUMNS.map(String::from).to_vec();
        for (key, _) in first {
            if !columns.contains(key) {
                columns.push(key.clone());
            }
        }
        let (path, file) = create(dir, "session", format)?;
        Ok(Self {
            writer: Writer::new(file, format, columns)?,
            path,
            started_ms: now_ms(),
            flushed_at: Instant::now(),
        })
    }

    /// Returns `false` once the size limit is reached and recording should end.
    pub fn record(&mut self, t_ms: u64, metrics: &[(String, f32)]) -> io::Result<bool> {
        let values: Vec<Option<f32>> = self
            .writer
            .columns
            .iter()
            .map(|column| metrics.iter().find(|(k, _)| k == column).map(|(_, v)| *v))
            .collect();
        self.writer.row(t_ms, &values)?;
        if self.flushed_at.elapsed() >= FLUSH_INTERVAL {
            self.writer.out.flush()?;
            self.flushed_at = Instant::now();
        }
        Ok(self.writer.bytes < MAX_BYTES)
    }

    pub fn status(&self) -> Status {
        Status {
            active: true,
            path: Some(self.path.display().to_string()),
            started_ms: Some(self.started_ms),
            samples: self.writer.rows,
            bytes: self.writer.bytes,
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        if let Err(error) = self.writer.finish() {
            eprintln!("thermion: could not finish the recording: {error}");
        }
    }
}

/// Writes the in-memory history (one row per second) and returns its path.
pub fn export(
    dir: &Path,
    format: Format,
    columns: Vec<String>,
    rows: &BTreeMap<u32, Vec<Option<f32>>>,
) -> io::Result<PathBuf> {
    let (path, file) = create(dir, "history", format)?;
    let mut writer = Writer::new(file, format, columns)?;
    for (second, values) in rows {
        writer.row(u64::from(*second) * 1000, values)?;
    }
    writer.finish()?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thermion-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn timestamps_are_civil_utc() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso8601(951_827_696_007), "2000-02-29T12:34:56.007Z");
    }

    #[test]
    fn csv_keeps_gaps_empty() {
        let dir = scratch("csv");
        let metrics = vec![("cpu.loadPct".to_string(), 12.340_36)];
        let mut recorder = Recorder::start(&dir, Format::Csv, &metrics).unwrap();
        assert!(recorder.record(0, &metrics).unwrap());
        let path = recorder.path.clone();
        drop(recorder);

        let text = fs::read_to_string(&path).unwrap();
        let mut lines = text.lines();
        let header: Vec<&str> = lines.next().unwrap().split(',').collect();
        let row: Vec<&str> = lines.next().unwrap().split(',').collect();
        assert_eq!(header.len(), row.len());
        let load = header.iter().position(|c| *c == "cpu.loadPct").unwrap();
        assert_eq!(row[load], "12.34");
        let temp = header.iter().position(|c| *c == "cpu.tempC").unwrap();
        assert_eq!(row[temp], "");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn json_is_complete_after_stopping_and_files_are_never_overwritten() {
        let dir = scratch("json");
        let metrics = vec![("cpu.loadPct".to_string(), 1.0)];
        let mut first = Recorder::start(&dir, Format::Json, &metrics).unwrap();
        let second = Recorder::start(&dir, Format::Json, &metrics).unwrap();
        assert_ne!(first.path, second.path);
        first.record(0, &metrics).unwrap();
        first.record(1000, &metrics).unwrap();
        let path = first.path.clone();
        drop(first);
        drop(second);

        let parsed: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(parsed.as_array().unwrap().len(), 2);
        assert_eq!(parsed[1]["cpu.loadPct"], 1.0);
        assert!(parsed[1]["cpu.tempC"].is_null());
        fs::remove_dir_all(dir).unwrap();
    }
}
