//! Tailscale MCP server, CLI, configuration, and API integration.

pub mod app;
mod catalog;
pub mod cli;
pub mod config;
pub mod logging;
pub mod mcp;
pub mod oauth;
pub mod observability;
pub mod setup;
pub mod tailscale;
pub mod token_limit;
