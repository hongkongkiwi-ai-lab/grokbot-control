# Pure-WASM Cloudflare Worker (`grokbot-control`)

This directory builds a pure `wasm32-unknown-unknown` Cloudflare Worker exposing all GrokBot Control MCP tools, resources, and prompts over stateless Streamable HTTP MCP (`POST /mcp`, `POST /`, `GET /health`).

## Build and Deploy

```bash
cd worker
./build.sh

# Optional: configure live xAI API key (defaults to deterministic offline mock when unset)
npx wrangler secret put XAI_API_KEY

# Optional: protect /mcp with Bearer / X-API-Key auth
npx wrangler secret put MCP_API_KEY

npx wrangler deploy
```

## Environment Variables / Secrets

| Name | Required | Purpose |
| --- | --- | --- |
| `XAI_API_KEY` | Optional | xAI API key for live Grok API calls (defaults to `mock` backend when unset) |
| `GROKBOT_BACKEND` | No | `auto` (default), `live`, or `mock` |
| `XAI_BASE_URL` | No | Override xAI API base URL (default: `https://api.x.ai/v1`) |
| `MCP_API_KEY` | No | Require `Authorization: Bearer <key>` or `X-API-Key: <key>` (`GROKBOT_MCP_API_KEY` and `MCP_AUTH_TOKEN` also accepted) |

## Notes

- Each Cloudflare Worker request runs with an in-memory `Store::in_memory()` (stateless per request).
- Background async jobs (`chat_async`, `job_wait`) and cron scheduling (`scheduler_loop`) require the native binary.
