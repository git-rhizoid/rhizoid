//! The graph and its status, assemble, send-back, pins, follow and cuttings, the per-fork metadata type, and the
//! outbound ports for Rhizoid - no CLI, no argv. See `crates/rhizoid-cli` for the boundary that
//! actually talks to a person or a shell.

pub mod assemble;
pub mod candidate;
pub mod cutting;
pub mod edges;
pub mod finding;
pub mod follow;
pub mod graph;
pub mod held;
pub mod integration;
pub mod local_patch;
pub mod lock_removals;
pub mod module;
pub mod pattern;
pub mod pins;
pub mod ports;
pub mod repos;
pub mod sendback;
pub mod share;
pub mod status;
pub mod text;

pub use finding::{drift_count, summary, Check, Finding, Verdict};
pub use graph::{Graph, RepoName};
pub use integration::{integration_status, IntegrationReads, Worktree};
pub use module::ModuleMetadata;
pub use module::ModuleOrigin;
pub use ports::{
    BranchSource, CommandPort, FormatPatch, GitHubPort, GitPort, MergeOutcome, MergeResult,
    PortError, RebaseResult,
};
pub use repos::{Level, RefRead, RepoError, Repos};
pub use status::status;
