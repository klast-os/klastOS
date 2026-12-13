// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Address-sorted coalescing free-list heap allocator for KlastOS (`#![no_std]`).
//!
//! Designed with zero external dependencies and deterministic granule alignment so
//! every allocation has **zero per-object metadata overhead** while supporting exact
//! bidirectional coalescing and live heap telemetry.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::mem::size_of;
use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicBool, Ordering};

/// Snapshot of kernel heap utilization and allocator activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeapStats {
    /// Total managed bytes in the kernel heap region.
    pub total_bytes: usize,
    /// Bytes currently allocated to live objects (including granule rounding).
    pub used_bytes: usize,
    /// Bytes currently available across free list blocks.
    pub free_bytes: usize,
    /// High-water mark of `used_bytes` since boot.
    pub peak_used_bytes: usize,
    /// Number of currently live heap allocations.
    pub active_allocations: usize,
    /// Cumulative successful `alloc` invocations since boot.
    pub total_alloc_calls: u64,
    /// Cumulative `dealloc` invocations since boot.
    pub total_dealloc_calls: u64,
    /// Current number of non-contiguous free blocks in the free list.
    pub free_fragments: usize,
}

/// Intrusive node stored at the start of every unallocated region.
#[repr(C)]
struct FreeBlock {
    size: usize,
    next: *mut FreeBlock,
}

/// Minimum allocation and split granularity (8 bytes on 32-bit, 16 bytes on 64-bit).
///
/// Because `GRANULE == size_of::<FreeBlock>()` is a power of two and every block start,
/// block size, effective alignment, and effective allocation size is rounded to a
/// multiple of `GRANULE`, any front or back split remainder is guaranteed to be either
/// `0` or `>= size_of::<FreeBlock>()`.
const GRANULE: usize = size_of::<FreeBlock>();

#[inline]
const fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

#[inline]
const fn align_down(addr: usize, align: usize) -> usize {
    addr & !(align - 1)
}

#[inline]
const fn effective_size_and_align(layout: Layout) -> (usize, usize) {
    let min_size = if layout.size() == 0 { 1 } else { layout.size() };
    let size = align_up(min_size, GRANULE);
    let align = if layout.align() < GRANULE {
        GRANULE
    } else {
        layout.align()
    };
    (size, align)
}

/// Address-sorted free-list allocator core.
pub struct FreeListAllocator {
    head: *mut FreeBlock,
    stats: HeapStats,
    initialized: bool,
}

impl Default for FreeListAllocator {
    fn default() -> Self {
        Self::new()
    }
}

impl FreeListAllocator {
    /// Creates an uninitialized allocator instance suitable for `static` placement.
    pub const fn new() -> Self {
        Self {
            head: ptr::null_mut(),
            stats: HeapStats {
                total_bytes: 0,
                used_bytes: 0,
                free_bytes: 0,
                peak_used_bytes: 0,
                active_allocations: 0,
                total_alloc_calls: 0,
                total_dealloc_calls: 0,
                free_fragments: 0,
            },
            initialized: false,
        }
    }

    /// Initializes the allocator with the contiguous memory range `[heap_start, heap_start + heap_size)`.
    ///
    /// # Safety
    /// - `heap_start..heap_start.add(heap_size)` must be valid, writable, exclusively owned RAM
    ///   for the lifetime of the kernel.
    /// - Must be called at most once before any heap allocations occur.
    pub unsafe fn init(&mut self, heap_start: *mut u8, heap_size: usize) {
        assert!(!self.initialized, "kernel heap already initialized");

        let raw_start = heap_start as usize;
        let raw_end = raw_start.saturating_add(heap_size);
        let aligned_start = align_up(raw_start, GRANULE);
        let aligned_end = align_down(raw_end, GRANULE);

        assert!(
            aligned_end > aligned_start && (aligned_end - aligned_start) >= GRANULE,
            "kernel heap region too small"
        );

        let total = aligned_end - aligned_start;
        let first_block = aligned_start as *mut FreeBlock;

        // SAFETY: `aligned_start` is aligned to `GRANULE` (>= `align_of::<FreeBlock>()`) and
        // `total >= size_of::<FreeBlock>()` within exclusively owned RAM.
        unsafe {
            first_block.write(FreeBlock {
                size: total,
                next: ptr::null_mut(),
            });
        }

        self.head = first_block;
        self.stats = HeapStats {
            total_bytes: total,
            used_bytes: 0,
            free_bytes: total,
            peak_used_bytes: 0,
            active_allocations: 0,
            total_alloc_calls: 0,
            total_dealloc_calls: 0,
            free_fragments: 1,
        };
        self.initialized = true;
    }

    /// Allocates memory satisfying `layout` using first-fit search with exact front/back splitting.
    pub fn allocate(&mut self, layout: Layout) -> Option<NonNull<u8>> {
        if !self.initialized {
            return None;
        }

        let (eff_size, eff_align) = effective_size_and_align(layout);

        let mut prev: *mut FreeBlock = ptr::null_mut();
        let mut curr: *mut FreeBlock = self.head;

        while !curr.is_null() {
            // SAFETY: `curr` points to a valid `FreeBlock` inside our managed free list.
            let (curr_size, curr_next) = unsafe { ((*curr).size, (*curr).next) };
            let block_start = curr as usize;
            let block_end = block_start + curr_size;

            let user_start = align_up(block_start, eff_align);
            if let Some(alloc_end) = user_start.checked_add(eff_size)
                && alloc_end <= block_end
            {
                let front_gap = user_start - block_start;
                let back_gap = block_end - alloc_end;

                // Splice replacement free node(s) in place of `curr`.
                let replacement_head = match (front_gap > 0, back_gap > 0) {
                    (false, false) => {
                        self.stats.free_fragments -= 1;
                        curr_next
                    }
                    (false, true) => {
                        let back_ptr = alloc_end as *mut FreeBlock;
                        // SAFETY: `alloc_end` is `GRANULE`-aligned and `back_gap >= GRANULE`.
                        unsafe {
                            back_ptr.write(FreeBlock {
                                size: back_gap,
                                next: curr_next,
                            });
                        }
                        back_ptr
                    }
                    (true, false) => {
                        // SAFETY: `curr` remains at `block_start` with `front_gap >= GRANULE`.
                        unsafe {
                            (*curr).size = front_gap;
                            (*curr).next = curr_next;
                        }
                        curr
                    }
                    (true, true) => {
                        let back_ptr = alloc_end as *mut FreeBlock;
                        // SAFETY: Both `front_gap >= GRANULE` and `back_gap >= GRANULE`.
                        unsafe {
                            back_ptr.write(FreeBlock {
                                size: back_gap,
                                next: curr_next,
                            });
                            (*curr).size = front_gap;
                            (*curr).next = back_ptr;
                        }
                        self.stats.free_fragments += 1;
                        curr
                    }
                };

                if prev.is_null() {
                    self.head = replacement_head;
                } else {
                    // SAFETY: `prev` is a valid predecessor node in the free list.
                    unsafe {
                        (*prev).next = replacement_head;
                    }
                }

                self.stats.used_bytes += eff_size;
                self.stats.free_bytes -= eff_size;
                if self.stats.used_bytes > self.stats.peak_used_bytes {
                    self.stats.peak_used_bytes = self.stats.used_bytes;
                }
                self.stats.active_allocations += 1;
                self.stats.total_alloc_calls += 1;

                return NonNull::new(user_start as *mut u8);
            }

            prev = curr;
            curr = curr_next;
        }

        None
    }

    /// Returns a previously allocated region to the sorted free list and coalesces neighbors.
    ///
    /// # Safety
    /// `ptr` must have been returned by [`Self::allocate`] with an equivalent `layout` and
    /// must not already be freed.
    pub unsafe fn deallocate(&mut self, ptr: NonNull<u8>, layout: Layout) {
        let (eff_size, _) = effective_size_and_align(layout);
        let addr = ptr.as_ptr() as usize;
        let end = addr + eff_size;

        let mut prev: *mut FreeBlock = ptr::null_mut();
        let mut curr: *mut FreeBlock = self.head;

        // Locate sorted insertion position (`prev < addr < curr`).
        while !curr.is_null() && (curr as usize) < addr {
            prev = curr;
            // SAFETY: `curr` is a valid node in the free list.
            curr = unsafe { (*curr).next };
        }

        let new_node = addr as *mut FreeBlock;
        // SAFETY: `[addr, end)` is `GRANULE`-aligned and `eff_size >= GRANULE`.
        unsafe {
            new_node.write(FreeBlock {
                size: eff_size,
                next: curr,
            });
        }
        self.stats.free_fragments += 1;

        // Coalesce with successor (`curr`) if adjacent.
        if !curr.is_null() && end == (curr as usize) {
            // SAFETY: Both `new_node` and `curr` are valid adjacent free blocks.
            unsafe {
                (*new_node).size += (*curr).size;
                (*new_node).next = (*curr).next;
            }
            self.stats.free_fragments -= 1;
        }

        // Link from `prev` (and coalesce with `prev` if adjacent) or update `self.head`.
        if prev.is_null() {
            self.head = new_node;
        } else {
            // SAFETY: `prev` is a valid predecessor free block.
            let prev_end = (prev as usize) + unsafe { (*prev).size };
            if prev_end == addr {
                // SAFETY: `prev` is immediately adjacent to `new_node`; merge into `prev`.
                unsafe {
                    (*prev).size += (*new_node).size;
                    (*prev).next = (*new_node).next;
                }
                self.stats.free_fragments -= 1;
            } else {
                // SAFETY: `prev` precedes `new_node` with an allocated region between them.
                unsafe {
                    (*prev).next = new_node;
                }
            }
        }

        self.stats.used_bytes -= eff_size;
        self.stats.free_bytes += eff_size;
        self.stats.active_allocations -= 1;
        self.stats.total_dealloc_calls += 1;
    }

    /// Returns a copy of current heap statistics.
    pub const fn stats(&self) -> HeapStats {
        self.stats
    }
}

/// Lock-guarded global kernel heap wrapper suitable for single-core and future SMP targets.
pub struct GlobalHeap {
    locked: AtomicBool,
    inner: UnsafeCell<FreeListAllocator>,
}

// SAFETY: Access to `inner` is serialized through `locked` with Acquire/Release ordering.
unsafe impl Sync for GlobalHeap {}

impl Default for GlobalHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl GlobalHeap {
    /// Creates a new uninitialized global heap wrapper.
    pub const fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
            inner: UnsafeCell::new(FreeListAllocator::new()),
        }
    }

    #[inline]
    fn with_lock<R>(&self, f: impl FnOnce(&mut FreeListAllocator) -> R) -> R {
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        struct UnlockGuard<'a>(&'a AtomicBool);
        impl Drop for UnlockGuard<'_> {
            fn drop(&mut self) {
                self.0.store(false, Ordering::Release);
            }
        }
        let _guard = UnlockGuard(&self.locked);
        // SAFETY: Exclusive lock acquired above; released by `_guard` on scope exit.
        let alloc = unsafe { &mut *self.inner.get() };
        f(alloc)
    }

    /// Initializes the backing region of this heap.
    ///
    /// # Safety
    /// Same requirements as [`FreeListAllocator::init`].
    pub unsafe fn init(&self, heap_start: *mut u8, heap_size: usize) {
        self.with_lock(|alloc| {
            // SAFETY: Caller upholds `FreeListAllocator::init` preconditions.
            unsafe { alloc.init(heap_start, heap_size) };
        });
    }

    /// Reads an atomic snapshot of current heap statistics.
    pub fn stats(&self) -> HeapStats {
        self.with_lock(|alloc| alloc.stats())
    }
}

// SAFETY: `GlobalHeap` serializes `allocate` and `deallocate` via atomic spinlock and upholds
// alignment and non-overlapping invariants of `GlobalAlloc`.
unsafe impl GlobalAlloc for GlobalHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.with_lock(|alloc| {
            alloc
                .allocate(layout)
                .map_or(ptr::null_mut(), NonNull::as_ptr)
        })
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(non_null) = NonNull::new(ptr) {
            self.with_lock(|alloc| {
                // SAFETY: `GlobalAlloc::dealloc` guarantees `ptr` came from `alloc` with `layout`.
                unsafe { alloc.deallocate(non_null, layout) };
            });
        }
    }
}

/// System-wide kernel heap instance.
#[cfg_attr(all(feature = "global-allocator", target_os = "none"), global_allocator)]
pub static KERNEL_HEAP: GlobalHeap = GlobalHeap::new();

/// Initializes the global KlastOS kernel heap over `[heap_start, heap_start + heap_size)`.
///
/// # Safety
/// Must be called once during early boot before creating `Box`, `Vec`, `String`, or spawning actors.
pub unsafe fn init_heap(heap_start: *mut u8, heap_size: usize) {
    // SAFETY: Caller guarantees exclusive validity of `[heap_start, heap_start + heap_size)`.
    unsafe { KERNEL_HEAP.init(heap_start, heap_size) };
}

/// Returns a live snapshot of global kernel heap usage.
pub fn heap_stats() -> HeapStats {
    KERNEL_HEAP.stats()
}
