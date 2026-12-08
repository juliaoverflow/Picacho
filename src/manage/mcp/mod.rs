//! Picacho as a Model Context Protocol server (`picacho mcp`, see
//! `display::cli`): JSON-RPC 2.0 over standard input and output, a message
//! a line, for AI agents that speak MCP rather than the command line.
//!
//! Every tool is an operation of the registry (`automation::OPERATIONS`)
//! that the command line asks Picacho for, so a new operation becomes a
//! tool with no more to write: its name is the command, its input and
//! output the registry's JSON Schema, its annotations what its tier says
//! and `tools::hints` adds (`readOnlyHint`, `destructiveHint`,
//! `idempotentHint`, `openWorldHint`), and its result's
//! `structuredContent` the data the command line's envelope carries. A
//! call is asked as the socket's `Asked` from `Client::Mcp`, so Settings'
//! tier for programs, the organization's `DisableMcp`, the lock and Agent
//! Activity hold for it as for any program; a long call's progress frames
//! become `notifications/progress` where it asked for them
//! (`progress::Tracker`). `--read-only` offers only what changes nothing,
//! and refuses anything else.
//!
//! Beside the tools: resources (`picacho://accounts`, a message, a
//! conversation, upcoming events, today's digest), read through the same
//! operations; prompts for common workflows (triage, summing up a
//! conversation, a reply drafted, a meeting prepared), which embed what
//! they concern; and risky changes confirmed with the person through the
//! client (MCP elicitation) before they're done (`confirm`).
//!
//! What asks Picacho is the caller's (`server::Picacho`): the command line
//! gives one that keeps a session with the Picacho running on the profile,
//! or becomes that Picacho, as `picacho session` does. Nothing here writes
//! to standard output but the protocol: the command line points the
//! process's own standard output at standard error before serving.
//!
//! - `jsonrpc`: messages read (strictly, bounded) and written.
//! - `tools`: the tools, their hints and schemas, calls turned into
//!   requests and answers into results.
//! - `resources`: the resources and templates, URIs read strictly.
//! - `prompts`: the workflows, their arguments and messages.
//! - `confirm`: which changes are confirmed, and how the person is asked.
//! - `progress`: progress frames as MCP notifications.
//! - `server`: the protocol's methods, calls answered at once on threads
//!   of their own (bounded), cancellation.
pub mod confirm;
pub mod jsonrpc;
pub mod progress;
pub mod prompts;
pub mod resources;
pub mod server;
pub mod tools;

// The command line's (`picacho mcp`): phones have none.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(unused_imports))]
pub use confirm::Confirm;
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(unused_imports))]
pub use server::{Config, Picacho, serve};

/// The MCP versions this server speaks, newest first.
pub const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// The MCP version agreed with the client (`initialize`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version(&'static str);

impl Version {
    pub const LATEST: Version = Version(VERSIONS[0]);
    pub const OLDEST: Version = Version(VERSIONS[VERSIONS.len() - 1]);

    /// The version to answer a client asking for `asked` with: the same
    /// where this server speaks it, else the newest (the client then
    /// decides whether it can go on).
    pub fn negotiate(asked: Option<&str>) -> Self {
        asked
            .and_then(|asked| VERSIONS.iter().find(|v| **v == asked))
            .map_or(Self::LATEST, |v| Version(v))
    }

    pub fn name(self) -> &'static str {
        self.0
    }

    /// Tool annotations, and progress notifications' `message`
    /// (2025-03-26 on). The versions are dates, which sort as text.
    pub fn has_annotations(self) -> bool {
        self.0 >= "2025-03-26"
    }

    /// Tools' `title` and `outputSchema`, and results'
    /// `structuredContent` (2025-06-18 on).
    pub fn has_structured_content(self) -> bool {
        self.0 >= "2025-06-18"
    }

    /// The server asking the client for the person's answer
    /// (`elicitation/create`, 2025-06-18 on).
    pub fn has_elicitation(self) -> bool {
        self.0 >= "2025-06-18"
    }

    /// Elicitation's `mode` (`form` or `url`, 2025-11-25 on).
    pub fn has_elicitation_modes(self) -> bool {
        self.0 >= "2025-11-25"
    }
}

#[cfg(test)]
#[path = "conformance_tests.rs"]
mod conformance;

#[cfg(test)]
#[path = "security_tests.rs"]
mod security;
