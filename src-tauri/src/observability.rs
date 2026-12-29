// 本地 fork 删改：遥测与诊断上报已移除，仅保留类型、本地脱敏与空结果 stub。
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticPreview {
  pub report_server_configured: bool,
  pub platform: String,
  pub app_version: String,
  pub os_info: String,
  pub log_lines: usize,
  pub byte_size: usize,
  pub meta: Value,
  pub logs_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticSubmitResult {
  pub report_id: Option<String>,
  pub uploaded: bool,
  pub saved_local_path: Option<String>,
  pub log_lines: usize,
  pub byte_size: usize,
  pub message: String,
}

fn is_token_byte(b: u8) -> bool {
  b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'=' | b'+' | b'/')
}

fn is_email_char(b: u8) -> bool {
  b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-')
}

fn redact_header_lines(line: &str) -> String {
  let lower = line.to_ascii_lowercase();
  for name in [
    "proxy-authorization:",
    "authorization:",
    "set-cookie:",
    "cookie:",
    "x-api-key:",
    "x-auth-token:",
  ] {
    if let Some(pos) = lower.find(name) {
      let before_ok = pos == 0 || !line.as_bytes()[pos - 1].is_ascii_alphanumeric();
      if before_ok {
        let prefix_end = pos + name.len();
        let mut out = String::with_capacity(prefix_end + 18);
        out.push_str(&line[..prefix_end]);
        out.push_str(" <REDACTED_HEADER>");
        return out;
      }
    }
  }
  line.to_string()
}

fn redact_prefixed_tokens(input: &str) -> String {
  let mut out = String::with_capacity(input.len());
  let bytes = input.as_bytes();
  let mut i = 0usize;
  while i < bytes.len() {
    let rest = &input[i..];
    if rest.as_bytes().len() >= 7 && rest.as_bytes()[..7].eq_ignore_ascii_case(b"bearer ") {
      let boundary_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
      if boundary_ok {
        out.push_str(&input[i..i + 7]);
        let mut j = i + 7;
        while j < bytes.len() && bytes[j] == b' ' {
          out.push(' ');
          j += 1;
        }
        let start_tok = j;
        while j < bytes.len() && is_token_byte(bytes[j]) {
          j += 1;
        }
        if j > start_tok {
          out.push_str("<REDACTED_TOKEN>");
          i = j;
          continue;
        }
      }
    }
    if rest.starts_with("DHPRO1.") || rest.starts_with("DHPOL1.") || rest.starts_with("eyJ") {
      let boundary_ok =
        i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || matches!(bytes[i - 1], b'_' | b'-'));
      if boundary_ok {
        let mut j = i;
        while j < bytes.len() && is_token_byte(bytes[j]) {
          j += 1;
        }
        let tok = &input[i..j];
        let is_jwt = tok.starts_with("eyJ") && tok.split('.').count() >= 3 && tok.len() >= 24;
        let is_dh = (tok.starts_with("DHPRO1.") || tok.starts_with("DHPOL1.")) && tok.len() >= 14;
        if is_jwt || is_dh {
          out.push_str("<REDACTED_TOKEN>");
          i = j;
          continue;
        }
      }
    }
    if rest.starts_with("sk-") || rest.starts_with("ghp_") {
      let boundary_ok =
        i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || matches!(bytes[i - 1], b'_' | b'-'));
      if boundary_ok {
        let mut j = i + 3;
        while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'-' | b'_')) {
          j += 1;
        }
        if j - i >= 16 {
          out.push_str("<REDACTED_TOKEN>");
          i = j;
          continue;
        }
      }
    }
    let ch = rest.chars().next().unwrap();
    out.push(ch);
    i += ch.len_utf8();
  }
  out
}

fn redact_kv_secrets(input: &str) -> String {
  const SECRET_KEYS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "access_token",
    "accesstoken",
    "refresh_token",
    "refreshtoken",
    "auth_token",
    "authtoken",
    "api_key",
    "apikey",
    "passphrase",
    "session_id",
    "sessionid",
    "private_key",
    "privatekey",
    "cookie",
    "token",
  ];
  let mut out = String::with_capacity(input.len());
  let lower = input.to_ascii_lowercase();
  let bytes = input.as_bytes();
  let mut i = 0usize;
  while i < bytes.len() {
    let mut matched_end = None;
    for key in SECRET_KEYS {
      if lower[i..].starts_with(key) {
        let before_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        let after_idx = i + key.len();
        let after_ok = after_idx < bytes.len()
          && !(bytes[after_idx].is_ascii_alphanumeric() || bytes[after_idx] == b'_');
        if before_ok && after_ok {
          let mut k = after_idx;
          if k < bytes.len() && (bytes[k] == b'"' || bytes[k] == b'\'') {
            k += 1;
          }
          while k < bytes.len() && bytes[k] == b' ' {
            k += 1;
          }
          if k < bytes.len() && (bytes[k] == b'=' || bytes[k] == b':') {
            k += 1;
            while k < bytes.len() && bytes[k] == b' ' {
              k += 1;
            }
            if k < bytes.len() {
              if bytes[k] == b'"' || bytes[k] == b'\'' {
                out.push_str(&input[i..k]);
                let q = bytes[k];
                out.push(q as char);
                let mut v = k + 1;
                while v < bytes.len() && bytes[v] != q && bytes[v] != b'\n' && bytes[v] != b'\r' {
                  if bytes[v] == b'\\' && v + 1 < bytes.len() {
                    v += 1 + input[v + 1..].chars().next().map_or(0, char::len_utf8);
                  } else {
                    v += 1;
                  }
                }
                out.push_str("<REDACTED>");
                if v < bytes.len() && bytes[v] == q {
                  out.push(q as char);
                  v += 1;
                }
                matched_end = Some(v);
              } else if bytes[k] != b'<' {
                let mut v = k;
                while v < bytes.len()
                  && !bytes[v].is_ascii_whitespace()
                  && !matches!(bytes[v], b',' | b';' | b'&' | b'"' | b'\'' | b'}' | b')')
                {
                  v += 1;
                }
                if v > k {
                  out.push_str(&input[i..k]);
                  out.push_str("<REDACTED>");
                  matched_end = Some(v);
                }
              }
            }
          }
        }
        if matched_end.is_some() {
          break;
        }
      }
    }
    if let Some(next_i) = matched_end {
      i = next_i;
      continue;
    }
    let ch = input[i..].chars().next().unwrap();
    out.push(ch);
    i += ch.len_utf8();
  }
  out
}

fn redact_url_creds_emails_paths_phones(input: &str) -> String {
  let mut out = String::with_capacity(input.len());
  let bytes = input.as_bytes();
  let mut i = 0usize;
  while i < bytes.len() {
    if input[i..].starts_with("://") {
      out.push_str("://");
      let rest_start = i + 3;
      let mut end_authority = rest_start;
      while end_authority < bytes.len()
        && !bytes[end_authority].is_ascii_whitespace()
        && !matches!(bytes[end_authority], b'/' | b'?' | b'#' | b'"' | b'\'')
      {
        end_authority += 1;
      }
      let authority = &input[rest_start..end_authority];
      if let Some(at_pos) = authority.rfind('@') {
        if authority[..at_pos].contains(':') {
          out.push_str("<REDACTED_CRED>@");
          out.push_str(&authority[at_pos + 1..]);
          i = end_authority;
          continue;
        }
      }
      i = rest_start;
      continue;
    }

    let mut path_redacted = false;
    for prefix in ["/Users/", "/home/", "C:\\Users\\", "c:\\Users\\"] {
      if input[i..].starts_with(prefix) {
        let mut j = i + prefix.len();
        let start_name = j;
        while j < bytes.len()
          && !bytes[j].is_ascii_whitespace()
          && !matches!(bytes[j], b'/' | b'\\' | b'"' | b'\'' | b':' | b')' | b',')
        {
          j += 1;
        }
        if j > start_name {
          out.push_str(prefix);
          out.push_str("<USER>");
          i = j;
          path_redacted = true;
          break;
        }
      }
    }
    if path_redacted {
      continue;
    }

    if bytes[i] == b'@' && !out.is_empty() {
      let out_bytes = out.as_bytes();
      let mut local_start = out_bytes.len();
      while local_start > 0 && is_email_char(out_bytes[local_start - 1]) {
        local_start -= 1;
      }
      let mut dom_end = i + 1;
      let mut has_dot = false;
      while dom_end < bytes.len()
        && (bytes[dom_end].is_ascii_alphanumeric() || matches!(bytes[dom_end], b'.' | b'-'))
      {
        if bytes[dom_end] == b'.' {
          has_dot = true;
        }
        dom_end += 1;
      }
      if local_start < out_bytes.len() && has_dot && dom_end > i + 3 {
        out.truncate(local_start);
        out.push_str("<REDACTED_EMAIL>");
        i = dom_end;
        continue;
      }
    }

    if bytes[i] == b'1'
      && i + 11 <= bytes.len()
      && (i == 0 || !bytes[i - 1].is_ascii_digit())
      && (i + 11 == bytes.len() || !bytes[i + 11].is_ascii_digit())
      && (b'3'..=b'9').contains(&bytes[i + 1])
      && bytes[i + 2..i + 11].iter().all(|b| b.is_ascii_digit())
    {
      out.push_str("<REDACTED_PHONE>");
      i += 11;
      continue;
    }

    let ch = input[i..].chars().next().unwrap();
    out.push(ch);
    i += ch.len_utf8();
  }
  out
}

pub fn sanitize_diagnostic_text(input: &str) -> String {
  let mut lines_out = Vec::new();
  for line in input.lines() {
    let step1 = redact_header_lines(line);
    let step2 = redact_prefixed_tokens(&step1);
    let step3 = redact_kv_secrets(&step2);
    let step4 = redact_url_creds_emails_paths_phones(&step3);
    lines_out.push(step4);
  }
  lines_out.join("\n")
}

pub fn init(app_data_dir: PathBuf) {
  let _ = app_data_dir;
}

pub fn get_install_id() -> String {
  String::new()
}

pub fn set_telemetry_enabled(enabled: bool) {
  let _ = enabled;
}

pub fn is_telemetry_enabled() -> bool {
  false
}

pub fn log_event(level: &str, category: &str, message: &str) {
  let _ = (level, category, message);
}

pub fn log_account_audit(provider: &str, uuid: &str, action: &str, outcome: &str, detail: &str) {
  let _ = (provider, uuid, action, outcome, detail);
}

pub fn read_sanitized_logs(max_bytes: usize) -> (String, usize) {
  let _ = max_bytes;
  (String::new(), 0)
}

pub fn is_valid_feature_name(raw: &str) -> bool {
  let clean = raw.trim();
  (1..=64).contains(&clean.len())
    && clean
      .bytes()
      .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
}

pub fn record_feature(feature: &str) {
  let _ = feature;
}

pub fn normalized_platform_name() -> &'static str {
  if cfg!(target_os = "macos") {
    "macos"
  } else if cfg!(target_os = "windows") {
    "windows"
  } else if cfg!(target_os = "android") {
    "android"
  } else if cfg!(target_os = "ios") {
    "ios"
  } else if cfg!(target_os = "linux") {
    "linux"
  } else {
    std::env::consts::OS
  }
}

pub fn os_info_label() -> String {
  format!("{} / {}", normalized_platform_name(), std::env::consts::ARCH)
}

pub async fn flush_telemetry_once(base_url: &str, locale: &str) -> Result<usize, String> {
  let _ = (base_url, locale);
  Ok(0)
}

pub async fn submit_diagnostic_report_to_server(
  base_url: &str,
  access_token: Option<&str>,
  summary: &str,
  meta: &Value,
  logs: &str,
) -> Result<String, String> {
  let _ = (base_url, access_token, summary, meta, logs);
  Err("诊断上报已禁用，请改用本地导出".to_string())
}
