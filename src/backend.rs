//! Backend protocol client (v0).
//!
//! A backend is any executable that speaks the Loom protocol:
//!
//! ```text
//! <backend> list-disks --json        -> Vec<Disk>
//! <backend> validate --config FILE   -> validation report (M1)
//! <backend> install --config FILE    -> runs the install
//! ```
//!
//! Passwords are NEVER part of the config JSON: they travel via
//! `INSTALLER_*_PASSWORD` environment variables only, and are zeroized
//! after the child is spawned.
//!
//! The NixOS backend is `nixos-config/installer/backend.sh`. An Arch
//! backend (M4) implements the same protocol.
#![allow(dead_code)] // wired up by the M1 wizard

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Answers collected by the wizard.
/// Mirrors `nixos-config/installer/example-config.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallConfig {
    pub disk: String,
    pub encrypt: bool,
    pub hostname: String,
    pub mesh: bool,
    pub mesh_ipv4: Option<String>,
    pub age_key: Option<String>,
    /// Must be "ERASE" (or the disk basename) to confirm wiping.
    pub confirm: String,
}

/// One row of `list-disks --json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Disk {
    /// Stable path, e.g. /dev/disk/by-id/nvme-...
    pub path: String,
    pub size: String,
    pub model: String,
    pub serial: String,
}

/// Query the backend for candidate target disks (live disk already excluded
/// by the backend).
pub fn list_disks(backend: &Path) -> Result<Vec<Disk>> {
    let out = Command::new(backend)
        .args(["list-disks", "--json"])
        .output()
        .with_context(|| format!("failed to run backend: {}", backend.display()))?;
    if !out.status.success() {
        bail!(
            "backend list-disks failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    serde_json::from_slice(&out.stdout).context("backend list-disks returned invalid JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_matches_backend_example() {
        let json = r#"{"disk":"/dev/disk/by-id/nvme-EXAMPLE","encrypt":true,"hostname":"wujie14","mesh":false,"meshIpv4":null,"ageKey":null,"confirm":"ERASE"}"#;
        let cfg: InstallConfig = serde_json::from_str(json).unwrap();
        assert_eq!(cfg.hostname, "wujie14");
        assert!(cfg.encrypt);
        let back = serde_json::to_value(&cfg).unwrap();
        assert_eq!(
            back,
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        );
    }
}
