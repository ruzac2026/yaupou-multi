// 本地 fork 删改：赞助/公告/抽奖/turnstile/邮箱绑定已移除，仅保留类型、语言判断与空/禁用 stub。
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub fn is_chinese_locale_tag(raw: &str) -> bool {
  let trimmed = raw.trim().to_ascii_lowercase();
  if trimmed.is_empty() {
    return false;
  }
  let base = trimmed
    .split(['.', '@'])
    .next()
    .unwrap_or("")
    .replace('_', "-");
  base == "zh" || base.starts_with("zh-") || base == "yue" || base.starts_with("yue-")
}

pub fn detect_default_ui_english() -> bool {
  for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
    if let Ok(val) = std::env::var(key) {
      let trimmed = val.trim();
      if !trimmed.is_empty() {
        return !is_chinese_locale_tag(trimmed);
      }
    }
  }
  true
}

pub fn set_ui_language(english: bool) {
  // 原用途仅为福利请求语言头；功能移除后保留签名作 no-op。
  let _ = english;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorItem {
  pub id: String,
  pub name: String,
  #[serde(default)]
  pub logo_url: String,
  #[serde(default)]
  pub logo_dark_url: String,
  #[serde(default)]
  pub banner_url: String,
  #[serde(default)]
  pub poster_url: String,
  #[serde(default)]
  pub sidebar_image_url: String,
  #[serde(default)]
  pub mobile_banner_url: String,
  #[serde(default)]
  pub mobile_banner_en_url: String,
  #[serde(default)]
  pub desktop_banner_url: String,
  #[serde(default)]
  pub desktop_banner_en_url: String,
  #[serde(default = "default_banner_tone")]
  pub banner_tone: String,
  #[serde(default)]
  pub category: String,
  #[serde(default)]
  pub tagline: String,
  #[serde(default)]
  pub perks: Vec<String>,
  #[serde(default = "default_placements")]
  pub placements: Vec<String>,
  #[serde(default)]
  pub featured: bool,
  #[serde(default)]
  pub badge: String,
  #[serde(default = "default_badge_tone")]
  pub badge_tone: String,
  #[serde(default)]
  pub coupon_code: String,
  #[serde(default)]
  pub coupon_note: String,
  #[serde(default = "default_platforms")]
  pub platforms: Vec<String>,
  #[serde(default)]
  pub min_version: String,
  #[serde(default)]
  pub max_version: String,
  #[serde(default = "default_cta_text")]
  pub cta_text: String,
  pub link_url: String,
  #[serde(default)]
  pub weight: i64,
  #[serde(default)]
  pub duration_sec: u32,
  #[serde(default = "default_true")]
  pub enabled: bool,
  #[serde(default = "default_public_visibility")]
  pub visibility: String,
  #[serde(default)]
  pub start_at_ms: i64,
  #[serde(default)]
  pub end_at_ms: i64,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

fn default_placements() -> Vec<String> {
  Vec::new()
}

fn default_badge_tone() -> String {
  "accent".to_string()
}

fn default_banner_tone() -> String {
  "default".to_string()
}

fn default_platforms() -> Vec<String> {
  vec!["all".to_string()]
}

fn default_cta_text() -> String {
  String::new()
}

fn default_true() -> bool {
  true
}

fn default_public_visibility() -> String {
  "public".to_string()
}

fn default_sidebar_layout() -> String {
  "carousel".to_string()
}

fn default_carousel_interval_sec() -> u32 {
  6
}

fn default_carousel_order() -> String {
  "weight".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorsPayload {
  pub enabled: bool,
  #[serde(default)]
  pub visibility: String,
  #[serde(default)]
  pub preview_mode: bool,
  #[serde(default)]
  pub banner_dismissible: bool,
  #[serde(default = "default_sidebar_layout")]
  pub sidebar_layout: String,
  #[serde(default = "default_carousel_interval_sec")]
  pub carousel_interval_sec: u32,
  #[serde(default = "default_carousel_order")]
  pub carousel_order: String,
  pub entry_text: String,
  pub entry_badge: String,
  pub title: String,
  pub subtitle: String,
  pub items: Vec<SponsorItem>,
  pub version: i64,
  pub updated_at_ms: i64,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

impl SponsorsPayload {
  pub fn disabled() -> Self {
    Self {
      enabled: false,
      visibility: "off".to_string(),
      preview_mode: false,
      banner_dismissible: false,
      sidebar_layout: default_sidebar_layout(),
      carousel_interval_sec: default_carousel_interval_sec(),
      carousel_order: default_carousel_order(),
      entry_text: String::new(),
      entry_badge: String::new(),
      title: String::new(),
      subtitle: String::new(),
      items: Vec::new(),
      version: 0,
      updated_at_ms: 0,
      extra: std::collections::HashMap::new(),
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryPrize {
  pub name: String,
  #[serde(default)]
  pub name_en: String,
  pub kind: String,
  #[serde(default)]
  pub value: String,
  pub count: usize,
  #[serde(default)]
  pub link_url: String,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryRound {
  pub id: String,
  pub title: String,
  #[serde(default)]
  pub title_en: String,
  #[serde(default)]
  pub description: String,
  #[serde(default)]
  pub description_en: String,
  #[serde(default)]
  pub prizes: Vec<LotteryPrize>,
  pub status: String,
  #[serde(default = "default_public_visibility")]
  pub visibility: String,
  #[serde(default)]
  pub require_device: bool,
  #[serde(default)]
  pub require_email: bool,
  #[serde(default)]
  pub min_account_age_hours: i64,
  #[serde(default)]
  pub start_at_ms: i64,
  #[serde(default)]
  pub draw_at_ms: i64,
  #[serde(default)]
  pub drawn_at_ms: i64,
  #[serde(default)]
  pub created_at_ms: i64,
  #[serde(default)]
  pub entry_count: i64,
  #[serde(default)]
  pub winner_count: i64,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryWinItem {
  pub id: String,
  #[serde(default)]
  pub round_id: String,
  #[serde(default)]
  pub round_title: String,
  #[serde(default)]
  pub round_title_en: String,
  pub prize_name: String,
  #[serde(default)]
  pub prize_name_en: String,
  pub prize_kind: String,
  #[serde(default)]
  pub prize_value: String,
  #[serde(default)]
  pub reward_code: String,
  #[serde(default)]
  pub link_url: String,
  #[serde(default)]
  pub status: String,
  #[serde(default = "default_empty_obj")]
  pub payload: Value,
  #[serde(default)]
  pub admin_note: String,
  #[serde(default)]
  pub created_at_ms: i64,
  #[serde(default)]
  pub issued_at_ms: i64,
  #[serde(default)]
  pub claimed_at_ms: i64,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

fn default_empty_obj() -> Value {
  json!({})
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryPublicWinner {
  pub username_masked: String,
  pub prize_name: String,
  #[serde(default)]
  pub prize_name_en: String,
  pub prize_kind: String,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryRoundEntry {
  pub round: LotteryRound,
  #[serde(default)]
  pub preview_mode: bool,
  #[serde(default)]
  pub need_email_bind: bool,
  #[serde(default)]
  pub joined: bool,
  #[serde(default)]
  pub eligible: bool,
  #[serde(default)]
  pub ineligible_reason: String,
  #[serde(default)]
  pub my_win: Option<LotteryWinItem>,
  #[serde(default)]
  pub winners: Vec<LotteryPublicWinner>,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryCurrentPayload {
  pub logged_in: bool,
  #[serde(default)]
  pub preview_mode: bool,
  pub need_email_bind: bool,
  pub unclaimed_count: i64,
  pub round: Option<LotteryRound>,
  #[serde(default)]
  pub rounds: Vec<LotteryRoundEntry>,
  pub joined: bool,
  pub eligible: bool,
  pub ineligible_reason: String,
  pub my_win: Option<LotteryWinItem>,
  pub my_wins: Vec<LotteryWinItem>,
  pub winners: Vec<LotteryPublicWinner>,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

impl LotteryCurrentPayload {
  pub fn empty() -> Self {
    Self {
      logged_in: false,
      preview_mode: false,
      need_email_bind: false,
      unclaimed_count: 0,
      round: None,
      rounds: Vec::new(),
      joined: false,
      eligible: false,
      ineligible_reason: String::new(),
      my_win: None,
      my_wins: Vec::new(),
      winners: Vec::new(),
      extra: std::collections::HashMap::new(),
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MyWinsPayload {
  pub logged_in: bool,
  pub unclaimed_count: i64,
  pub items: Vec<LotteryWinItem>,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

impl MyWinsPayload {
  pub fn empty() -> Self {
    Self {
      logged_in: false,
      unclaimed_count: 0,
      items: Vec::new(),
      extra: std::collections::HashMap::new(),
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LotteryJoinResult {
  pub round_id: String,
  pub joined: bool,
  pub already_joined: bool,
  pub entry_count: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementItem {
  #[serde(default)]
  pub id: String,
  #[serde(default)]
  pub title: String,
  #[serde(default)]
  pub title_en: String,
  #[serde(default)]
  pub body: String,
  #[serde(default)]
  pub body_en: String,
  #[serde(default)]
  pub level: String,
  #[serde(default)]
  pub display_mode: String,
  #[serde(default)]
  pub action_text: String,
  #[serde(default)]
  pub action_text_en: String,
  #[serde(default)]
  pub action_url: String,
  #[serde(default)]
  pub pinned: bool,
  #[serde(default)]
  pub updated_at_ms: i64,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementsPayload {
  pub version: i64,
  pub updated_at_ms: i64,
  pub items: Vec<AnnouncementItem>,
  #[serde(default, flatten)]
  pub extra: std::collections::HashMap<String, Value>,
}

impl AnnouncementsPayload {
  pub fn empty() -> Self {
    Self {
      version: 0,
      updated_at_ms: 0,
      items: Vec::new(),
      extra: std::collections::HashMap::new(),
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TurnstilePublicConfig {
  pub enabled: bool,
  pub site_key: String,
  pub require_email_code: bool,
  pub require_register: bool,
  pub server_origin: String,
  pub widget_base_url: String,
}

pub fn resolve_welfare_base_url(fallback_url: Option<&str>) -> Option<(String, bool)> {
  let _ = fallback_url;
  None
}

pub async fn fetch_sponsors(
  fallback_url: Option<&str>,
  token: Option<&str>,
  force: bool,
) -> SponsorsPayload {
  let _ = (fallback_url, token, force);
  SponsorsPayload::disabled()
}

pub async fn invalidate_sponsors_cache() {}

pub async fn invalidate_lottery_cache() {}

pub async fn fetch_announcements(
  fallback_url: Option<&str>,
  client_version: &str,
  force: bool,
) -> AnnouncementsPayload {
  let _ = (fallback_url, client_version, force);
  AnnouncementsPayload::empty()
}

pub async fn invalidate_announcements_cache() {}

pub async fn invalidate_all_welfare_caches() {}

pub async fn fetch_current_lottery(
  fallback_url: Option<&str>,
  token: Option<&str>,
  force: bool,
) -> LotteryCurrentPayload {
  let _ = (fallback_url, token, force);
  LotteryCurrentPayload::empty()
}

pub async fn fetch_my_wins(
  fallback_url: Option<&str>,
  token: Option<&str>,
) -> MyWinsPayload {
  let _ = (fallback_url, token);
  MyWinsPayload::empty()
}

pub async fn claim_lottery_win(
  base_url: &str,
  token: &str,
  win_id: &str,
) -> Result<LotteryWinItem, String> {
  let _ = (base_url, token, win_id);
  Err("抽奖功能已禁用".to_string())
}

pub async fn join_lottery(
  base_url: &str,
  token: &str,
  round_id: Option<String>,
) -> Result<LotteryJoinResult, String> {
  let _ = (base_url, token, round_id);
  Err("抽奖功能已禁用".to_string())
}

pub async fn fetch_server_turnstile_config(
  base_url: &str,
) -> Result<TurnstilePublicConfig, String> {
  let _ = base_url;
  Ok(TurnstilePublicConfig::default())
}

pub async fn send_account_email_code(
  base_url: &str,
  token: &str,
  email: &str,
  turnstile_token: Option<&str>,
) -> Result<String, String> {
  let _ = (base_url, token, email, turnstile_token);
  Err("邮箱绑定功能已禁用".to_string())
}

pub async fn bind_account_email(
  base_url: &str,
  token: &str,
  email: &str,
  code: &str,
) -> Result<String, String> {
  let _ = (base_url, token, email, code);
  Err("邮箱绑定功能已禁用".to_string())
}
