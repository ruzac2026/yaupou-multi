// 本地 fork 删改：前端热更新已移除，仅保留类型与空/禁用 stub，不再读取或服务热更包。
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrontendBundleFile {
  pub path: String,
  pub sha256: String,
  #[serde(default)]
  pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrontendBundleManifest {
  pub bundle_version: String,
  pub min_core_version: String,
  pub max_core_version: String,
  pub entry_js: String,
  #[serde(default)]
  pub entry_css: Vec<String>,
  #[serde(default)]
  pub notes: String,
  #[serde(default)]
  pub pub_date: String,
  pub files: Vec<FrontendBundleFile>,
}


#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FrontendHotUpdateCheck {
  pub available: bool,
  pub bundle_version: Option<String>,
  pub notes: Option<String>,
  pub changed_files: usize,
  pub total_files: usize,
  pub changed_bytes: u64,
  pub active_version: Option<String>,
}

pub fn clear_active_hot_bundle(app_data_dir: &Path) {
  let _ = app_data_dir;
}

pub fn mark_hot_bundle_boot_ok(app_data_dir: &Path) {
  let _ = app_data_dir;
}

pub fn active_hot_bundle_version(app: &AppHandle) -> Option<String> {
  let _ = app;
  None
}

pub fn serve_hotdist_request(
  app_data_dir: &Path,
  raw_path: &str,
) -> tauri::http::Response<Vec<u8>> {
  let _ = (app_data_dir, raw_path);
  tauri::http::Response::builder()
    .status(204)
    .header("Access-Control-Allow-Origin", "*")
    .header("Cache-Control", "no-store")
    .body(Vec::new())
    .expect("static response")
}

pub async fn check_frontend_hot_update(app: &AppHandle) -> Option<FrontendHotUpdateCheck> {
  let _ = app;
  None
}

pub async fn apply_frontend_hot_update(
  app: &AppHandle,
) -> Result<crate::updater::InstallUpdateOutcome, String> {
  let _ = app;
  Err("前端热更新已禁用".to_string())
}

pub fn rollback_frontend_hot_update(app: &AppHandle) -> Result<(), String> {
  let _ = app;
  Err("前端热更新已禁用".to_string())
}
