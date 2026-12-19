pub use Ternary::*;
use std::{marker::Destruct, ops::*};

#[derive(Debug, Copy, Hash)]
#[derive_const(Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Ternary {
    True = 1,
    #[default]
    Unknown = 0,
    False = -1,
}

impl Ternary {
    #[inline]
    pub const fn and(self, rhs: Self) -> Self {
        match self {
            True => rhs,
            Unknown => Unknown.min(rhs),
            False => False,
        }
    }

    /// Short-circuiting [`and`](Self::and)
    #[inline]
    pub const fn land(self, rhs: impl [const] Destruct + [const] FnOnce() -> Self) -> Self {
        match self {
            True => rhs(),
            Unknown => Unknown.min(rhs()),
            False => False,
        }
    }

    #[inline]
    pub const fn or(self, rhs: Self) -> Self {
        match self {
            True => rhs,
            Unknown => Unknown.max(rhs),
            False => False,
        }
    }

    /// Short-circuiting [`or`](Self::or)
    #[inline]
    pub const fn lor(self, rhs: impl [const] Destruct + [const] FnOnce() -> Self) -> Self {
        match self {
            True => True,
            Unknown => Unknown.max(rhs()),
            False => rhs(),
        }
    }

    #[inline]
    pub const fn xor(self, rhs: Self) -> Self {
        match (self, rhs) {
            (True, False) | (False, True) => True,
            (True, True) | (False, False) => False,
            (Unknown, _) | (_, Unknown) => Unknown,
        }
    }

    #[inline]
    pub const fn not(self) -> Self {
        match self {
            True => False,
            Unknown => Unknown,
            False => True,
        }
    }

    #[inline]
    pub const fn to_bool(self) -> Option<bool> {
        match self {
            True => Some(true),
            Unknown => None,
            False => Some(false),
        }
    }

    #[inline]
    pub const fn is_true(self) -> bool {
        matches!(self, True)
    }

    #[inline]
    pub const fn is_false(self) -> bool {
        matches!(self, False)
    }

    #[inline]
    pub const fn is_unknown(self) -> bool {
        matches!(self, Unknown)
    }
}

const impl Not for Ternary {
    type Output = Self;

    #[inline]
    fn not(self) -> Self::Output {
        self.not()
    }
}

const impl BitAnd for Ternary {
    type Output = Self;

    #[inline]
    fn bitand(self, rhs: Self) -> Self::Output {
        self.and(rhs)
    }
}

const impl BitAndAssign for Ternary {
    #[inline]
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}

const impl BitOr for Ternary {
    type Output = Self;

    #[inline]
    fn bitor(self, rhs: Self) -> Self::Output {
        self.or(rhs)
    }
}

const impl BitOrAssign for Ternary {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}

const impl BitXor for Ternary {
    type Output = Self;

    #[inline]
    fn bitxor(self, rhs: Self) -> Self::Output {
        self.xor(rhs)
    }
}

const impl BitXorAssign for Ternary {
    #[inline]
    fn bitxor_assign(&mut self, rhs: Self) {
        *self = *self ^ rhs;
    }
}

pub const trait TernaryIterExt: Iterator {
    fn ternary_all<F>(&mut self, f: F) -> Ternary
    where
        Self: Sized,
        F: [const] FnMut(Self::Item) -> Ternary + [const] Destruct;

    fn ternary_any<F>(&mut self, f: F) -> Ternary
    where
        Self: Sized,
        F: [const] FnMut(Self::Item) -> Ternary + [const] Destruct;
}

impl<I: Iterator> TernaryIterExt for I {
    #[inline]
    fn ternary_all<F>(&mut self, f: F) -> Ternary
    where
        Self: Sized,
        F: FnMut(Self::Item) -> Ternary,
    {
        #[inline]
        const fn check<T>(
            mut f: impl FnMut(T) -> Ternary,
        ) -> impl FnMut(Ternary, T) -> ControlFlow<Ternary, Ternary> {
            move |acc, x| match f(x) {
                False => ControlFlow::Break(False),
                y @ (Unknown | True) => ControlFlow::Continue(y.min(acc)),
            }
        }

        self.try_fold(True, check(f)).into_value()
    }

    #[inline]
    fn ternary_any<F>(&mut self, f: F) -> Ternary
    where
        Self: Sized,
        F: FnMut(Self::Item) -> Ternary,
    {
        #[inline]
        const fn check<T>(
            mut f: impl FnMut(T) -> Ternary,
        ) -> impl FnMut(Ternary, T) -> ControlFlow<Ternary, Ternary> {
            move |acc, x| match f(x) {
                True => ControlFlow::Break(True),
                y @ (Unknown | False) => ControlFlow::Continue(y.max(acc)),
            }
        }

        self.try_fold(True, check(f)).into_value()
    }
}
