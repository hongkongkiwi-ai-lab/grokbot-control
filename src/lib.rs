//! GrokBot Control MCP — a Rust MCP server for managing a GrokBot
//! (xAI Grok-powered bot) from any MCP-capable AI client.

#[cfg(feature = "native")]
pub mod auth;
pub mod backend;
#[cfg(feature = "native")]
pub mod cli;
pub mod http_backend;
pub mod mcp;
pub mod scopes;
#[cfg(feature = "native")]
pub mod server;
pub mod state;
pub mod tools;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SERVER_NAME: &str = "grokbot-control";
pub const DEFAULT_PROTOCOL: &str = "2024-11-05";
pub const SUPPORTED_PROTOCOLS: &[&str] = &["2024-11-05", "2025-03-26", "2025-06-18"];
