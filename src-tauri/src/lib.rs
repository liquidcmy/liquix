use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};
use tauri::Manager;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeStatus {
    dns_engine: &'static str,
    per_app_dns: &'static str,
    process_monitor: &'static str,
    fps_optimizer: &'static str,
    routing_engine: &'static str,
    central_api: &'static str,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct DnsPolicyStore {
    policies: BTreeMap<String, String>,
}

fn policy_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let mut dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    dir.push("dns-app-policies.json");
    Ok(dir)
}

fn load_policy_store(app: &tauri::AppHandle) -> Result<DnsPolicyStore, String> {
    let path = policy_file(app)?;
    if !path.exists() { return Ok(DnsPolicyStore::default()); }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("INVALID_POLICY_STORE: {e}"))
}

fn save_policy_store(app: &tauri::AppHandle, store: &DnsPolicyStore) -> Result<(), String> {
    let path = policy_file(app)?;
    let raw = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    fs::write(path, raw).map_err(|e| e.to_string())
}

fn valid_app_id(id: &str) -> bool {
    matches!(id, "warzone" | "cs2" | "valorant" | "fortnite" | "pubg" | "spotify" | "discord" | "steam")
}
fn valid_provider_id(id: &str) -> bool {
    matches!(id, "system" | "shecan" | "begzar" | "403" | "electro" | "cloudflare" | "google" | "quad9" | "adguard")
}

#[tauri::command]
fn get_runtime_status() -> RuntimeStatus {
    RuntimeStatus {
        dns_engine: "local-policy-storage-only",
        per_app_dns: "policy-saved-not-applied",
        process_monitor: "not-implemented",
        fps_optimizer: "not-implemented",
        routing_engine: "not-implemented",
        central_api: "not-configured",
    }
}

#[tauri::command]
fn dns_get_app_policies(app: tauri::AppHandle) -> Result<BTreeMap<String, String>, String> {
    Ok(load_policy_store(&app)?.policies)
}

#[tauri::command]
fn dns_set_app_provider(app: tauri::AppHandle, app_id: String, provider_id: Option<String>) -> Result<BTreeMap<String, String>, String> {
    if !valid_app_id(&app_id) { return Err("UNKNOWN_APP_ID".into()); }
    if let Some(ref provider) = provider_id {
        if !valid_provider_id(provider) { return Err("UNKNOWN_DNS_PROVIDER".into()); }
    }
    let mut store = load_policy_store(&app)?;
    match provider_id {
        Some(provider) => { store.policies.insert(app_id, provider); }
        None => { store.policies.remove(&app_id); }
    }
    save_policy_store(&app, &store)?;
    Ok(store.policies)
}

#[tauri::command]
fn connect_selected_apps(app_ids: Vec<String>) -> Result<(), String> {
    if app_ids.is_empty() { return Err("NO_APPS_SELECTED".into()); }
    if app_ids.iter().any(|id| !valid_app_id(id)) { return Err("UNKNOWN_APP_ID".into()); }
    Err("ROUTING_CORE_NOT_READY".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_runtime_status, dns_get_app_policies, dns_set_app_provider, connect_selected_apps])
        .run(tauri::generate_context!())
        .expect("error while running LIQUID");
}
