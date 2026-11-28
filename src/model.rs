use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf16Le,
    Utf16Be,
}

#[derive(Clone, Debug)]
pub struct Record {
    pub key: String,
    pub kind: String,
    pub value: String,
}

#[derive(Clone, Debug)]
pub struct RdpFile {
    pub records: Vec<Record>,
    pub encoding: Encoding,
}

impl RdpFile {
    pub fn read(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let bytes = std::fs::read(path)?;
        let encoding = if bytes.starts_with(&[0xff, 0xfe]) {
            Encoding::Utf16Le
        } else if bytes.starts_with(&[0xfe, 0xff]) {
            Encoding::Utf16Be
        } else {
            Encoding::Utf8
        };
        let text = match encoding {
            Encoding::Utf8 => String::from_utf8_lossy(&bytes)
                .trim_start_matches('\u{feff}')
                .to_string(),
            Encoding::Utf16Le | Encoding::Utf16Be => {
                let skip = if encoding == Encoding::Utf16Le { 0 } else { 1 };
                let units: Vec<u16> = bytes[skip..]
                    .chunks_exact(2)
                    .map(|pair| {
                        if encoding == Encoding::Utf16Le {
                            u16::from_le_bytes([pair[0], pair[1]])
                        } else {
                            u16::from_be_bytes([pair[0], pair[1]])
                        }
                    })
                    .collect();
                String::from_utf16_lossy(&units)
            }
        };
        let mut records = Vec::new();
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            let mut parts = line.splitn(3, ':');
            let Some(key) = parts.next() else { continue };
            if key.is_empty() {
                continue;
            }
            let Some(kind) = parts.next() else { continue };
            records.push(Record {
                key: key.to_string(),
                kind: kind.to_string(),
                value: parts.next().unwrap_or_default().to_string(),
            });
        }
        Ok(Self { records, encoding })
    }

    pub fn empty() -> Self {
        Self {
            records: Vec::new(),
            encoding: Encoding::Utf8,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Record> {
        self.records
            .iter()
            .find(|record| record.key.eq_ignore_ascii_case(key))
    }

    pub fn string(&self, key: &str) -> Option<String> {
        self.get(key)
            .filter(|record| record.kind == "s")
            .map(|record| record.value.clone())
    }

    pub fn integer(&self, key: &str) -> Option<i32> {
        self.get(key)
            .filter(|record| record.kind == "i")?
            .value
            .parse()
            .ok()
    }

    pub fn set(&mut self, key: &str, kind: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.key.eq_ignore_ascii_case(key))
        {
            record.key = key.to_string();
            record.kind = kind.to_string();
            record.value = value;
        } else {
            self.records.push(Record {
                key: key.to_string(),
                kind: kind.to_string(),
                value,
            });
        }
    }

    pub fn set_string(&mut self, key: &str, value: impl Into<String>) {
        self.set(key, "s", value);
    }

    pub fn set_int(&mut self, key: &str, value: Option<i32>) {
        self.set(
            key,
            "i",
            value.map(|value| value.to_string()).unwrap_or_default(),
        );
    }

    pub fn normalise_case(&mut self) {
        const KEYS: &[&str] = &[
            "full address",
            "use multimon",
            "selectedmonitors",
            "EnableMouseJiggler",
            "MouseJigglerInterval",
            "MouseJigglerMethod",
            "AllowBackgroundInput",
            "MeldName",
            "MeldGroup",
            "MeldBackgroundImageName",
            "MeldIsPinned",
        ];
        for record in &mut self.records {
            if let Some(canonical) = KEYS.iter().find(|key| record.key.eq_ignore_ascii_case(key)) {
                record.key = (*canonical).to_string();
            }
        }
    }

    pub fn write(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let mut text = self
            .records
            .iter()
            .map(|record| format!("{}:{}:{}\r\n", record.key, record.kind, record.value))
            .collect::<String>();
        text.push_str("\r\n");
        let bytes = match self.encoding {
            Encoding::Utf8 => text.into_bytes(),
            Encoding::Utf16Le => text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
            Encoding::Utf16Be => text.encode_utf16().flat_map(u16::to_be_bytes).collect(),
        };
        std::fs::write(path, bytes)?;
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub address: String,
    pub path: PathBuf,
    pub group: String,
    pub background: String,
    pub pinned: bool,
    pub monitor_from: Option<i32>,
    pub monitor_span: Option<i32>,
    pub document: RdpFile,
}

impl Connection {
    pub fn load(path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let document = RdpFile::read(&path)?;
        let id = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_string();
        let (monitor_from, monitor_span) =
            decode_monitors(document.string("selectedmonitors").as_deref());
        Ok(Self {
            id,
            name: document.string("MeldName").unwrap_or_default(),
            address: document.string("full address").unwrap_or_default(),
            path,
            group: document.string("MeldGroup").unwrap_or_default(),
            background: document
                .string("MeldBackgroundImageName")
                .unwrap_or_default(),
            pinned: document.integer("MeldIsPinned") == Some(1),
            monitor_from,
            monitor_span,
            document,
        })
    }

    pub fn blank(path: PathBuf, group: String) -> Self {
        Self {
            id: path
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_string(),
            name: String::new(),
            address: String::new(),
            path,
            group,
            background: String::new(),
            pinned: false,
            monitor_from: None,
            monitor_span: None,
            document: RdpFile::empty(),
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut document = self.document.clone();
        document.normalise_case();
        document.set_string("full address", &self.address);
        document.set_string("MeldName", &self.name);
        document.set_string("MeldGroup", &self.group);
        document.set_string("MeldBackgroundImageName", &self.background);
        document.set_int("MeldIsPinned", Some(i32::from(self.pinned)));
        document.set_int("use multimon", self.monitor_from.map(|_| 1).or(Some(0)));
        document.set_string(
            "selectedmonitors",
            encode_monitors(self.monitor_from, self.monitor_span),
        );
        document.write(&self.path)
    }

    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.address
        } else {
            &self.name
        }
    }
}

pub fn decode_monitors(value: Option<&str>) -> (Option<i32>, Option<i32>) {
    let mut values: Vec<i32> = value
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.parse().ok())
        .collect();
    values.sort_unstable();
    values.dedup();
    match (values.first(), values.last()) {
        (Some(first), Some(last)) => (Some(*first), Some(last - first + 1)),
        _ => (None, None),
    }
}

pub fn encode_monitors(from: Option<i32>, span: Option<i32>) -> String {
    match (from, span) {
        (Some(from), Some(span)) => (from..from.saturating_add(span).max(from + 1))
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(","),
        _ => String::new(),
    }
}

pub fn new_id() -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut hasher = DefaultHasher::new();
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .hash(&mut hasher);
    std::process::id().hash(&mut hasher);
    COUNTER
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .hash(&mut hasher);
    format!("{:032x}", hasher.finish())
}
