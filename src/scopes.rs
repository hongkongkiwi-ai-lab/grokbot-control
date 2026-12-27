//! Shared OAuth/API-key scope helpers used by both native and WASM builds.

pub const SCOPE_READ: &str = "read";
pub const SCOPE_CHAT: &str = "chat";
pub const SCOPE_ADMIN: &str = "admin";
pub const ALL_SCOPES: &[&str] = &[SCOPE_READ, SCOPE_CHAT, SCOPE_ADMIN];

pub fn parse_scopes(s: &str) -> Vec<String> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

pub fn scope_allows(granted: &[String], required: &str) -> bool {
    granted
        .iter()
        .any(|g| g == required || g == "*" || g == SCOPE_ADMIN)
}

/// Tools that mutate bot state or spend money need `chat`;
/// destructive/admin tools need `admin`; everything else is `read`.
pub fn required_scope(tool: &str) -> &'static str {
    match tool {
        "state_import"
        | "state_reset"
        | "state_restore"
        | "usage_reset"
        | "request_log_clear"
        | "memory_clear"
        | "bot_update_config"
        | "bot_safety_update"
        | "bot_set_default_model" => SCOPE_ADMIN,
        "chat"
        | "chat_batch"
        | "chat_stream"
        | "model_compare"
        | "conversation_send"
        | "conversation_create"
        | "conversation_add_message"
        | "image_generate"
        | "image_understand"
        | "audio_transcribe"
        | "audio_speak"
        | "video_generate"
        | "web_search"
        | "x_search"
        | "task_run"
        | "routines"
        | "text_summarize"
        | "text_translate"
        | "template_render" => SCOPE_CHAT,
        _ if tool.ends_with("_create")
            || tool.ends_with("_update")
            || tool.ends_with("_delete")
            || tool.ends_with("_store")
            || tool.ends_with("_add")
            || tool.contains("_set_")
            || tool.ends_with("_activate")
            || tool.ends_with("_duplicate")
            || tool.ends_with("_import")
            || tool.ends_with("_fork")
            || tool.ends_with("_clear")
            || tool.ends_with("_rename") =>
        {
            SCOPE_CHAT
        }
        _ => SCOPE_READ,
    }
}
