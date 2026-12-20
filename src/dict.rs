use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Meaning {
    Noun,
    Verb,
    Adverb,
    Adjective,
}

/// Not a dictionary ADT; a language dictionary (which may or may not be defined using a dictionary ADT).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dictionary {
    definitions: HashMap<String, HashSet<Meaning>>,
}

impl<K: Into<String>, V: IntoIterator<Item = Meaning>> FromIterator<(K, V)> for Dictionary {
    #[inline]
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        Self {
            definitions: iter
                .into_iter()
                .map(|(k, v)| (k.into(), FromIterator::from_iter(v)))
                .collect(),
        }
    }
}

impl Dictionary {
    pub fn new() -> Self {
        Self {
            definitions: HashMap::new(),
        }
    }

    pub fn find<'dict, Q>(&'dict self, word: &Q) -> impl Iterator<Item = &'dict Meaning>
    where
        String: std::borrow::Borrow<Q>,
        Q: ?Sized + std::hash::Hash + Eq,
    {
        self.definitions.get(word).into_flat_iter()
    }
}
