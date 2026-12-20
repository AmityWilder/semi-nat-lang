use crate::{
    lex::{Punctuation, Token, TokenKind},
    span::{FixedUsizeSpan, Span},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Expected {
    CoordinatingConjunction,
    ConjunctiveAdverb,
    Kind(TokenKind),
}

impl<T: Into<TokenKind>> From<T> for Expected {
    fn from(value: T) -> Self {
        Self::Kind(value.into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Error {
    MissingOrUnexpected {
        expect: Expected,
        actual: Option<Token>,
    },
}

impl Error {
    pub const fn unexpected(expect: Expected, actual: Token) -> Self {
        Self::MissingOrUnexpected {
            expect,
            actual: Some(actual),
        }
    }

    pub const fn missing(expect: Expected) -> Self {
        Self::MissingOrUnexpected {
            expect,
            actual: None,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub struct Parser<I: Iterator> {
    tokens: std::iter::Peekable<I>,
}

impl<I: Iterator<Item: std::fmt::Debug> + std::fmt::Debug> std::fmt::Debug for Parser<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Parser")
            .field("tokens", &self.tokens)
            .finish()
    }
}

impl<I: Iterator<Item: Clone> + Clone> Clone for Parser<I> {
    fn clone(&self) -> Self {
        Self {
            tokens: self.tokens.clone(),
        }
    }
}

pub fn parse<I: IntoIterator<Item = Token>>(tokens: I) -> Parser<I::IntoIter> {
    Parser::new(tokens)
}

impl<I: Iterator<Item = Token>> Parser<I> {
    fn new<J: IntoIterator<IntoIter = I>>(tokens: J) -> Self {
        Self {
            tokens: tokens.into_iter().peekable(),
        }
    }

    fn is_next(&mut self, predicate: impl FnOnce(&TokenKind) -> bool) -> bool {
        self.tokens
            .peek()
            .is_some_and(|Token { span: _, kind }| predicate(kind))
    }

    fn pull_if(&mut self, predicate: impl FnOnce(&TokenKind) -> bool) -> Option<Token> {
        self.tokens
            .next_if(|Token { span: _, kind }| predicate(kind))
    }

    fn pull_if_eq<Q>(&mut self, what: Q) -> Option<Span<usize>>
    where
        Q: Into<TokenKind>,
    {
        self.pull_if(|kind| *kind == what.into())
            .map(|Token { span, kind: _ }| span)
    }

    fn pull_if_exactly<const WHAT: Punctuation, const LEN: usize>(
        &mut self,
    ) -> Option<FixedUsizeSpan<LEN>> {
        const {
            assert!(WHAT.len() == LEN);
        }
        self.pull_if(|kind| matches!(kind, TokenKind::Punc(punc) if *punc == WHAT))
            .map(|Token { span, kind: _ }| span.into_fixed())
    }
}

macro_rules! pull_if_exactly {
    ($parser:expr, $punc:expr) => {
        $parser.pull_if_exactly::<{ $punc }, { $punc.len() }>()
    };
}

impl<I: Iterator<Item = Token>> Parser<I> {
    /// `document -> ( paragraph )*`
    pub fn document(&mut self) -> Result<Document> {
        let mut paragraphs = Vec::new();
        while self.tokens.peek().is_some() {
            paragraphs.push(self.paragraph()?);
        }
        Ok(Document { paragraphs })
    }

    /// `paragraph -> ( sentence )*`
    pub fn paragraph(&mut self) -> Result<Paragraph> {
        // TODO: when does a paragraph end?
        let mut sentences = Vec::new();
        while self.tokens.peek().is_some() {
            sentences.push(self.sentence()?);
        }
        Ok(Paragraph { sentences })
    }

    /// `sentence -> clause ( conjunction clause )*`
    pub fn sentence(&mut self) -> Result<Sentence> {
        let first = self.clause()?;
        let mut rest = Vec::new();
        while let Some(a) = self.conjunction().transpose()? {
            let b = self.clause()?;
            rest.push((a, b));
        }
        Ok(Sentence { first, rest })
    }

    /// `conjunction -> "," coordinating_conjunction | ";" ( conjunctive_adverb "," )?`
    pub fn conjunction(&mut self) -> Option<Result<Conjunction>> {
        pull_if_exactly!(self, Punctuation::Comma)
            .map(|comma| {
                Ok(Conjunction::Coordinating {
                    comma,
                    conj: self.coordinating_conjunction().unwrap_or_else(|| {
                        Err(Error::missing(Expected::CoordinatingConjunction))
                    })?,
                })
            })
            .or_else(|| {
                pull_if_exactly!(self, Punctuation::Semi).map(|semi| {
                    Ok(Conjunction::ConjunctiveAdverb {
                        semi,
                        adv: self
                            .conjunctive_adverb()
                            .unwrap_or_else(|| Err(Error::missing(Expected::ConjunctiveAdverb)))?,
                        comma: pull_if_exactly!(self, Punctuation::Comma).ok_or_else(|| {
                            Error::missing(Expected::Kind(TokenKind::Punc(Punctuation::Comma)))
                        })?,
                    })
                })
            })
    }

    /// `clause -> independent_clause ( subordinating_conjunction dependent_clause )*`
    pub fn clause(&mut self) -> Result<Clause> {
        let independent = self.independent_clause()?;
        let mut dependents = Vec::new();
        while let Some(conj) = self.subordinating_conjunction().transpose()? {
            let ext = self.dependent_clause()?;
            dependents.push((conj, ext));
        }
        Ok(Clause {
            independent,
            dependents,
        })
    }

    pub fn independent_clause(&mut self) -> Result<IndependentClause> {
        self.subject_verb_clause()
    }

    pub fn dependent_clause(&mut self) -> Result<DependentClause> {
        todo!()
    }

    /// `coordinating_conjunction -> "for" | "and" | "nor" | "but" | "or" | "yet" | "so"`
    pub fn coordinating_conjunction(&mut self) -> Option<Result<CoordinatingConjunction>> {
        todo!()
    }

    // TODO: there are more than this! some are multiple words!
    /// `conjunctive_adverb -> "moreover" | "however" | "indeed" | "therefore"`
    pub fn conjunctive_adverb(&mut self) -> Option<Result<ConjunctiveAdverb>> {
        todo!()
    }

    // TODO: there are more than this! some are multiple words!
    /// `subordinating_conjunction -> "if" | "as" | "when" | "where" | "until" | "so" | "unless"`
    pub fn subordinating_conjunction(&mut self) -> Option<Result<SubordinatingConjunction>> {
        todo!()
    }

    pub fn subject_verb_clause(&mut self) -> Result<IndependentClause> {
        todo!()
    }

    pub fn subject_phrase(&mut self) -> Result<SubjectPhrase> {
        todo!()
    }

    pub fn verb_phrase(&mut self) -> Result<VerbPhrase> {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub paragraphs: Vec<Paragraph>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
    pub sentences: Vec<Sentence>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sentence {
    pub first: Clause,
    pub rest: Vec<(Conjunction, Clause)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CoordinatingConjunction {
    For,
    And,
    Nor,
    But,
    Or,
    Yet,
    So,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConjunctiveAdverb {
    Moreover,
    However,
    Indeed,
    Therefore,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SubordinatingConjunction {
    If,
    As,
    When,
    Where,
    Until,
    So,
    Unless,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Conjunction {
    Coordinating {
        comma: FixedUsizeSpan<{ Punctuation::Comma.len() }>,
        conj: CoordinatingConjunction,
    },
    ConjunctiveAdverb {
        semi: FixedUsizeSpan<{ Punctuation::Semi.len() }>,
        adv: ConjunctiveAdverb,
        comma: FixedUsizeSpan<{ Punctuation::Comma.len() }>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    pub independent: IndependentClause,
    pub dependents: Vec<(SubordinatingConjunction, DependentClause)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndependentClause {}

#[derive(Debug, Clone, PartialEq)]
pub struct DependentClause {}

#[derive(Debug, Clone, PartialEq)]
pub struct SubjectPhrase {}

#[derive(Debug, Clone, PartialEq)]
pub struct VerbPhrase {}
