// 有谱 fork：代理池 / sing-box 已删除。此文件只保留 API 空壳，
// 等引用处唔断编译；所有功能一律禁用/返空，唔打包任何 sidecar 二进制。
use crate::storage::{ProxyPool, SubscriptionNode};
use serde_json::Value;
use url::Url;

#[derive(Clone)]
pub struct PoolTestProgressCtx {
  pub run_id: String,
  pub total: usize,
  pub completed: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

#[derive(Debug, Clone)]
pub struct RelayOutboundSpec {
  pub outbound: Value,
  pub bypass_tun: bool,
  pub label: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ChainedAccountSpec {
  pub account_uuid: String,
  pub landing_url: String,
  pub relay_override: Option<RelayOutboundSpec>,
}

#[derive(Debug, Clone)]
pub struct PoolLocalNode {
  pub node_id: String,
  pub name: String,
  pub url: Url,
}

const DISABLED: &str = "代理池已删除（有谱 fork）";

pub fn parse_subscription_content(_raw: &str) -> Result<Vec<SubscriptionNode>, String> {
  Err(DISABLED.to_string())
}

pub async fn fetch_subscription_nodes(_source: &str) -> Result<Vec<SubscriptionNode>, String> {
  Err(DISABLED.to_string())
}

pub fn parse_manual_singbox_node(_raw_line: &str) -> Option<SubscriptionNode> {
  None
}

pub fn parse_manual_relay_outbound(_raw: &str, _tag: &str) -> Result<(Value, String), String> {
  Err(DISABLED.to_string())
}

pub fn normalize_manual_relay_input(raw: &str) -> Result<String, String> {
  // 单账号代理地址规范化保留（唔经代理池）
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err("代理地址不能为空".to_string());
  }
  let parsed = crate::platform::parse_account_proxy(trimmed)?
    .ok_or_else(|| "代理地址无效".to_string())?;
  Ok(crate::platform::format_account_proxy(&parsed))
}

pub fn resolve_relay_outbound(
  _relay: &crate::storage::RelayProxyConfig,
  _pools: &[ProxyPool],
) -> Option<RelayOutboundSpec> {
  None
}

pub fn proxy_matches_relay_endpoint(_resolved: &str, _relay_spec: &RelayOutboundSpec) -> bool {
  false
}

pub fn is_runtime_alive() -> bool {
  false
}

pub fn is_managed_local_port(_port: u16) -> bool {
  false
}

pub fn recent_runtime_stderr_hint() -> Option<String> {
  None
}

pub fn last_sync_error() -> Option<String> {
  None
}

pub fn has_bypass_route_changed() -> bool {
  false
}

pub fn shutdown_all() {}

pub fn get_pool_local_nodes(_pool_id: &str) -> Vec<PoolLocalNode> {
  Vec::new()
}

pub fn get_pool_local_proxies(_pool_id: &str) -> Vec<Url> {
  Vec::new()
}

pub fn get_chained_account_proxy(_account_uuid: &str) -> Option<Url> {
  None
}

pub fn get_relay_local_proxy() -> Option<Url> {
  None
}

pub fn get_skipped_pool_node_reason(_pool_id: &str, _node_id: &str) -> Option<String> {
  None
}

pub fn update_android_bypass_network(_network_handle: u64) {}

pub async fn sync_pools(_app: &tauri::AppHandle, _pools: &[ProxyPool]) -> Result<(), String> {
  Ok(())
}

pub async fn sync_runtime(
  _app: &tauri::AppHandle,
  _pools: &[ProxyPool],
  _relay: &crate::storage::RelayProxyConfig,
  _accounts: &[crate::storage::AccountRecord],
) -> Result<(), String> {
  Ok(())
}

pub async fn sync_runtime_with_options(
  _app: &tauri::AppHandle,
  _pools: &[ProxyPool],
  _relay: &crate::storage::RelayProxyConfig,
  _accounts: &[crate::storage::AccountRecord],
  _force_restart: bool,
) -> Result<(), String> {
  Ok(())
}

pub async fn validate_subscription_nodes(
  _nodes: &[SubscriptionNode],
  _enable_ipv6: bool,
) -> Result<(), String> {
  Err(DISABLED.to_string())
}

pub async fn probe_chained_proxy_temp(
  _app: &tauri::AppHandle,
  _relay_spec: &RelayOutboundSpec,
  _landing_url: &str,
  _entry_url: &str,
  _enable_ipv6: bool,
) -> Result<crate::platform::ProxyTestResult, String> {
  Err(DISABLED.to_string())
}

pub async fn probe_subscription_node_temp(
  _app: &tauri::AppHandle,
  _node: &SubscriptionNode,
  _entry_url: &str,
  _bypass_tun: bool,
  _enable_ipv6: bool,
  _route_tag: &str,
) -> Result<crate::platform::ProxyTestResult, String> {
  Err(DISABLED.to_string())
}

pub async fn test_subscription_nodes_temp_with_progress(
  _app: &tauri::AppHandle,
  _nodes: &[SubscriptionNode],
  _bypass_tun: bool,
  _enable_ipv6: bool,
  _target_url: Option<&str>,
  _progress: Option<&PoolTestProgressCtx>,
) -> Result<Vec<(String, String, Result<(u64, String), String>)>, String> {
  Err(DISABLED.to_string())
}

pub async fn test_subscription_nodes_temp(
  _app: &tauri::AppHandle,
  _nodes: &[SubscriptionNode],
  _bypass_tun: bool,
  _enable_ipv6: bool,
  _target_url: Option<&str>,
) -> Result<Vec<(String, String, Result<(u64, String), String>)>, String> {
  Err(DISABLED.to_string())
}

pub async fn test_chained_proxies_temp_with_progress(
  _app: &tauri::AppHandle,
  _relay_spec: &RelayOutboundSpec,
  _proxies: &[(String, String)],
  _enable_ipv6: bool,
  _target_url: Option<&str>,
  _progress: Option<&PoolTestProgressCtx>,
) -> Result<Vec<(String, Result<(u64, String), String>)>, String> {
  Err(DISABLED.to_string())
}
