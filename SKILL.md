---
name: grokbot-control
description: Manage GrokBot (xAI Grok bot) — chat, conversations, personas, templates, memory, documents, tasks, safety, usage — via the grokbot-control CLI or MCP tools.
license: MIT
---

# GrokBot Control

Use this skill whenever you need to operate GrokBot: talk to it, retune it, manage its conversations/personas/memory/knowledge/tasks, check its health, or back it up.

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

## Authentication and Environment Variables

| Variable | Purpose |
| --- | --- |
| `XAI_API_KEY` | Live xAI API key (when unset and not logged in, falls back to deterministic `mock` backend) |
| `GROKBOT_BACKEND` | `auto` (default), `live` (fail fast without key/OAuth), or `mock` (offline deterministic) |
| `GROKBOT_CREDENTIAL` | Credential preference: `auto`, `oauth`, or `api_key` |
| `XAI_BASE_URL` | Override xAI API base URL (default: `https://api.x.ai/v1`) |
| `GROKBOT_STATE_FILE` | State JSON file path (default: `~/.local/share/grokbot-control/state.json`) |
| `GROKBOT_PROFILE` | Named profile isolating state under `~/.local/share/grokbot-control/profiles/<name>/` |
| `GROKBOT_TRANSPORT` | MCP transport: `stdio` (default), `http`, `sse`, or `all` |
| `GROKBOT_HTTP_ADDR` | HTTP/SSE listen address (default: `127.0.0.1:8080`) |
| `MCP_AUTH_TOKEN` | Bearer token required for HTTP/SSE MCP endpoints |

OAuth login:

```bash
grokbot-control login            # browser OAuth (PKCE)
grokbot-control login --device   # headless device flow
grokbot-control whoami           # show active login / credential status
grokbot-control logout           # remove stored OAuth tokens
```

## Way 1 — MCP tools (preferred if connected)

If `grokbot-control` tools (`bot_get_profile`, `chat`, `persona_list`, `memory_store`, etc.) are in your tool list, call them directly. Start with `diagnostics` (health) and `bot_get_profile` (current config).

MCP server configuration (`stdio`):

```json
{
  "mcpServers": {
    "grokbot-control": {
      "command": "grokbot-control",
      "args": [],
      "env": {
        "XAI_API_KEY": "..."
      }
    }
  }
}
```

HTTP/SSE server modes:

```bash
grokbot-control --transport http --http-addr 127.0.0.1:8080 --auth-token my-secret
grokbot-control --transport sse --http-addr 127.0.0.1:8080 --auth-token my-secret
grokbot-control --transport all --http-addr 127.0.0.1:8080 --auth-token my-secret
```

## Way 2 — CLI (always works from a shell)

Binary: `grokbot-control`. Every MCP tool is a CLI command — arguments are validated and coerced from the tool's own schema:

```bash
grokbot-control tools --plain                       # list all tools
grokbot-control run chat --prompt "hello" --temperature 0.2
grokbot-control run conversation-create --title "Release help"
grokbot-control run conversation_send --id <id> --content "hi"
grokbot-control run persona_list
grokbot-control run memory_store --key owner --value Andy --tags person,admin
grokbot-control run memory_recall --args '{"key":"owner"}'
grokbot-control chat tell me a joke                 # shortcut: one-shot chat
grokbot-control status                              # shortcut: diagnostics
grokbot-control doctor                              # backend + state diagnostics
grokbot-control repl                                # interactive shell
```

CLI tips:
- Hyphens and underscores are interchangeable (`conversation-create` == `conversation_create`).
- `--tags a,b` is a list, `--enabled` / `--enabled=false` is a boolean, `--variables '{"name":"Ada"}'`-style JSON works for objects/arrays, and `--args '{...}'` passes a whole JSON argument object.
- Output is JSON on stdout. A failed call prints `{"ok": false, "error": ..., "usage": ...}` and exits `1`.
- Global flags come before the subcommand: `grokbot-control --state-file /path/state.json --backend mock run chat --prompt hi`.

## Cloudflare Worker

`worker/` provides a pure-WASM Cloudflare Worker exposing all GrokBot Control MCP tools, resources, and prompts over stateless Streamable HTTP (`POST /mcp`, `POST /`, `GET /health`):

```bash
cd worker && ./build.sh
npx wrangler secret put XAI_API_KEY   # optional; defaults to mock backend
npx wrangler secret put MCP_API_KEY   # optional
npx wrangler deploy
```

## Choosing a backend

- Default `auto`: live xAI when `XAI_API_KEY` or OAuth login is configured, otherwise the offline `mock` (deterministic, free, replies are labelled `[mock grok ...]`).
- Never claim a reply is real Grok output when the backend is `mock`. Check with `run bot_provider_status` or `status` if unsure.
- `--backend live` fails fast without a key/login; `--backend mock` never networks.

## Operating playbook

1. **Orient:** `diagnostics` + `bot_get_profile` + `persona_list` before making changes.
2. **Retune:** `bot_update_config` (prompt/model/temperature/budget/rate-limit), `bot_tool_set_enabled`, `bot_safety_update`.
3. **Teach:** `memory_store`, `document_add` (+ `document_search` to verify).
4. **Schedule:** `task_create` with a cron string, `task_run` to execute now.
5. **Observe:** `usage_stats`, `usage_cost`, `request_log`, `conversation_stats`.
6. **Protect:** `state_export` before destructive work; `state_backup` writes a timestamped file; `state_reset`/`state_import`/`memory_clear` need `--confirm true` semantics (`confirm: true`). Never run them unasked.

## Guardrails

- Do not invent conversation/persona IDs — list first, then act on real IDs. Personas and templates also accept names (`--id Coder`), conversations do not.
- Do not expose or store API keys: the key comes from the environment only.
- If a tool errors with a blocked-topic message, safety settings are doing their job — report it instead of routing around it.
