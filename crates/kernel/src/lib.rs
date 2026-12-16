// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-kernel`
//!
//! Architecture-agnostic `#![no_std]` + `alloc` core of KlastOS:
//! - Address-sorted coalescing free-list heap allocator ([`allocator`])
//! - Pure message-passing [`Actor`] model and window-compositor protocol ([`actor`])
//! - Cooperative single-core round-robin [`Scheduler`] with dynamic spawning ([`scheduler`])

#![no_std]
#![deny(missing_docs)]

extern crate alloc;

pub mod actor;
pub mod allocator;
pub mod scheduler;

pub use actor::{
    Actor, ActorId, ActorLifecycleState, ActorSummary, AiCmd, AiEvent, Context, DirectoryEntry,
    DrawCommand, DrawList, FirmwareBlobSummary, FirmwareStatusReport, GpioCmd, GpioEvent,
    HttpMethod, HttpRequest, HttpResponse, Message, NetStatusReport, ScriptDialogRequest,
    ScriptDialogResponse, SendError, StorageCmd, StorageEntry, StorageEvent, SystemCmd,
    TelemetryQuery, TelemetryReport, WindowId, WmAction, WmLayoutMode, WmWindowInfo,
};
pub use allocator::{FreeListAllocator, GlobalHeap, HeapStats, KERNEL_HEAP, heap_stats, init_heap};
pub use scheduler::{DEFAULT_INBOX_CAPACITY, DEFAULT_TICK_INTERVAL_US, Scheduler};
