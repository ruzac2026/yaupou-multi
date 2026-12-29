// 本地 fork 删改：上游更新源、官方服务器、社区/鸣谢拉取已移除；check 恒无更新，安装禁用。
// open_external_url 为通用打开链接功能，保留原实现。
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use url::Url;

pub fn current_edition() -> &'static str {
  "community"
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
  pub edition: String,
  pub current_version: String,
  pub latest_version: String,
  pub has_update: bool,
  pub release_notes: String,
  pub pub_date: Option<String>,
  pub download_url: Option<String>,
  pub sha256: Option<String>,
  pub filename: Option<String>,
  pub size: Option<u64>,
  pub release_page_url: String,
  pub min_supported_version: Option<String>,
  pub min_version_enforce_at_ms: Option<i64>,
  pub min_version_notice: Option<String>,
  pub force_update_required: bool,
  pub grace_update_required: bool,
  pub hot_update_available: bool,
  pub hot_update_version: Option<String>,
  pub hot_update_notes: Option<String>,
  pub hot_update_changed_files: usize,
  pub hot_update_total_files: usize,
  pub hot_update_changed_bytes: u64,
  pub active_hot_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallUpdateRequest {
  pub version: String,
  pub download_url: String,
  pub sha256: Option<String>,
  pub filename: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallUpdateOutcome {
  pub status: String,
  pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressEvent {
  pub stage: String,
  pub downloaded: u64,
  pub total: Option<u64>,
  pub percent: Option<u8>,
  pub message: String,
}

pub async fn check_for_updates(app: &AppHandle) -> Result<UpdateCheckResult, String> {
  let current_version = app.package_info().version.to_string();
  Ok(UpdateCheckResult {
    edition: current_edition().to_string(),
    latest_version: current_version.clone(),
    current_version,
    has_update: false,
    release_notes: String::new(),
    pub_date: None,
    download_url: None,
    sha256: None,
    filename: None,
    size: None,
    release_page_url: String::new(),
    min_supported_version: None,
    min_version_enforce_at_ms: None,
    min_version_notice: None,
    force_update_required: false,
    grace_update_required: false,
    hot_update_available: false,
    hot_update_version: None,
    hot_update_notes: None,
    hot_update_changed_files: 0,
    hot_update_total_files: 0,
    hot_update_changed_bytes: 0,
    active_hot_version: None,
  })
}

pub async fn download_and_install_update(
  app: &AppHandle,
  req: InstallUpdateRequest,
) -> Result<InstallUpdateOutcome, String> {
  let _ = (app, req);
  Err("自动更新已禁用".to_string())
}

pub async fn open_external_url(app: &AppHandle, raw_url: &str) -> Result<(), String> {
  let parsed = Url::parse(raw_url.trim()).map_err(|_| "无效的链接地址".to_string())?;
  if !matches!(parsed.scheme(), "https" | "http") {
    return Err("仅支持打开 HTTP/HTTPS 链接".to_string());
  }

  #[cfg(desktop)]
  {
    let _ = app;
    crate::platform::open_external_browser(parsed.as_str())
  }

  #[cfg(mobile)]
  {
    crate::platform::mobile::open_external_url(app, parsed.as_str()).await
  }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityQrInfo {
  pub title: String,
  pub subtitle: String,
  pub qr_data_url: Option<String>,
  pub wechat_qr_data_url: Option<String>,
  pub qr2_data_url: Option<String>,
  pub wechat_qr2_data_url: Option<String>,
  pub wechat_id: String,
  pub qq_group2: String,
  pub telegram_url: String,
  pub group_tip: String,
  pub github_url: String,
  pub updated_at: Option<String>,
  pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialThanksItem {
  pub name: String,
  pub avatar_data_url: Option<String>,
  pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialThanksInfo {
  pub title: String,
  pub subtitle: String,
  pub footer_tip: String,
  pub updated_at: Option<String>,
  pub qq: Vec<SpecialThanksItem>,
  pub wechat: Vec<SpecialThanksItem>,
  pub alipay: Vec<SpecialThanksItem>,
  pub binance: Vec<SpecialThanksItem>,
  pub source: String,
}

pub async fn fetch_community_qr(force: bool) -> Result<CommunityQrInfo, String> {
  let _ = force;
  Ok(CommunityQrInfo {
    title: String::new(),
    subtitle: String::new(),
    qr_data_url: None,
    wechat_qr_data_url: None,
    qr2_data_url: None,
    wechat_qr2_data_url: None,
    wechat_id: String::new(),
    qq_group2: String::new(),
    telegram_url: String::new(),
    group_tip: String::new(),
    github_url: String::new(),
    updated_at: None,
    source: "disabled".to_string(),
  })
}

pub async fn fetch_special_thanks(force: bool) -> Result<SpecialThanksInfo, String> {
  let _ = force;
  Ok(SpecialThanksInfo {
    title: String::new(),
    subtitle: String::new(),
    footer_tip: String::new(),
    updated_at: None,
    qq: Vec::new(),
    wechat: Vec::new(),
    alipay: Vec::new(),
    binance: Vec::new(),
    source: "disabled".to_string(),
  })
}
