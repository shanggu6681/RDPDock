use crate::model::{new_id, Connection, RdpFile};
use crate::shortcuts::ShortcutSettings;
use std::path::{Path, PathBuf};

pub struct Repository {
    pub directory: PathBuf,
}

impl Repository {
    pub fn new(base: &Path) -> Self {
        Self {
            directory: base.join("Connections"),
        }
    }

    pub fn load_all(&self) -> Result<Vec<Connection>, Box<dyn std::error::Error>> {
        let mut paths = Vec::new();
        if self.directory.is_dir() {
            for entry in std::fs::read_dir(&self.directory)? {
                let entry = entry?;
                let path = entry.path();
                if path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("rdp"))
                {
                    paths.push(path);
                }
            }
        }
        paths.sort_by_cached_key(|path| {
            let time = std::fs::metadata(path)
                .and_then(|metadata| metadata.created().or_else(|_| metadata.modified()))
                .unwrap_or(std::time::UNIX_EPOCH);
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            (time, name)
        });
        let mut connections = Vec::new();
        for path in paths {
            if let Ok(connection) = Connection::load(path) {
                connections.push(connection);
            }
        }
        Ok(connections)
    }

    pub fn create(&self, group: String) -> Result<Connection, Box<dyn std::error::Error>> {
        std::fs::create_dir_all(&self.directory)?;
        let path = self.directory.join(format!("{}.rdp", new_id()));
        let mut connection = Connection::blank(path, group);
        connection.document.set_int("screen mode id", Some(2));
        connection.save()?;
        Ok(connection)
    }

    pub fn save(&self, connection: &Connection) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::create_dir_all(&self.directory)?;
        connection.save()
    }

    pub fn delete(&self, connection: &Connection) -> Result<(), Box<dyn std::error::Error>> {
        if connection.path.exists() {
            std::fs::remove_file(&connection.path)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AppSettings {
    pub maximized: bool,
    pub width: i32,
    pub height: i32,
    pub shortcuts: ShortcutSettings,
    pub remote_controls_bottom: bool,
}

impl AppSettings {
    pub fn load(base: &Path) -> Self {
        let path = base.join("appsettings.data");
        let document = RdpFile::read(&path).unwrap_or_else(|_| RdpFile::empty());
        Self {
            maximized: document.integer("is maximised") == Some(1),
            width: document
                .integer("width")
                .filter(|value| *value >= 720)
                .unwrap_or(1000),
            height: document
                .integer("height")
                .filter(|value| *value >= 480)
                .unwrap_or(620),
            shortcuts: ShortcutSettings::load(&document),
            remote_controls_bottom: document.integer("remote controls position") != Some(0),
        }
    }

    pub fn save(&self, base: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let mut document = RdpFile::empty();
        document.set_int("is maximised", Some(i32::from(self.maximized)));
        document.set_int("width", Some(self.width));
        document.set_int("height", Some(self.height));
        self.shortcuts.save(&mut document);
        document.set_int(
            "remote controls position",
            Some(i32::from(self.remote_controls_bottom)),
        );
        document.write(&base.join("appsettings.data"))
    }
}
