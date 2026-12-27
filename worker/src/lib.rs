//! Pure-WASM Cloudflare Worker exposing GrokBot Control MCP tools, resources,
//! and prompts over stateless Streamable HTTP MCP (`/mcp`, `/`, `/health`).

use anyhow::{anyhow, Result};
use async_trait::async_trait;
use grokbot_control::backend::{GrokBackend, MockBackend, XaiHttpBackend};
use grokbot_control::http_backend::{HttpBackend, HttpMethod, HttpResponse};
use grokbot_control::mcp;
use grokbot_control::state::Store;
use grokbot_control::tools::Ctx;
use grokbot_control::{SERVER_NAME, VERSION};
use serde_json::{json, Value};
use std::sync::Arc;
use worker::{event, Context, Env, Fetch, Headers, Method, Request, RequestInit, Response};

#[derive(Clone, Default)]
struct WorkerHttpClient;

#[async_trait]
impl HttpBackend for WorkerHttpClient {
    async fn request(
        &self,
        method: HttpMethod,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> Result<HttpResponse> {
        let url = url.to_string();
        let headers: Vec<(String, String)> = headers
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        let body = body.map(|b| b.to_vec());

        // Workers fetch uses !Send JS futures; run on the isolate's local
        // executor and hand the result back over a Send channel.
        let (sender, receiver) = futures::channel::oneshot::channel();
        wasm_bindgen_futures::spawn_local(async move {
            let result = request_inner(method, &url, &headers, body.as_deref()).await;
            let _ = sender.send(result);
        });
        receiver
            .await
            .map_err(|_| anyhow!("worker fetch task cancelled"))?
    }
}

async fn request_inner(
    method: HttpMethod,
    url: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
) -> Result<HttpResponse> {
    let request_headers = Headers::new();
    for (k, v) in headers {
        request_headers
            .set(k, v)
            .map_err(|e| anyhow!("setting header {k}: {e}"))?;
    }

    let worker_method = match method {
        HttpMethod::Get => Method::Get,
        HttpMethod::Post => Method::Post,
        HttpMethod::Delete => Method::Delete,
    };

    let mut init = RequestInit::new();
    init.with_method(worker_method)
        .with_headers(request_headers);
    if let Some(bytes) = body {
        let arr = worker::js_sys::Uint8Array::from(bytes);
        init.with_body(Some(arr.into()));
    }

    let request = Request::new_with_init(url, &init)
        .map_err(|e| anyhow!("building request to {url}: {e}"))?;
    let mut response = Fetch::Request(request)
        .send()
        .await
        .map_err(|e| anyhow!("fetching {url}: {e}"))?;
    let status = response.status_code();
    let bytes = response
        .bytes()
        .await
        .map_err(|e| anyhow!("reading body from {url}: {e}"))?;
    Ok(HttpResponse {
        status,
        body: bytes,
    })
}

fn env_var(env: &Env, key: &str) -> Option<String> {
    env.var(key)
        .ok()
        .map(|v| v.to_string())
        .or_else(|| env.secret(key).ok().map(|v| v.to_string()))
        .filter(|v| !v.trim().is_empty())
}

fn ctx_from_env(env: &Env) -> Result<Ctx> {
    let backend_mode = env_var(env, "GROKBOT_BACKEND").unwrap_or_else(|| "auto".to_string());
    let api_key = env_var(env, "XAI_API_KEY");
    let base_url = env_var(env, "XAI_BASE_URL");

    let backend: Arc<dyn GrokBackend> = match backend_mode.as_str() {
        "mock" => Arc::new(MockBackend),
        "live" => {
            let key =
                api_key.ok_or_else(|| anyhow!("GROKBOT_BACKEND=live requires XAI_API_KEY"))?;
            Arc::new(XaiHttpBackend::new(key, base_url, WorkerHttpClient)?)
        }
        _ => match api_key {
            Some(key) => Arc::new(XaiHttpBackend::new(key, base_url, WorkerHttpClient)?),
            None => Arc::new(MockBackend),
        },
    };

    Ok(Ctx::new(Store::in_memory(), backend))
}

fn cors(mut response: Response) -> worker::Result<Response> {
    let headers = response.headers_mut();
    headers.set("Access-Control-Allow-Origin", "*")?;
    headers.set(
        "Access-Control-Allow-Headers",
        "Content-Type, Authorization, X-API-Key, Mcp-Session-Id",
    )?;
    headers.set("Access-Control-Allow-Methods", "GET, POST, OPTIONS")?;
    headers.set("Access-Control-Expose-Headers", "Mcp-Session-Id")?;
    Ok(response)
}

fn json_response(value: &Value) -> worker::Result<Response> {
    cors(Response::from_json(value)?)
}

fn authorized(req: &Request, env: &Env) -> bool {
    let expected = ["MCP_API_KEY", "GROKBOT_MCP_API_KEY", "MCP_AUTH_TOKEN"]
        .iter()
        .find_map(|name| env_var(env, name));
    let Some(expected) = expected else {
        return true;
    };

    let bearer = req
        .headers()
        .get("Authorization")
        .ok()
        .flatten()
        .and_then(|value| value.strip_prefix("Bearer ").map(str::to_string));
    let api_key = req.headers().get("X-API-Key").ok().flatten();

    bearer.is_some_and(|v| constant_time_eq(v.as_bytes(), expected.as_bytes()))
        || api_key.is_some_and(|v| constant_time_eq(v.as_bytes(), expected.as_bytes()))
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (l, r) in left.iter().zip(right.iter()) {
        diff |= l ^ r;
    }
    diff == 0
}

async fn handle_rpc(mut req: Request, env: &Env) -> worker::Result<Response> {
    let body: Value = match req.json().await {
        Ok(payload) => payload,
        Err(error) => {
            return json_response(&json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {error}") }
            }));
        }
    };

    let ctx = match ctx_from_env(env) {
        Ok(ctx) => ctx,
        Err(error) => {
            return json_response(&json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32603, "message": format!("Backend configuration error: {error}") }
            }));
        }
    };

    if let Some(batch) = body.as_array() {
        let mut responses = Vec::with_capacity(batch.len());
        for item in batch {
            if let Some(resp) = mcp::handle(&ctx, item).await {
                responses.push(resp);
            }
        }
        if responses.is_empty() {
            return cors(Response::empty()?.with_status(202));
        }
        return json_response(&Value::Array(responses));
    }

    match mcp::handle(&ctx, &body).await {
        Some(resp) => json_response(&resp),
        None => cors(Response::empty()?.with_status(202)),
    }
}

#[event(fetch)]
async fn main(req: Request, env: Env, _ctx: Context) -> worker::Result<Response> {
    let path = req.path();
    if req.method() == Method::Options {
        return cors(Response::empty()?.with_status(204));
    }

    if path == "/health" {
        let live = env_var(&env, "XAI_API_KEY").is_some()
            && env_var(&env, "GROKBOT_BACKEND").as_deref() != Some("mock");
        return json_response(&json!({
            "status": "ok",
            "service": SERVER_NAME,
            "version": VERSION,
            "backend": if live { "xai-live" } else { "mock" },
            "transport": "streamable-http",
            "runtime": "cloudflare-workers"
        }));
    }

    if path != "/mcp" && path != "/" && !path.starts_with("/mcp/") {
        return cors(Response::error("Not found", 404)?);
    }

    if req.method() != Method::Post {
        return cors(Response::error("Use POST for Streamable HTTP MCP", 405)?);
    }

    if !authorized(&req, &env) {
        return cors(Response::error("Unauthorized", 401)?);
    }

    handle_rpc(req, &env).await
}
