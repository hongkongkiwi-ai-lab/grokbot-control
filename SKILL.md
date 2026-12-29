---
name: grokbot-control
description: Manage GrokBot (xAI Grok) — chat, conversations, personas, templates, memory, documents, tasks, safety, usage — via CLI or MCP.
license: MIT
---

# GrokBot Control (`grokbot-control`)

Rust CLI, MCP server (stdio / Streamable HTTP / legacy SSE), and Cloudflare Worker for managing GrokBot (xAI Grok) — profiles, multi-bot routing, conversations, personas, prompt templates, persistent memory, documents, scheduled tasks/routines, safety policies, usage/cost tracking, media tools, and state backups.

## Installation

```bash
cargo install --git https://github.com/hongkongkiwi/grokbot-control-mcp --locked
```

Or build from source:

```bash
git clone https://github.com/hongkongkiwi/grokbot-control-mcp
cd grokbot-control-mcp
cargo build --release
# Binary: ./target/release/grokbot-control
```

## Configuration & Environment Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `XAI_API_KEY` | Live mode | unset | xAI API key. When unset and not logged in via OAuth, `auto` falls back to the deterministic `mock` backend. |
| `XAI_BASE_URL` | Optional | `https://api.x.ai/v1` | xAI API base URL override. |
| `GROKBOT_BACKEND` | Optional | `auto` | Backend selection: `auto`, `live` (fail fast without key/OAuth), or `mock` (offline deterministic). |
| `GROKBOT_CREDENTIAL` | Optional | unset | Explicit credential override. |
| `GROKBOT_STATE_FILE` | Optional | `~/.local/share/grokbot-control/state.json` | Persistent JSON state file path. |
| `GROKBOT_PROFILE` | Optional | unset | Named profile isolating state under `~/.local/share/grokbot-control/profiles/<name>/`. |
| `GROKBOT_TRANSPORT` | Optional | `stdio` | MCP transport: `stdio`, `http`, `sse`, or `all`. |
| `GROKBOT_HTTP_ADDR` | Optional | `127.0.0.1:8080` | HTTP/SSE listen address. |
| `MCP_AUTH_TOKEN` | Optional | unset | Bearer token required for HTTP/SSE MCP endpoints. |
| `GROKBOT_CONFIG_DIR` | Optional | `~/.config/grokbot-control` | Config directory override. |
| `GROKBOT_AUTH_FILE` | Optional | `<config_dir>/auth.json` | OAuth token storage path. |
| `GROK_EMBED_MODEL` | Optional | `mock-embed-32` | Embedding model for `embed_text` / `semantic_search`. |
| `GROK_OAUTH_ISSUER` / `GROK_OAUTH_CLIENT_ID` / `GROK_OAUTH_SCOPE` | Optional | defaults | OAuth issuer, client ID, and scope overrides (`GROKBOT_OAUTH_CLIENT_ID` also supported). |
| `GROK_OAUTH_AUTHORIZE_URL` / `GROK_OAUTH_TOKEN_URL` / `GROK_OAUTH_DEVICE_URL` | Optional | discovery | Explicit OAuth endpoint overrides. |

OAuth login commands:

```bash
grokbot-control login                 # Browser OAuth (PKCE)
grokbot-control login --device        # Headless device flow
grokbot-control whoami                # Show active login / credential status
grokbot-control logout                # Remove stored OAuth tokens
```

## CLI Usage

Binary name: `grokbot-control`. Every MCP tool is directly callable as a CLI subcommand (`run <tool>`), with hyphens and underscores interchangeable. Output is JSON on stdout.

```bash
# List all 112 tools
grokbot-control tools --plain

# Diagnostics and profile
grokbot-control status
grokbot-control run diagnostics
grokbot-control run bot_get_profile

# One-shot chat
grokbot-control chat "tell me a joke"
grokbot-control run chat --prompt "hello" --temperature 0.2

# Conversations, personas, memory
grokbot-control run conversation-create --title "Release help"
grokbot-control run conversation_send --id <id> --content "hi"
grokbot-control run persona_list
grokbot-control run memory_store --key owner --value Andy --tags person,admin
grokbot-control run memory_recall --args '{"key":"owner"}'

# Global flags before subcommand
grokbot-control --state-file /path/state.json --backend mock run chat --prompt hi
```

Argument passing: `--flag value`, `--flag=false` for booleans, `--variables '{"name":"Ada"}'` for JSON objects/arrays, or `--args '{...}'` for a full JSON argument object.

## MCP Server Usage

### Stdio (default)

```bash
grokbot-control
```

Example MCP client config:

```json
{
  "mcpServers": {
    "grokbot-control": {
      "command": "grokbot-control",
      "args": []
    }
  }
}
```

### Streamable HTTP / Legacy SSE

```bash
grokbot-control --transport http --http-addr 127.0.0.1:8080 --auth-token my-secret
grokbot-control --transport all --http-addr 127.0.0.1:8080 --auth-token my-secret
```

Example HTTP client config:

```json
{
  "mcpServers": {
    "grokbot-control": {
      "type": "http",
      "url": "http://127.0.0.1:8080/mcp",
      "headers": {
        "Authorization": "Bearer <MCP_AUTH_TOKEN>"
      }
    }
  }
}
```

### Cloudflare Worker

`worker/` provides a pure-WASM Cloudflare Worker exposing all GrokBot Control MCP tools, resources, and prompts over stateless Streamable HTTP (`POST /mcp`, `POST /`, `GET /health`):

```bash
cd worker && ./build.sh
npx wrangler secret put XAI_API_KEY   # optional; defaults to mock backend
npx wrangler secret put MCP_API_KEY   # optional bearer auth
npx wrangler deploy
```

## Tools

All 112 MCP tools defined in `src/tools.rs`:

- **Bot & Profile**: `bot_get_profile`, `bot_update_config`, `bot_list_models`, `bot_provider_status`, `bot_test_connection`, `bot_get_model`, `bot_set_default_model`, `bot_status`, `bot_stop`, `list_bots`, `create_bot`, `update_bot`, `delete_bot`, `activate_bot`
- **Chat, Jobs & Text**: `chat`, `chat_batch`, `chat_async`, `chat_stream`, `job_status`, `job_wait`, `job_list`, `model_compare`, `token_count`, `text_summarize`, `text_translate`
- **Conversations**: `conversation_create`, `conversation_list`, `conversation_get`, `conversation_send`, `conversation_add_message`, `conversation_message_edit`, `conversation_message_delete`, `conversation_fork`, `conversation_summarize`, `conversation_export`, `conversation_delete`, `conversation_rename`, `conversation_set_flags`, `conversation_search`, `conversation_clear`, `conversation_stats`
- **Personas**: `persona_list`, `persona_create`, `persona_update`, `persona_delete`, `persona_activate`, `persona_duplicate`, `persona_export`, `persona_import`, `persona_prompt_history`, `persona_rollback`, `persona_ab_test`
- **Templates**: `template_list`, `template_create`, `template_update`, `template_delete`, `template_render`, `template_duplicate`
- **Memory & Semantic Search**: `memory_store`, `memory_recall`, `memory_list`, `memory_delete`, `memory_export`, `memory_clear`, `memory_stats`, `embed_text`, `semantic_search`
- **Documents & Files**: `document_add`, `document_list`, `document_get`, `document_search`, `document_update`, `document_delete`, `file_upload`, `file_list`, `file_delete`
- **Tasks & Routines**: `task_create`, `task_list`, `task_update`, `task_set_enabled`, `task_delete`, `task_run`, `routines`
- **Bot Tools & Safety**: `bot_tools_list`, `bot_tool_set_enabled`, `bot_tool_define`, `bot_tool_defs_list`, `bot_tool_delete`, `bot_safety_get`, `bot_safety_update`
- **Search & Media**: `web_search`, `x_search`, `image_generate`, `image_understand`, `video_generate`, `audio_transcribe`, `audio_speak`
- **Usage, Logs & State**: `usage_stats`, `usage_cost`, `usage_reset`, `usage_quota`, `request_log`, `request_log_clear`, `diagnostics`, `server_info`, `state_export`, `state_import`, `state_reset`, `state_backup`, `state_validate`, `list_backups`, `state_restore`

## Safety Notes

- Prefer `state_backup` before destructive state operations.
- `state_reset`, `state_import`, and `memory_clear` require `"confirm": true`.
- Start with `diagnostics` and `bot_get_profile` before mutating configuration.
