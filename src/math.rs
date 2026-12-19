pub trait TypeBounds {
    const MIN: Self;
    const MAX: Self;
}

pub const trait CheckedAdd<Rhs = Self> {
    type Output;

    #[must_use]
    fn checked_add(self, rhs: Rhs) -> Option<Self::Output>;
}

pub const trait CheckedSub<Rhs = Self> {
    type Output;

    #[must_use]
    fn checked_sub(self, rhs: Rhs) -> Option<Self::Output>;
}

macro_rules! uint_impl {
    ($T:ty) => {
        impl TypeBounds for $T {
            const MIN: Self = Self::MIN;
            const MAX: Self = Self::MAX;
        }

        const impl CheckedAdd for $T {
            type Output = Self;

            #[inline]
            fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
        }

        const impl CheckedSub for $T {
            type Output = Self;

            #[inline]
            fn checked_sub(self, rhs: Self) -> Option<Self> {
                self.checked_sub(rhs)
            }
        }
    };
}

uint_impl!(u8);
uint_impl!(u16);
uint_impl!(u32);
uint_impl!(u64);
uint_impl!(u128);
uint_impl!(usize);
