// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-kernel`
//!
//! Architecture-agnostic `#![no_std]` + `alloc` core of KlastOS:
//! - Address-sorted coalescing free-list heap allocator ([`allocator`])
//! - Pure message-passing [`Actor`] model with zero POSIX/shared-memory legacy ([`actor`])
//! - Cooperative single-core round-robin [`Scheduler`] ([`scheduler`])

#![no_std]
#![deny(missing_docs)]

extern crate alloc;

pub mod actor;
pub mod allocator;
pub mod scheduler;

pub use actor::{
    Actor, ActorId, ActorSummary, Context, DirectoryEntry, Message, SendError, TelemetryQuery,
    TelemetryReport,
};
pub use allocator::{FreeListAllocator, GlobalHeap, HeapStats, KERNEL_HEAP, heap_stats, init_heap};
pub use scheduler::{DEFAULT_INBOX_CAPACITY, Scheduler};
