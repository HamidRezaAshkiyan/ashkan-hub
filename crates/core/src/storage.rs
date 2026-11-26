use crate::models::{HubSettings, InstalledLedger, InstalledRecord, ReleaseCache};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Failed to determine home directory")]
    NoHomeDir,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct HubStorage {
    base_dir: PathBuf,
}

impl HubStorage {
    pub fn default_dir() -> Result<Self, StorageError> {
        let home = dirs::home_dir().ok_or(StorageError::NoHomeDir)?;
        let base_dir = home.join(".ashkan-hub");
        Self::with_dir(base_dir)
    }

    pub fn with_dir(base_dir: PathBuf) -> Result<Self, StorageError> {
        fs::create_dir_all(&base_dir)?;
        fs::create_dir_all(base_dir.join("downloads"))?;
        fs::create_dir_all(base_dir.join("apps"))?;
        fs::create_dir_all(base_dir.join("bin"))?;
        Ok(Self { base_dir })
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn downloads_dir(&self) -> PathBuf {
        self.base_dir.join("downloads")
    }

    pub fn apps_dir(&self) -> PathBuf {
        self.base_dir.join("apps")
    }

    pub fn bin_dir(&self) -> PathBuf {
        self.base_dir.join("bin")
    }

    fn settings_path(&self) -> PathBuf {
        self.base_dir.join("settings.json")
    }

    fn installed_path(&self) -> PathBuf {
        self.base_dir.join("installed.json")
    }

    fn cache_path(&self) -> PathBuf {
        self.base_dir.join("cache.json")
    }

    pub fn load_settings(&self) -> Result<HubSettings, StorageError> {
        let path = self.settings_path();
        if !path.exists() {
            return Ok(HubSettings::default());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save_settings(&self, settings: &HubSettings) -> Result<(), StorageError> {
        let raw = serde_json::to_string_pretty(settings)?;
        fs::write(self.settings_path(), raw)?;
        Ok(())
    }

    pub fn load_installed(&self) -> Result<InstalledLedger, StorageError> {
        let path = self.installed_path();
        if !path.exists() {
            return Ok(InstalledLedger::default());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save_installed(&self, ledger: &InstalledLedger) -> Result<(), StorageError> {
        let raw = serde_json::to_string_pretty(ledger)?;
        fs::write(self.installed_path(), raw)?;
        Ok(())
    }

    pub fn record_install(&self, record: InstalledRecord) -> Result<(), StorageError> {
        let mut ledger = self.load_installed()?;
        ledger.apps.insert(record.app_id.clone(), record);
        self.save_installed(&ledger)
    }

    pub fn remove_install(&self, app_id: &str) -> Result<(), StorageError> {
        let mut ledger = self.load_installed()?;
        ledger.apps.remove(app_id);
        self.save_installed(&ledger)
    }

    pub fn load_cache(&self) -> Result<ReleaseCache, StorageError> {
        let path = self.cache_path();
        if !path.exists() {
            return Ok(ReleaseCache::default());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save_cache(&self, cache: &ReleaseCache) -> Result<(), StorageError> {
        let raw = serde_json::to_string_pretty(cache)?;
        fs::write(self.cache_path(), raw)?;
        Ok(())
    }

    pub fn clear_cache(&self) -> Result<(), StorageError> {
        let path = self.cache_path();
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::InstallKind;
    use chrono::Utc;
    use tempfile::tempdir;

    #[test]
    fn settings_and_ledger_roundtrip() {
        let dir = tempdir().unwrap();
        let storage = HubStorage::with_dir(dir.path().to_path_buf()).unwrap();

        let mut settings = storage.load_settings().unwrap();
        settings.include_private_repos = true;
        settings.obsidian_vault_path = Some("/tmp/vault".to_string());
        storage.save_settings(&settings).unwrap();

        let reloaded = storage.load_settings().unwrap();
        assert!(reloaded.include_private_repos);
        assert_eq!(reloaded.obsidian_vault_path.as_deref(), Some("/tmp/vault"));

        storage
            .record_install(InstalledRecord {
                app_id: "folio".to_string(),
                version: "v1.10.1".to_string(),
                install_kind: InstallKind::AppZip,
                install_path: Some("/Applications/Folio.app".to_string()),
                installed_at: Utc::now(),
                uninstall_hint: None,
                detected_externally: false,
            })
            .unwrap();

        let ledger = storage.load_installed().unwrap();
        assert!(ledger.apps.contains_key("folio"));

        storage.remove_install("folio").unwrap();
        assert!(storage.load_installed().unwrap().apps.is_empty());
    }
}
