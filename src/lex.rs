use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TokenKind {
    #[default]
    Invalid,
    Space,
    Para,
    Punc(Punctuation),
    Word(WordKind),
    Number,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fixture {
    Prefix = -1,
    Infix = 0,
    Postfix = 1,
    Circumfix = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WordKind {
    #[default]
    Unknown,
    /// A target
    Noun { is_plural: bool },
    /// A behavior
    Verb,
    /// A descriptor of a [`Noun`](Self::Noun)
    Adjective,
    /// A descriptor of a [`Verb`](Self::Verb)
    Adverb,
    /// A local variable representing a [`Noun`](Self::Noun)
    Pronoun,
    /// Relative positional associated with a noun phrase
    /// ex: in, under, towards, behind, ago
    Adposition(Fixture),
    /// Connects clauses
    /// ex: for, and, nor, but, or, yet, so
    Conjunction,
    /// Swears
    Interjection,
    /// Expresses the reference of a noun
    Determiner(Determiner),
}

pub struct NounData {
    pub plural: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Determiner {
    // articles
    The,
    A,
    An,
    // demonstratives
    This,
    That,
    Those,
    These,
    // possessive - TODO: aren't these pronouns?
    My,
    Their,
    // quantifiers
    All,
    Every,
    Any,
    Some,
    Many,
    Few,
    No,
    Both,
    Most,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Token {
    pub span: Span<usize>,
    pub kind: TokenKind,
}

pub fn tokenize<I: IntoIterator>(source: I) -> Lexer<I::IntoIter> {
    Lexer {
        chars: source.into_iter().peekable(),
        head: 0,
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
                        while let Some(c) = self.chars.next_if(|c| c.is_ascii_alphabetic()) {
                            acc = acc.strict_add(c.len_utf8());
                        }
                        break 'outer (acc, TokenKind::Word(WordKind::default()));
                    }

                    '0'..='9' => {
                        let mut acc = c.len_utf8();
                        while let Some(c) = self.chars.next_if(|c| c.is_ascii_digit()) {
                            acc = acc.strict_add(c.len_utf8());
                        }
                        break 'outer (acc, TokenKind::Number);
                    }

                    ' ' | '\t' => break 'outer (c.len_utf8(), TokenKind::Space),
                    '\n' | '\r' => {
                        let mut acc = c.len_utf8();
                        while let Some(c) = self.chars.next_if(|c| matches!(c, '\n' | '\r')) {
                            acc = acc.strict_add(c.len_utf8());
                        }
                        break 'outer (acc, TokenKind::Para);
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
