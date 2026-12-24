//! Offline accounts ("cracked" accounts): a list of player names the user can
//! add, switch between and remove. The active account is used when the game
//! starts. Accounts are stored in `<config dir>/accounts.json`.
//!
//! No Microsoft/Mojang sign-in happens here; these are offline identities only.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{LauncherError, Result};
use crate::minecraft::launch::offline_uuid;
use crate::paths;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// Stable id; the offline UUID derived from the name.
    pub id: String,
    pub name: String,
    pub uuid: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub active_id: Option<String>,
}

impl AccountStore {
    pub fn active(&self) -> Option<&Account> {
        let id = self.active_id.as_ref()?;
        self.accounts.iter().find(|account| &account.id == id)
    }
}

/// Player names: 3 to 16 ASCII letters, digits or underscores.
pub fn validate_name(raw: &str) -> Result<String> {
    let name = raw.trim();
    let length = name.chars().count();
    if !(3..=16).contains(&length) {
        return Err(LauncherError::Other(
            "the name must be between 3 and 16 characters".into(),
        ));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(LauncherError::Other(
            "use only letters, digits and underscores".into(),
        ));
    }
    Ok(name.to_string())
}

pub fn add(store: &mut AccountStore, raw_name: &str, now: u64) -> Result<Account> {
    let name = validate_name(raw_name)?;
    if store
        .accounts
        .iter()
        .any(|account| account.name.eq_ignore_ascii_case(&name))
    {
        return Err(LauncherError::Other(format!("an account named {name} already exists")));
    }
    let uuid = offline_uuid(&name);
    let account = Account {
        id: uuid.clone(),
        name,
        uuid,
        created_at: now,
    };
    store.accounts.push(account.clone());
    if store.active_id.is_none() {
        store.active_id = Some(account.id.clone());
    }
    Ok(account)
}

pub fn set_active(store: &mut AccountStore, id: &str) -> Result<()> {
    if !store.accounts.iter().any(|account| account.id == id) {
        return Err(LauncherError::NotFound("that account does not exist".into()));
    }
    store.active_id = Some(id.to_string());
    Ok(())
}

pub fn remove(store: &mut AccountStore, id: &str) -> Result<()> {
    let before = store.accounts.len();
    store.accounts.retain(|account| account.id != id);
    if store.accounts.len() == before {
        return Err(LauncherError::NotFound("that account does not exist".into()));
    }
    if store.active_id.as_deref() == Some(id) {
        store.active_id = store.accounts.first().map(|account| account.id.clone());
    }
    Ok(())
}

fn store_path() -> Result<PathBuf> {
    Ok(paths::config_dir()?.join("accounts.json"))
}

pub fn load() -> AccountStore {
    store_path()
        .ok()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save(store: &AccountStore) -> Result<()> {
    let path = store_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(store)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_account_becomes_active() {
        let mut store = AccountStore::default();
        let account = add(&mut store, "  Steve_01 ", 1).unwrap();
        assert_eq!(account.name, "Steve_01");
        assert_eq!(store.active().map(|a| a.name.as_str()), Some("Steve_01"));
    }

    #[test]
    fn names_are_unique_ignoring_case() {
        let mut store = AccountStore::default();
        add(&mut store, "Alex", 1).unwrap();
        assert!(add(&mut store, "alex", 2).is_err());
    }

    #[test]
    fn rejects_bad_names() {
        assert!(validate_name("ab").is_err());
        assert!(validate_name("abcdefghijklmnopq").is_err());
        assert!(validate_name("bad name").is_err());
        assert!(validate_name("ok_name9").is_ok());
    }

    #[test]
    fn removing_active_moves_to_next() {
        let mut store = AccountStore::default();
        let first = add(&mut store, "First", 1).unwrap();
        let second = add(&mut store, "Second", 2).unwrap();
        set_active(&mut store, &first.id).unwrap();
        remove(&mut store, &first.id).unwrap();
        assert_eq!(store.active_id.as_deref(), Some(second.id.as_str()));
        remove(&mut store, &second.id).unwrap();
        assert!(store.active_id.is_none());
    }
}
