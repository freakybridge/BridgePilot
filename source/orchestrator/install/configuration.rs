//! Bind an installed home or product checkout to a separately owned user archive.
use crate::{Result, store::Store};
use bridgeforge_core::{
    artifact_migration::{migrate_reviewed_runtime, runtime_fingerprint, runtime_moves},
    artifact_paths, product_manifest,
};
use serde_json::{Value, json};
use std::{fs, path::Path};

/// A factory checkout may already contain either of the old cleanup executors.
/// Only probe the current BP build's own checkout, and only verified local images.
fn check_cleanup_tools(root: &Path) -> Result<()> {
    for (name, receipt, asset) in [
        ("bridgeforge", "build-receipt-cli.json", "codex.bridgeforge-cli"),
        ("bridgeforge-factory", "build-receipt-factory.json", "codex.factory-cli"),
    ] {
        let binary = artifact_paths::binary(root, true, name);
        crate::store::ordinary(&binary)?;
        if !binary.try_exists().map_err(|e| e.to_string())? {
            continue;
        }
        let current = std::env::current_exe()
            .and_then(fs::canonicalize)
            .map_err(|e| e.to_string())?;
        if !current.starts_with(root.join(".build/bridgepilot/cargo")) {
            return Err("use the factory checkout's own locked BP build to migrate this root".into());
        }
        let evidence: Value =
            crate::store::read_json(&root.join(artifact_paths::FACTORY_BIN).join(receipt))?;
        if evidence["generated_asset_id"] != asset
            || evidence["binary_sha256"] != format!("sha256:{}", crate::install::digest_file(&binary)?)
        {
            return Err(format!("unverified {name} image; prepare current factory tools first"));
        }
        let identity = crate::install::probe(&binary, &["self-test".into(), "--json".into()])?;
        if identity["name"] != name
            || !identity["capabilities"]
                .as_array()
                .is_some_and(|caps| caps.iter().any(|cap| cap == "runtime-keep-prefix-v1"))
        {
            return Err(format!("upgrade {name} before migrating runtime paths"));
        }
    }
    Ok(())
}

pub fn runtime_layout(root: &Path, preview: bool) -> Result<Value> {
    if !root.is_absolute() {
        return Err("absolute BP workspace or source root required".into());
    }
    crate::store::ordinary(root)?;
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let moves = if product_manifest::is_source_checkout(&root) {
        crate::store::ordinary(&root.join(product_manifest::FILE))?;
        product_manifest::load(&root)?;
        let moves = runtime_moves(&root)?;
        if !preview && !moves.is_empty() {
            let fingerprint = runtime_fingerprint(&root, &moves)?;
            check_cleanup_tools(&root)?;
            migrate_reviewed_runtime(&root, &moves, &fingerprint)?;
        }
        moves
    } else {
        Store::runtime_layout(&root, preview)?
    };
    Ok(json!({"schema":1,"root":root,"moves":moves,"writes":!preview && !moves.is_empty(),
        "status":if preview {"runtime_planned"} else {"runtime_current"}}))
}

pub fn configure(root: &Path, workspace: &Path) -> Result<Value> {
    bridgepilot_storage::store::ordinary(root)?;
    if !root.is_absolute()
        || (!root.join(bridgeforge_core::product_manifest::FILE).is_file()
            && crate::install::inspect(root).is_err())
    {
        return Err("explicit product repository root required".into());
    }
    let workspace = Store::open(workspace)?;
    workspace.read()?;
    if !runtime_moves(root)?.is_empty() {
        return Err("migrate the existing BP runtime before configuring a workspace".into());
    }
    let path = root.join(artifact_paths::CONFIG).join("bridgepilot.json");
    bridgepilot_storage::store::ordinary(&path)?;
    bridgeforge_core::persistence::atomic_write_json(
        &path,
        &json!({"schema":1,"workspace":workspace.workspace}),
    )
    .map_err(|e| e.to_string())?;
    Ok(json!({"schema":1,"status":"configured","path":path}))
}
