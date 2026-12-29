const APP_COMMANDS: &[&str] = &[
  "get_manager_state",
  "mark_manager_ui_painted",
  "select_provider",
  "add_account",
  "rename_account",
  "test_account_proxy",
  "check_ip_purity",
  "update_relay_proxy_settings",
  "fetch_subscription_nodes",
  "check_accounts_proxy_health",
  "save_proxy_pool",
  "rotate_account_proxy_session",
  "delete_proxy_pool",
  "test_proxy_pool",
  "copy_account_cookie",
  "import_account_cookies",
  "start_cue_browser_login",
  "import_cue_token_or_cookies",
  "refresh_cue_account_status",
  "sync_cue_agents",
  "select_cue_agent",
  "save_cue_custom_role",
  "delete_cue_custom_role",
  "logout_cue_account",
  "start_xiaodou_qr_login",
  "poll_xiaodou_qr_login",
  "logout_xiaodou_account",
  "start_dot_browser_login",
  "cancel_dot_browser_login",
  "complete_dot_oauth_callback",
  "logout_dot_account",
  "start_gemini_browser_login",
  "cancel_gemini_browser_login",
  "send_xiaodou_sms_code",
  "login_xiaodou_sms_code",
  "open_xiaodou_sso_login",
  "check_xiaodou_login_status",
  "cancel_cue_browser_waiting",
  "reopen_hark_browser_login",
  "cancel_hark_browser_waiting",
  "send_cue_direct_message",
  "clear_cue_direct_chat",
  "set_account_lightweight_chat",
  "prewarm_account",
  "batch_set_lightweight_chat",
  "send_direct_message",
  "resolve_direct_approval",
  "clear_direct_chat",
  "cancel_direct_message",
  "retry_direct_message",
  "export_chat_markdown",
  "set_protocol_capture_enabled",
  "export_protocol_capture",
  "remove_account",
  "batch_remove_accounts",
  "reorder_accounts",
  "batch_set_account_group",
  "rename_account_group",
  "reorder_providers",
  "reorder_group_chats",
  "reload_account",
  "clear_account_data",
  "clear_account_video_cooldown",
  "set_user_avatar",
  "record_client_diagnostic_log",
  "build_diagnostic_preview",
  "export_diagnostic_bundle",
  "submit_diagnostic_report",
  "read_clipboard_image",
  "convert_heic_to_jpeg",
  "get_desktop_queue_status",
  "reveal_downloaded_file",
  "pick_download_directory",
  "switch_account",
  "set_modal_active",
  "focus_manager_webview",
  "open_muse_network_url",
  "set_ui_zoom",
  "set_desktop_drawer_open",
  "set_desktop_resizing",
  "set_desktop_left_pane_width",
  "set_app_theme",
  "set_app_language",
  "open_official_site",
  "resolve_uuid_conflict",
  "dismiss_notice",
  "trigger_quota_sync",
  "update_app_settings",
  "translate_text",
  "test_reply_notification",
  "switch_direct_chat_topic",
  "delete_direct_chat_topic",
  "save_prompt_template",
  "delete_prompt_template",
  "upsert_note",
  "delete_note",
  "export_note_markdown",
  "set_ai_note_access",
  "resolve_ai_note_action",
  "undo_ai_note_action",
  "add_custom_provider",
  "delete_custom_provider",
  "update_webdav_auto_sync",
  "update_cloud_sync_config",
  "export_cloud_sync_config_qr",
  "import_cloud_sync_config_uri",
  "select_group_chat",
  "create_group_chat",
  "update_group_chat",
  "delete_group_chat",
  "upsert_group_task_card",
  "update_group_task_card_status",
  "delete_group_task_card",
  "save_group_relay_template",
  "delete_group_relay_template",
  "send_group_message",
  "retry_group_message",
  "resolve_group_approval",
  "load_cached_media",
  "load_chat_history",
  "save_cached_media_to_downloads",
  "save_media_url_to_downloads",
  "stage_dropped_attachment_chunk",
  "apply_studio_workflow_from_chat",
  "sync_group_message_reply",
  "clear_group_messages",
  "start_group_new_topic",
  "update_group_knowledge",
  "append_group_shared_context",
  "upsert_external_agent",
  "delete_external_agent",
  "update_group_workflow",
  "reset_group_thread_binding",
  "get_site_adapters",
  "save_site_adapter_overrides",
  "reset_site_adapter_overrides",
  "check_for_updates",
  "download_and_install_update",
  "apply_frontend_hot_update",
  "rollback_frontend_hot_update",
  "get_community_qr",
  "get_special_thanks",
  "get_sponsors",
  "get_announcements",
  "get_current_lottery",
  "get_my_wins",
  "claim_lottery_win",
  "join_lottery",
  "send_account_email_code",
  "bind_account_email",
  "get_server_turnstile_config",
  "record_telemetry_feature",
  "window_control",
  "open_external_url",
  "export_sync_bundle",
  "import_sync_bundle",
  "start_lan_sync_share",
  "start_relay_sync_share",
  "stop_lan_sync_share",
  "pull_lan_sync_share",
  "scan_sync_qr_code",
  "test_webdav_sync",
  "push_webdav_sync",
  "pull_webdav_sync",
  "test_cloud_sync",
  "push_cloud_sync",
  "pull_cloud_sync",
  "self_hosted_sync_auth",
  "self_hosted_sync_list_devices",
  "self_hosted_sync_revoke_device",
  "self_hosted_sync_logout",
  "self_hosted_sync_pull_events_now",
  "account_auth",
  "account_change_password",
  "account_send_password_reset_code",
  "account_confirm_password_reset",
  "reset_cloud_e2ee_passphrase",
  "account_refresh_profile",
  "account_list_devices",
  "account_revoke_device",
  "account_logout",
  "get_browser_bridge_status",
  "update_browser_bridge_config",
  "open_browser_extension_dir",
  "get_im_channel_statuses",
  "save_im_channel",
  "delete_im_channel",
  "start_wechat_ilink_qr_login",
  "poll_wechat_ilink_qr_login",
  "fetch_openai_models",
  "check_desktop_control_permissions",
  "open_desktop_permission_settings",
  "update_computer_use_settings",
  "stop_desktop_control",
  "resolve_desktop_approval",
  "get_local_mcp_status",
  "update_local_mcp_server",
  "upsert_mcp_server",
  "delete_mcp_server",
  "test_mcp_server",
  "pick_local_attachment_files",
  "stop_group_relay",
];

fn main() {
  ensure_extension_icons();
  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if matches!(arch.as_str(), "aarch64" | "x86_64") {
      println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
  }
  println!("cargo:rustc-check-cfg=cfg(has_local_extensions)");
  let attributes = tauri_build::Attributes::new()
    .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS));

  tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
fn crc32(bytes: &[u8]) -> u32 {
  let mut crc = 0xFFFF_FFFFu32;
  for &b in bytes {
    crc ^= b as u32;
    for _ in 0..8 {
      crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
    }
  }
  !crc
}
fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
  out.extend_from_slice(&(data.len() as u32).to_be_bytes());
  out.extend_from_slice(kind);
  out.extend_from_slice(data);
  let mut crc_data = kind.to_vec();
  crc_data.extend_from_slice(data);
  out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}
fn solid_png(size: u32) -> Vec<u8> {
  // raw scanlines: filter 0 + RGBA orange pixels
  let mut raw = Vec::new();
  for _ in 0..size {
    raw.push(0u8);
    for _ in 0..size { raw.extend_from_slice(&[255, 122, 26, 255]); }
  }
  // zlib stream with stored (uncompressed) deflate blocks + adler32
  let mut idat = vec![0x78u8, 0x01];
  let mut chunks = raw.chunks(65535).peekable();
  while let Some(c) = chunks.next() {
    idat.push(if chunks.peek().is_none() { 1 } else { 0 });
    idat.extend_from_slice(&(c.len() as u16).to_le_bytes());
    idat.extend_from_slice(&(!(c.len() as u16)).to_le_bytes());
    idat.extend_from_slice(c);
  }
  let (mut a, mut b) = (1u32, 0u32);
  for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
  idat.extend_from_slice(&((b << 16) | a).to_be_bytes());
  let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];
  let mut ihdr = Vec::new();
  ihdr.extend_from_slice(&size.to_be_bytes());
  ihdr.extend_from_slice(&size.to_be_bytes());
  ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
  png_chunk(&mut png, b"IHDR", &ihdr);
  png_chunk(&mut png, b"IDAT", &idat);
  png_chunk(&mut png, b"IEND", &[]);
  png
}
fn ensure_extension_icons() {
  let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../browser-extension/icons");
  let _ = std::fs::create_dir_all(&dir);
  for size in [32u32, 64, 128] {
    let p = dir.join(format!("{size}.png"));
    if !p.exists() { let _ = std::fs::write(&p, solid_png(size)); }
  }
}
