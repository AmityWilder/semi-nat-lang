use std::{
    iter::Step,
    ops::{Add, Sub},
};

pub const trait ILog2 {
    fn ilog2(self) -> u32;
    fn checked_ilog2(self) -> Option<u32>;
}

#[inline]
pub const fn bits_needed<T: [const] ILog2>(n: T) -> u32 {
    n.ilog2() + 1
}

pub trait TypeBounds {
    const MIN: Self;
    const MAX: Self;
}

pub const trait Arithmetic<Rhs = Self>:
    Sized + [const] Add<Rhs, Output = Self> + [const] Sub<Rhs, Output = Self> + [const] Step
{
    fn checked_add(self, rhs: Rhs) -> Option<Self>;

    fn overflowing_add(self, rhs: Rhs) -> (Self, bool);

    unsafe fn unchecked_add(self, rhs: Rhs) -> Self {
        self.add(rhs)
    }

    fn checked_sub(self, rhs: Rhs) -> Option<Self>;

    fn overflowing_sub(self, rhs: Rhs) -> (Self, bool);

    unsafe fn unchecked_sub(self, rhs: Rhs) -> Self {
        self.sub(rhs)
    }
}

macro_rules! uint_impl {
    ($($T:ty),* $(,)?) => {$(
        impl TypeBounds for $T {
            const MIN: Self = Self::MIN;
            const MAX: Self = Self::MAX;
        }

        const impl ILog2 for $T {
            #[inline]
            fn ilog2(self) -> u32 {
                self.ilog2()
            }

            #[inline]
            fn checked_ilog2(self) -> Option<u32> {
                self.checked_ilog2()
            }
        }

        const impl Arithmetic for $T {
            #[inline]
            fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }

            #[inline]
            fn overflowing_add(self, rhs: Self) -> (Self, bool) {
                self.overflowing_add(rhs)
            }

            #[inline]
            unsafe fn unchecked_add(self, rhs: Self) -> Self {
                // SAFETY: caller must uphold safety contract
                unsafe { self.unchecked_add(rhs) }
            }

            #[inline]
            fn checked_sub(self, rhs: Self) -> Option<Self> {
                self.checked_sub(rhs)
            }

            #[inline]
            fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
                self.overflowing_sub(rhs)
            }

            #[inline]
            unsafe fn unchecked_sub(self, rhs: Self) -> Self {
                // SAFETY: caller must uphold safety contract
                unsafe { self.unchecked_sub(rhs) }
            }
        }
    )*};
}

uint_impl!(u8, u16, u32, u64, u128, usize);
