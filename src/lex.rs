use crate::span::Span;
use std::{
    ascii::Char as AsciiChar,
    marker::{ConstParamTy_, Destruct},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TokenKind {
    #[default]
    Invalid,
    Space,
    Linebreak,
    Identifier,
    Number,
    Punc(Punctuation),
    Keyword(Keyword),
}

impl ConstParamTy_ for TokenKind {}

impl From<Punctuation> for TokenKind {
    fn from(value: Punctuation) -> Self {
        Self::Punc(value)
    }
}

impl From<Keyword> for TokenKind {
    fn from(value: Keyword) -> Self {
        Self::Keyword(value)
    }
}

impl From<TokenEq> for TokenKind {
    fn from(value: TokenEq) -> Self {
        match value {
            TokenEq::Punc(x) => Self::Punc(x),
            TokenEq::Keyword(x) => Self::Keyword(x),
        }
    }
}

impl TokenKind {
    pub const fn to_token_eq(self) -> Option<TokenEq> {
        match self {
            Self::Punc(x) => Some(TokenEq::Punc(x)),
            Self::Keyword(x) => Some(TokenEq::Keyword(x)),

            Self::Invalid | Self::Space | Self::Linebreak | Self::Identifier | Self::Number => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenEq {
    Punc(Punctuation),
    Keyword(Keyword),
}

impl ConstParamTy_ for TokenEq {}

impl TryFrom<TokenKind> for TokenEq {
    type Error = ();

    fn try_from(value: TokenKind) -> Result<Self, Self::Error> {
        value.to_token_eq().ok_or(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Punctuation {
    /// `--`
    Dash,
    /// `-`
    Hyphen,
    /// `&`
    Amp,
    /// `+`
    Add,
    /// `/`
    Slash,
    /// `,`
    Comma,
    /// `;`
    Semi,
    /// `:`
    Colon,
    /// `.`
    Period,
    /// `?`
    Question,
    /// `!`
    Bang,
    /// `~`
    Tilde,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `"`
    DQuote,
    /// `'`
    Apostr,
    /// `#`
    Pound,
    /// `$`
    Dollar,
    /// `*`
    Asterisk,
    /// `@`
    At,
    /// `%`
    Percent,
}

impl ConstParamTy_ for Punctuation {}

impl Punctuation {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dash => "--",
            Self::Hyphen => "-",
            Self::Amp => "&",
            Self::Add => "+",
            Self::Slash => "/",
            Self::Comma => ",",
            Self::Semi => ";",
            Self::Colon => ":",
            Self::Period => ".",
            Self::Question => "?",
            Self::Bang => "!",
            Self::Tilde => "~",
            Self::LParen => "(",
            Self::RParen => ")",
            Self::DQuote => "\"",
            Self::Apostr => "'",
            Self::Pound => "#",
            Self::Dollar => "$",
            Self::Asterisk => "*",
            Self::At => "@",
            Self::Percent => "%",
        }
    }

    #[inline]
    pub const fn len(self) -> usize {
        self.as_str().len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fixture {
    Prefix = -1,
    Infix = 0,
    Postfix = 1,
    Circumfix = 2,
}

impl ConstParamTy_ for Fixture {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Keyword {
    And,
    As,
    But,
    For,
    However,
    If,
    Indeed,
    Moreover,
    Nor,
    Or,
    So,
    Therefore,
    Unless,
    Until,
    When,
    Where,
    Yet,
}

impl ConstParamTy_ for Keyword {}

impl Keyword {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::And => "and",
            Self::As => "as",
            Self::But => "but",
            Self::For => "for",
            Self::However => "however",
            Self::If => "if",
            Self::Indeed => "indeed",
            Self::Moreover => "moreover",
            Self::Nor => "nor",
            Self::Or => "or",
            Self::So => "so",
            Self::Therefore => "therefore",
            Self::Unless => "unless",
            Self::Until => "until",
            Self::When => "when",
            Self::Where => "where",
            Self::Yet => "yet",
        }
    }
}

impl std::str::FromStr for Keyword {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "and" => Self::And,
            "as" => Self::As,
            "but" => Self::But,
            "for" => Self::For,
            "however" => Self::However,
            "if" => Self::If,
            "indeed" => Self::Indeed,
            "moreover" => Self::Moreover,
            "nor" => Self::Nor,
            "or" => Self::Or,
            "so" => Self::So,
            "therefore" => Self::Therefore,
            "unless" => Self::Unless,
            "until" => Self::Until,
            "when" => Self::When,
            "where" => Self::Where,
            "yet" => Self::Yet,
            _ => return Err(()),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Token {
    pub span: Span<usize>,
    pub kind: TokenKind,
}

impl ConstParamTy_ for Token {}

pub fn tokenize<I: IntoIterator>(source: I) -> Lexer<I::IntoIter> {
    Lexer {
        chars: source.into_iter().peekable(),
        head: 0,
    }
}

pub const trait ShlIterable:
    [const] Clone + [const] Destruct + [const] std::ops::ShlAssign<u32> + [const] PartialEq
{
    fn shl_size_hint(&self) -> (usize, Option<usize>);
}

pub const trait ExactSizeShlIterable: [const] ShlIterable {
    fn shl_len(&self) -> usize {
        let (lo, hi) = self.shl_size_hint();
        assert!(Some(lo) == hi);
        lo
    }
}

pub const trait ShrIterable:
    [const] Clone + [const] Destruct + [const] std::ops::ShrAssign<u32> + [const] PartialEq
{
    fn shr_size_hint(&self) -> (usize, Option<usize>);
}

pub const trait ExactSizeShrIterable: [const] ShrIterable {
    fn shr_len(&self) -> usize {
        let (lo, hi) = self.shr_size_hint();
        assert!(Some(lo) == hi);
        lo
    }
}

pub trait StartBit {
    const BE_START_BIT: Self;
    const LE_START_BIT: Self;
    const NE_START_BIT: Self;
}

macro_rules! integer_shl_iterable {
    ($($T:ty),* $(,)?) => {$(
        const impl ShlIterable for $T {
            fn shl_size_hint(&self) -> (usize, Option<usize>) {
                let n = self.shl_len();
                (n, Some(n))
            }
        }

        const impl ExactSizeShlIterable for $T {
            fn shl_len(&self) -> usize {
                self.lowest_one().map_or_default(const |n| (Self::BITS - n) as usize)
            }
        }

        const impl ShrIterable for $T {
            fn shr_size_hint(&self) -> (usize, Option<usize>) {
                let n = self.shr_len();
                (n, Some(n))
            }
        }

        const impl ExactSizeShrIterable for $T {
            fn shr_len(&self) -> usize {
                self.highest_one().map_or_default(const |n| (n + 1) as usize)
            }
        }

        impl StartBit for $T {
            const LE_START_BIT: Self = 1;
            const BE_START_BIT: Self = !(!0 >> 1);
            const NE_START_BIT: Self = cfg_select!{
                target_endian = "big" => Self::BE_START_BIT,
                target_endian = "little" => Self::LE_START_BIT,
            };
        }

        const _: () = {
            const ZERO: $T = 0;
            assert!(ZERO.shl_len() == 0);
            assert!(ZERO.shr_len() == 0);

            const ONE: $T = 1;
            assert!(ONE.shl_len() == <$T>::BITS as usize);
            assert!(ONE.shr_len() == 1); // 0b1

            const TWO: $T = 2;
            assert!(TWO.shl_len() == <$T>::BITS as usize - 1);
            assert!(TWO.shr_len() == 2); // 0b10, 0b1

            const THREE: $T = 3;
            assert!(THREE.shl_len() == <$T>::BITS as usize);
            assert!(THREE.shr_len() == 2); // 0b11, 0b1

            const FOUR: $T = 4;
            assert!(FOUR.shl_len() == <$T>::BITS as usize - 2);
            assert!(FOUR.shr_len() == 3); // 0b100, 0b10, 0b1
        };
    )*};
}
integer_shl_iterable!(u8, u16, u32, u64, u128, usize);

#[cfg(test)]
mod endian_tests {
    use super::*;

    #[test]
    fn test_native() {
        const TARGET_ENDIAN: &str = cfg_select! {
            target_endian = "big" => "big",
            target_endian = "little" => "little",
        };
        let bytewise = (0..std::mem::size_of::<u16>())
            .flat_map(|i| std::iter::repeat(i).zip(NeShiftIter::new(u8::NE_START_BIT)));
        let vectorized = NeShiftIter::<u16>::new(u16::NE_START_BIT);
        assert_eq!(
            vectorized.len(),
            u16::BITS as usize,
            "should be the first bit, not the last"
        );
        for ((i, b), v) in bytewise.zip(vectorized) {
            let mut buf = [0; _];
            buf[i] = b;
            let x = u16::from_ne_bytes(buf);
            assert_eq!(
                x, v,
                "incorrect {TARGET_ENDIAN} endian implementation\n   bytewise: {x:0>16b}\n vectorized: {v:0>16b}"
            );
        }
    }

    #[test]
    fn test_little() {
        let bytewise = (0..std::mem::size_of::<u16>())
            .flat_map(|i| std::iter::repeat(i).zip(LeShiftIter::new(u8::LE_START_BIT)));
        let vectorized = LeShiftIter::<u16>::new(u16::LE_START_BIT);
        assert_eq!(
            vectorized.len(),
            u16::BITS as usize,
            "should be the first bit, not the last"
        );
        for ((i, b), v) in bytewise.zip(vectorized) {
            let mut buf = [0; _];
            buf[i] = b;
            let x = u16::from_le_bytes(buf);
            assert_eq!(
                x, v,
                "incorrect little endian implementation\n   bytewise: {x:0>16b}\n vectorized: {v:0>16b}"
            );
        }
    }

    #[test]
    fn test_big() {
        let bytewise = (0..std::mem::size_of::<u16>())
            .flat_map(|i| std::iter::repeat(i).zip(BeShiftIter::new(u8::BE_START_BIT)));
        let vectorized = BeShiftIter::<u16>::new(u16::BE_START_BIT);
        assert_eq!(
            vectorized.len(),
            u16::BITS as usize,
            "should be the first bit, not the last"
        );
        for ((i, b), v) in bytewise.zip(vectorized) {
            let mut buf = [0; _];
            buf[i] = b;
            let x = u16::from_be_bytes(buf);
            assert_eq!(
                x, v,
                "incorrect big endian implementation\n   bytewise: {x:0>16b}\n vectorized: {v:0>16b}"
            );
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShlIter<T> {
    bit: T,
}

impl<T> ShlIter<T> {
    pub const fn new(bit: T) -> Self {
        Self { bit }
    }
}

const impl<T: [const] ShlIterable> Iterator for ShlIter<T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let res = self.bit.clone();
        self.bit <<= 1;
        if self.bit == res {
            return None;
        }
        Some(res)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.bit.shl_size_hint()
    }
}

impl<T: ExactSizeShlIterable> ExactSizeIterator for ShlIter<T> {
    #[inline]
    fn len(&self) -> usize {
        self.bit.shl_len()
    }
}

#[derive(Debug, Clone)]
pub struct ShrIter<T> {
    bit: T,
}

impl<T> ShrIter<T> {
    pub const fn new(bit: T) -> Self {
        Self { bit }
    }
}

const impl<T: [const] ShrIterable> Iterator for ShrIter<T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let res = self.bit.clone();
        self.bit >>= 1;
        if self.bit == res {
            return None;
        }
        Some(res)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.bit.shr_size_hint()
    }
}

impl<T: ExactSizeShrIterable> ExactSizeIterator for ShrIter<T> {
    #[inline]
    fn len(&self) -> usize {
        self.bit.shr_len()
    }
}

/// Little endian shift iter
pub type LeShiftIter<T> = ShlIter<T>;

/// Big endian shift iter
pub type BeShiftIter<T> = ShrIter<T>;

/// Native endian shift iter
pub type NeShiftIter<T> = cfg_select! {
    target_endian = "little" => { LeShiftIter<T> }
    target_endian = "big" => { BeShiftIter<T> }
};

/// Matches a keyword character-by-character without storing any of them.
/// All keywords must be ASCII.
///
/// Uses a "Guess Who" algorithm:
/// Each keyword has a bit representing whether it's *possible* the input
/// is that keyword.
#[derive(Clone, PartialEq, Eq, Hash, Default)]
struct KeywordMatcher {
    /// 0 = the keyword MAY match
    /// 1 = the keyword has been discovered to be NOT matching
    flags: [u8; Self::KEYWORDS.len().div_ceil(u8::BITS as usize)],
}

const _: () = {
    const MIN_BYTES_NEEDED: usize = {
        assert!(
            KeywordMatcher::KEYWORDS.len() == 17,
            "need to recalculate this constant"
        );
        3
    };
    assert!(
        (MIN_BYTES_NEEDED..=MIN_BYTES_NEEDED.next_power_of_two())
            .contains(&std::mem::size_of::<KeywordMatcher>())
    );
};

impl std::fmt::Debug for KeywordMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeywordMatcher")
            .field_with("flags", |f| {
                let mut f = f.debug_list();
                for byte in self.flags.iter() {
                    f.entry_with(|f| write!(f, "{byte:0>2X}"));
                }
                f.finish()
            })
            .field_with("candidates", |f| {
                f.debug_list().entries(self.candidates()).finish()
            })
            .finish()
    }
}

#[test]
fn matcher_keywords_sorted() {
    assert!(
        KeywordMatcher::KEYWORDS.is_sorted(),
        "keywords should be sorted"
    );
}

impl KeywordMatcher {
    /// Must be sorted
    const KEYWORDS: [&[AsciiChar]; 17] = [
        "and",
        "as",
        "but",
        "for",
        "however",
        "if",
        "indeed",
        "moreover",
        "nor",
        "or",
        "so",
        "therefore",
        "unless",
        "until",
        "when",
        "where",
        "yet",
    ]
    // SAFETY: trivially reviewed
    .map(const |s| unsafe { s.as_ascii_unchecked() });

    pub const fn new() -> Self {
        Self {
            flags: const { [0; _] },
        }
    }

    fn set_where<P>(&mut self, mut predicate: P)
    where
        P: FnMut(&&[AsciiChar]) -> bool,
    {
        if self.flags == const { [!0; _] } {
            return;
        }
        for (kw_chunk, byte) in Self::KEYWORDS
            .chunks(u8::BITS as usize)
            .zip(self.flags.iter_mut())
        {
            for (bit, kw) in NeShiftIter::new(u8::NE_START_BIT).zip(kw_chunk) {
                let value = predicate(kw);
                #[cfg(all(debug_assertions, false))]
                println!(
                    "{bit:0>2X} ({}): {}",
                    kw.as_str(),
                    if value { "rejected" } else { "still possible" }
                );
                if value {
                    *byte |= bit;
                }
                #[cfg(all(debug_assertions, false))]
                println!("byte is now: {byte:0>2X}");
            }
        }
    }

    pub fn insert(&mut self, i: usize, ch: char) {
        if self.flags == const { [!0; _] } {
            return;
        }
        if let Some(ch) = ch.as_ascii() {
            let ch = ch.to_lowercase();
            self.set_where(|kw| kw.get(i) != Some(&ch));
        } else {
            // non-ascii: no matches possible
            self.flags.fill(const { !0 });
        }
    }

    pub fn set_len(&mut self, len: usize) {
        self.set_where(|kw| kw.len() != len);
    }

    #[inline]
    fn candidates(&self) -> impl Iterator<Item = &'static str> {
        KeywordMatcher::KEYWORDS
            .iter()
            .copied()
            .zip(
                self.flags.iter().flat_map(|&byte| {
                    std::iter::repeat(byte).zip(NeShiftIter::new(u8::NE_START_BIT))
                }),
            )
            .filter(move |&(_, (byte, bit))| (byte & bit) == 0)
            .map(|(kw, _)| kw.as_str())
    }

    #[inline]
    pub fn matched(&self) -> Option<Keyword> {
        #[cfg(all(debug_assertions, false))]
        println!("{self:?}");
        let mut iter = self.candidates();
        iter.next()
            .inspect(|x| {
                debug_assert_eq!(
                    iter.next(),
                    None,
                    "only one match should be possible\n match 1: {x:?}",
                )
            })
            .map(|x| {
                x.parse()
                    .expect("every element of KeywordMatcher::KEYWORDS should be a valid Keyword")
            })
    }
}

pub struct Lexer<I: Iterator> {
    chars: std::iter::Peekable<I>,
    head: usize,
}

impl<I: Iterator<Item: std::fmt::Debug> + std::fmt::Debug> std::fmt::Debug for Lexer<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lexer")
            .field("source", &self.chars)
            .field("head", &self.head)
            .finish()
    }
}

impl<I: Iterator<Item: Clone> + Clone> Clone for Lexer<I> {
    fn clone(&self) -> Self {
        Self {
            chars: self.chars.clone(),
            head: self.head,
        }
    }
}

impl<I: Iterator<Item = char>> Iterator for Lexer<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.chars.next().map(|c| {
            let (len, kind) = 'outer: {
                let punc = match c {
                    'a'..='z' | 'A'..='Z' => {
                        let mut acc = c.len_utf8();
                        let mut keyword_matcher = KeywordMatcher::new();
                        keyword_matcher.insert(0, c);
                        while let Some(c) = self.chars.next_if(|c| c.is_ascii_alphabetic()) {
                            keyword_matcher.insert(acc, c);
                            acc = acc.strict_add(c.len_utf8());
                        }
                        keyword_matcher.set_len(acc);
                        let kind = keyword_matcher
                            .matched()
                            .map_or(TokenKind::Identifier, TokenKind::Keyword);
                        break 'outer (acc, kind);
                    }

                    '0'..='9' => {
                        let mut acc = c.len_utf8();
                        while let Some(c) = self.chars.next_if(|c| c.is_ascii_digit()) {
                            acc = acc.strict_add(c.len_utf8());
                        }
                        break 'outer (acc, TokenKind::Number);
                    }

                    ' ' | '\t' => break 'outer (c.len_utf8(), TokenKind::Space),

                    // TODO: should newlines be joined together?
                    '\n' | '\r' => {
                        let mut acc = c.len_utf8();
                        while let Some(c) = self.chars.next_if(|c| matches!(c, '\n' | '\r')) {
                            acc = acc.strict_add(c.len_utf8());
                        }
                        break 'outer (acc, TokenKind::Linebreak);
                    }

                    '-' if let Some(c1) = self.chars.next_if_eq(&'-') => {
                        break 'outer (
                            c.len_utf8() + c1.len_utf8(),
                            TokenKind::Punc(Punctuation::Dash),
                        );
                    }

                    '-' => Punctuation::Hyphen,
                    '&' => Punctuation::Amp,
                    '+' => Punctuation::Add,
                    '/' => Punctuation::Slash,
                    ',' => Punctuation::Comma,
                    ';' => Punctuation::Semi,
                    ':' => Punctuation::Colon,
                    '.' => Punctuation::Period,
                    '?' => Punctuation::Question,
                    '!' => Punctuation::Bang,
                    '~' => Punctuation::Tilde,
                    '(' => Punctuation::LParen,
                    ')' => Punctuation::RParen,
                    '"' => Punctuation::DQuote,
                    '\'' => Punctuation::Apostr,
                    '#' => Punctuation::Pound,
                    '$' => Punctuation::Dollar,
                    '*' => Punctuation::Asterisk,
                    '@' => Punctuation::At,
                    '%' => Punctuation::Percent,

                    _ => break 'outer (c.len_utf8(), TokenKind::Invalid),
                };
                (c.len_utf8(), TokenKind::Punc(punc))
            };
            let start = self.head;
            self.head += len;
            Token {
                span: Span::new(start, len).expect("invalid span"),
                kind,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exact_keyword() {
        let mut lexer = tokenize("if".chars());
        let token = lexer.next().expect("should have at least 1 token");
        assert_eq!(token.kind, TokenKind::Keyword(Keyword::If));
    }

    #[test]
    fn test_subkeyword() {
        let mut lexer = tokenize("i".chars());
        let token = lexer.next().expect("should have at least 1 token");
        assert_eq!(token.kind, TokenKind::Identifier);
    }

    #[test]
    fn test_prefixkeyword() {
        let mut lexer = tokenize("iffoo".chars());
        let token = lexer.next().expect("should have at least 1 token");
        assert_eq!(token.kind, TokenKind::Identifier);
    }

    #[test]
    fn test_suffix_keyword() {
        let mut lexer = tokenize("fooif".chars());
        let token = lexer.next().expect("should have at least 1 token");
        assert_eq!(token.kind, TokenKind::Identifier);
    }

    #[test]
    fn test_all_keywords() {
        for (s, kw) in [
            ("and", Keyword::And),
            ("as", Keyword::As),
            ("but", Keyword::But),
            ("for", Keyword::For),
            ("however", Keyword::However),
            ("if", Keyword::If),
            ("indeed", Keyword::Indeed),
            ("moreover", Keyword::Moreover),
            ("nor", Keyword::Nor),
            ("or", Keyword::Or),
            ("so", Keyword::So),
            ("therefore", Keyword::Therefore),
            ("unless", Keyword::Unless),
            ("until", Keyword::Until),
            ("when", Keyword::When),
            ("where", Keyword::Where),
            ("yet", Keyword::Yet),
        ] {
            let mut lexer = tokenize(s.chars());
            let token = lexer.next().expect("should have at least 1 token");
            assert_eq!(token.kind, TokenKind::Keyword(kw));
        }
    }
}
