use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::schema::AppConfig;

impl AppConfig {
    pub fn is_portable_runtime() -> bool {
        if let Ok(exe_path) = env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                if dir.join("portable.flag").exists() || dir.join("config.ini").exists() {
                    return true;
                }
            }
        }
        false
    }

    pub fn resolve_runtime_config_path() -> PathBuf {
        if let Ok(exe_path) = env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                if dir.join("portable.flag").exists() || dir.join("config.ini").exists() {
                    return dir.join("config.ini");
                }
                if let Ok(appdata) = env::var("APPDATA") {
                    if !appdata.trim().is_empty() {
                        return PathBuf::from(appdata)
                            .join("VietnameseForWindow")
                            .join("config.ini");
                    }
                }
                return dir.join("config.ini");
            }
        }
        PathBuf::from("config.ini")
    }

    pub fn load_runtime() -> Self {
        let path = Self::resolve_runtime_config_path();
        Self::load_from_path(&path).unwrap_or_default()
    }

    pub fn save_runtime(&self) -> io::Result<()> {
        let path = Self::resolve_runtime_config_path();
        self.save_to_path(&path)
    }

    pub fn load_from_path(path: &Path) -> io::Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(Self::from_ini_str(&content))
    }

    pub fn save_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.to_ini_string())
    }

    pub fn export_json_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.to_json_string())
    }

    pub fn import_json_from_path(path: &Path) -> io::Result<Self> {
        let content = fs::read_to_string(path)?;
        Self::from_json_str(&content).map_err(|msg| io::Error::new(io::ErrorKind::InvalidData, msg))
    }
}
