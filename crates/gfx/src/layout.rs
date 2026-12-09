// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! 2D rectangle geometry, clipping, and tiling layout box combinators.

/// Axis-aligned rectangle in unsigned pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left X coordinate in pixels.
    pub x: u32,
    /// Top Y coordinate in pixels.
    pub y: u32,
    /// Horizontal extent in pixels.
    pub width: u32,
    /// Vertical extent in pixels.
    pub height: u32,
}

impl Rect {
    /// Creates a new [`Rect`] at `(x, y)` with `width x height`.
    #[inline]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Returns `true` if either dimension is zero.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Exclusive right X boundary (`x + width`).
    #[inline]
    pub const fn right(self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// Exclusive bottom Y boundary (`y + height`).
    #[inline]
    pub const fn bottom(self) -> u32 {
        self.y.saturating_add(self.height)
    }

    /// Computes the clipped intersection of `self` and `other`, or `None` if disjoint/empty.
    #[inline]
    pub fn intersect(self, other: Self) -> Option<Self> {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = self.right().min(other.right());
        let y1 = self.bottom().min(other.bottom());
        if x1 > x0 && y1 > y0 {
            Some(Self::new(x0, y0, x1 - x0, y1 - y0))
        } else {
            None
        }
    }

    /// Shrinks all four edges inward by `pad` pixels.
    #[inline]
    pub const fn inset(self, pad: u32) -> Self {
        self.inset_xy(pad, pad)
    }

    /// Shrinks horizontal edges by `pad_x` and vertical edges by `pad_y`.
    #[inline]
    pub const fn inset_xy(self, pad_x: u32, pad_y: u32) -> Self {
        let double_x = pad_x.saturating_mul(2);
        let double_y = pad_y.saturating_mul(2);
        if self.width <= double_x || self.height <= double_y {
            Self::new(
                self.x.saturating_add(pad_x),
                self.y.saturating_add(pad_y),
                0,
                0,
            )
        } else {
            Self::new(
                self.x.saturating_add(pad_x),
                self.y.saturating_add(pad_y),
                self.width - double_x,
                self.height - double_y,
            )
        }
    }

    /// Translates `self` by `(dx, dy)` pixels using saturating addition.
    #[inline]
    pub const fn translate(self, dx: u32, dy: u32) -> Self {
        Self::new(
            self.x.saturating_add(dx),
            self.y.saturating_add(dy),
            self.width,
            self.height,
        )
    }

    /// Splits `self` horizontally into `(top_band, remainder)` where `top_band` has height `top_h`.
    #[inline]
    pub const fn split_top(self, top_h: u32) -> (Self, Self) {
        let h = if top_h < self.height {
            top_h
        } else {
            self.height
        };
        let top = Self::new(self.x, self.y, self.width, h);
        let rest = Self::new(
            self.x,
            self.y.saturating_add(h),
            self.width,
            self.height - h,
        );
        (top, rest)
    }

    /// Splits `self` horizontally into `(remainder, bottom_band)` where `bottom_band` has height `bottom_h`.
    #[inline]
    pub const fn split_bottom(self, bottom_h: u32) -> (Self, Self) {
        let h = if bottom_h < self.height {
            bottom_h
        } else {
            self.height
        };
        let rem_h = self.height - h;
        let top = Self::new(self.x, self.y, self.width, rem_h);
        let bot = Self::new(self.x, self.y.saturating_add(rem_h), self.width, h);
        (top, bot)
    }

    /// Splits `self` vertically into `(left_pane, right_pane)` by `numer / denom` ratio with `gap` pixels between them.
    #[inline]
    pub const fn split_h_ratio(self, numer: u32, denom: u32, gap: u32) -> (Self, Self) {
        if denom == 0 || self.width <= gap {
            return (self, Self::new(self.right(), self.y, 0, self.height));
        }
        let usable = self.width - gap;
        let left_w = ((usable as u64 * numer as u64) / denom as u64) as u32;
        let right_w = usable.saturating_sub(left_w);
        let left = Self::new(self.x, self.y, left_w, self.height);
        let right = Self::new(
            self.x.saturating_add(left_w).saturating_add(gap),
            self.y,
            right_w,
            self.height,
        );
        (left, right)
    }

    /// Computes the `index`-th tile (`0..count`) when dividing `self` vertically into `count` stacked boxes separated by `gap`.
    #[inline]
    pub const fn stack_slot_v(self, count: usize, index: usize, gap: u32) -> Self {
        if count == 0 || index >= count {
            return Self::new(self.x, self.y, 0, 0);
        }
        if count == 1 {
            return self;
        }
        let total_gaps = gap.saturating_mul((count - 1) as u32);
        if self.height <= total_gaps {
            return Self::new(self.x, self.y, self.width, 0);
        }
        let usable_h = self.height - total_gaps;
        let slot_h = usable_h / (count as u32);
        let y_off = (index as u32).saturating_mul(slot_h.saturating_add(gap));
        let h = if index + 1 == count {
            // Absorb integer division remainder in the bottom tile
            usable_h.saturating_sub(slot_h.saturating_mul((count - 1) as u32))
        } else {
            slot_h
        };
        Self::new(self.x, self.y.saturating_add(y_off), self.width, h)
    }
}
