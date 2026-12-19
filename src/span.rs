use crate::math::{CheckedAdd, CheckedSub, TypeBounds};
use std::{
    cmp::Ordering,
    iter::Step,
    marker::{ConstParamTy_, Destruct},
    ops::Bound,
};

#[derive(Debug, Copy, Hash)]
#[derive_const(Clone, PartialEq, Eq, Default)]
pub struct Span<T> {
    start: T,
    len: T,
}

impl<T: ConstParamTy_> ConstParamTy_ for Span<T> {}

impl<T: TypeBounds + ConstParamTy_> Span<T> {
    /// Suppose `usize::MAX` is 1. Then, `len` can be at most 1.
    ///
    /// If `start` is 0 and `len` is 1 (the maximum), the range
    /// being expressed is `[0]` - a set of **1** element starting at **0**.
    /// However, the true full range of integers would be `[0, 1]`.
    ///
    /// With 1 bit, there are 2 possible states. But we can't represent
    /// the number 2 with only 1 bit unless we sacrifice the representation of 0.
    ///
    /// However, with a start and length, there are numerous invalid
    /// bit combinations at our disposal. Namely: every instance where
    /// `start + len > usize::MAX`. Because the end value would overflow,
    /// such a range is generally unusable; if we want a valid representation
    /// of every integer within the range as opposed to an iterator over `len`
    /// arbitrary elements.
    ///
    /// While this would not work on our hypothetical 1-bit architecture
    /// (because it is identical to the valid range of 1 element starting at 1),
    /// it is an invalid range on every architecture that can represent
    /// **at least a value of 2**.
    /// Consider, now, a ternary-bit architecture whose `usize::MAX` is 2:
    /// if a range starts at 2 (the maximum value) and has >1 element,
    /// that range is `[2, 2+1, ...]`. But `2+1` would overflow, therefore
    /// the range is invalid.
    ///
    /// While we could use any range such that `start + len > usize::MAX`,
    /// I believe it would be best to reserve `usize::MAX, usize::MAX` in
    /// particular for the `..` range, as it is the least arbitrary. If
    /// every bit in the structure is set, then it is the full range.
    pub const FULL: Self = Self {
        start: T::MAX,
        len: T::MAX,
    };

    /// Returns [`None`] if `start + len` would overflow
    pub const fn new(start: T, len: T) -> Option<Self>
    where
        T: Copy + [const] CheckedAdd<Output: [const] Destruct>,
    {
        if start.checked_add(len).is_some() {
            Some(Self { start, len })
        } else {
            None
        }
    }

    /// # Safety
    /// Caller must ensure that `start + len` cannot overflow `T`
    pub const unsafe fn new_unchecked(start: T, len: T) -> Self {
        Self { start, len }
    }

    /// Returns [`None`] if `start > end`
    pub const fn from_bound(start: T, end: Bound<T>) -> Option<Self>
    where
        T: Copy + [const] Ord + [const] CheckedSub<Output = T> + [const] Step,
    {
        let last = match end {
            Bound::Excluded(end) => match start.cmp(&end) {
                Ordering::Less => return None,

                Ordering::Equal => {
                    return Some(Self { start, len: T::MIN });
                }

                // SAFETY: if `end` is greater than `start`, then
                // `end - 1` is at least `start` and will not underflow.
                Ordering::Greater => unsafe { Step::backward_unchecked(end, 1) },
            },
            Bound::Included(last) => last,
            Bound::Unbounded => T::MAX,
        };
        if let Some(diff) = last.checked_sub(start) {
            // need to add 1 because last is inclusive
            Some(if let Some(len) = Step::backward_checked(diff, 1) {
                Self { start, len }
            } else {
                // overflow when adding 1 means the inclusive distance
                // from the start to the end is the integer maximum
                Self::FULL
            })
        } else {
            None
        }
    }

    #[inline]
    pub const fn first(&self) -> &T {
        &self.start
    }

    /// Returns [`None`] if the span is empty
    #[inline]
    pub const fn last(self) -> Option<T>
    where
        T: Copy + [const] PartialEq + [const] CheckedAdd<Output = T> + [const] Step,
    {
        if self == Self::FULL {
            Some(T::MAX)
        } else {
            let Self { start, len } = self;
            if let Some(len) = Step::backward_checked(len, 1) {
                Some(start.checked_add(len).expect("invalid span"))
            } else {
                // `n - 1` underflowing implies `n` is 0, therefore the range is empty
                None
            }
        }
    }

    #[inline]
    pub const fn len(&self) -> &T {
        &self.len
    }

    #[inline]
    pub const fn is_empty(&self) -> bool
    where
        T: Copy + [const] Default + [const] PartialEq,
    {
        self.len == T::default()
    }

    #[inline]
    pub const fn into_bounds(self) -> (Bound<T>, Bound<T>)
    where
        T: Copy + [const] Destruct + [const] Step + [const] CheckedAdd<Output = T>,
    {
        let start = self.start;
        let end = self.last().map_or(Bound::Excluded(start), Bound::Included);
        (Bound::Included(start), end)
    }
}
