//! Model Context Protocol server for CodeRadar.
//! Exposes analysis tools via JSON-RPC 2.0 over stdio for Claude Desktop and Cursor.

pub mod protocol;
pub mod server;
pub mod tools;

pub use server::McpServer;
