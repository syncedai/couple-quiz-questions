//! A deck of quiz questions for couples, with a picker that can be seeded.
//!
//! Three games share the deck: would-you-rather, the newlywed game and guess my
//! answer (see [`QuestionType`]). Every question also has one or more topics
//! ([`Category`]). Narrow the deck with a [`Filter`], then list or pick.
//!
//! ```
//! use couple_quiz_questions::{pick_question, pick_questions, Category, Filter, QuestionType};
//!
//! // Anything, at random.
//! let any = pick_question(Filter::new(), None).unwrap();
//! println!("{}", any.text);
//!
//! // The same seed and filter always deal the same cards.
//! let travel = Filter::new()
//!     .question_type(QuestionType::WouldYouRather)
//!     .category(Category::Travel);
//! let cards = pick_questions(2, travel, Some("friday"));
//! assert_eq!(cards[0].id, "wyr-003");
//! assert_eq!(cards[1].id, "wyr-009");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::str::FromStr;

mod deck;

pub use deck::QUESTIONS;

/// The game a question belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestionType {
    /// Two options; choose one and defend it.
    WouldYouRather,
    /// Answer about your partner, then check with them.
    NewlywedGame,
    /// Keep your own answer secret while your partner guesses it.
    GuessMyAnswer,
}

impl QuestionType {
    /// Every type, in deck order.
    pub const ALL: [Self; 3] = [
        Self::WouldYouRather,
        Self::NewlywedGame,
        Self::GuessMyAnswer,
    ];

    /// The name used in text, for example `"would-you-rather"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WouldYouRather => "would-you-rather",
            Self::NewlywedGame => "newlywed-game",
            Self::GuessMyAnswer => "guess-my-answer",
        }
    }
}

/// A topic. Questions can have more than one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Category {
    Food,
    Travel,
    Home,
    Romance,
    Habits,
    Memories,
    Future,
    Silly,
    Money,
    Entertainment,
}

impl Category {
    /// Every category.
    pub const ALL: [Self; 10] = [
        Self::Food,
        Self::Travel,
        Self::Home,
        Self::Romance,
        Self::Habits,
        Self::Memories,
        Self::Future,
        Self::Silly,
        Self::Money,
        Self::Entertainment,
    ];

    /// The name used in text, for example `"food"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Travel => "travel",
            Self::Home => "home",
            Self::Romance => "romance",
            Self::Habits => "habits",
            Self::Memories => "memories",
            Self::Future => "future",
            Self::Silly => "silly",
            Self::Money => "money",
            Self::Entertainment => "entertainment",
        }
    }
}

impl fmt::Display for QuestionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for QuestionType {
    type Err = UnknownName;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let found = Self::ALL.into_iter().find(|t| t.as_str() == s);
        found.ok_or_else(|| UnknownName(s.to_string()))
    }
}

impl FromStr for Category {
    type Err = UnknownName;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let found = Self::ALL.into_iter().find(|c| c.as_str() == s);
        found.ok_or_else(|| UnknownName(s.to_string()))
    }
}

/// The text is not the name of a [`QuestionType`] or [`Category`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownName(pub String);

impl fmt::Display for UnknownName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown name: {:?}", self.0)
    }
}

impl std::error::Error for UnknownName {}

/// One card of the deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Question {
    /// Permanent identifier, for example `"wyr-003"`.
    pub id: &'static str,
    /// The game it is for.
    pub question_type: QuestionType,
    /// Its topics; never empty.
    pub categories: &'static [Category],
    /// The question itself.
    pub text: &'static str,
}

/// Which questions to consider. An empty filter matches the whole deck.
///
/// ```
/// use couple_quiz_questions::{Category, Filter, QuestionType, QUESTIONS};
///
/// let filter = Filter::new()
///     .question_type(QuestionType::NewlywedGame)
///     .category(Category::Food);
/// let matching = QUESTIONS.iter().filter(|q| filter.matches(q)).count();
/// assert!(matching > 0);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Filter {
    question_type: Option<QuestionType>,
    category: Option<Category>,
}

impl Filter {
    /// A filter that matches every question.
    pub const fn new() -> Self {
        Self {
            question_type: None,
            category: None,
        }
    }

    /// Only questions of this type.
    #[must_use]
    pub const fn question_type(mut self, question_type: QuestionType) -> Self {
        self.question_type = Some(question_type);
        self
    }

    /// Only questions that have this category.
    #[must_use]
    pub const fn category(mut self, category: Category) -> Self {
        self.category = Some(category);
        self
    }

    /// Whether `question` passes the filter.
    pub fn matches(&self, question: &Question) -> bool {
        self.question_type
            .map_or(true, |t| question.question_type == t)
            && self
                .category
                .map_or(true, |c| question.categories.contains(&c))
    }
}

/// Questions matching the filter, in deck order.
///
/// ```
/// use couple_quiz_questions::{list_questions, Category, Filter, QUESTIONS};
///
/// assert_eq!(list_questions(Filter::new()).len(), QUESTIONS.len());
/// for question in list_questions(Filter::new().category(Category::Silly)) {
///     assert!(question.categories.contains(&Category::Silly));
/// }
/// ```
pub fn list_questions(filter: Filter) -> Vec<&'static Question> {
    QUESTIONS.iter().filter(|q| filter.matches(q)).collect()
}

/// Picks up to `count` different questions, fewer if the filter matches fewer.
///
/// With a seed, the same seed, filter and count always give the same questions.
/// With `None`, every call is random.
///
/// ```
/// use couple_quiz_questions::{pick_questions, Filter};
///
/// let round = pick_questions(5, Filter::new(), Some("game night 12"));
/// assert_eq!(round.len(), 5);
/// assert_eq!(round, pick_questions(5, Filter::new(), Some("game night 12")));
/// ```
pub fn pick_questions(count: usize, filter: Filter, seed: Option<&str>) -> Vec<&'static Question> {
    let mut pool = list_questions(filter);
    let mut state = seed.map_or_else(random_state, hash);
    let size = count.min(pool.len());
    // Partial Fisher-Yates shuffle: only the first `size` slots are needed.
    for i in 0..size {
        let left = (pool.len() - i) as u64;
        // Scale the 32-bit number to 0..left.
        let offset = (u64::from(next_random(&mut state)) * left) >> 32;
        pool.swap(i, i + offset as usize);
    }
    pool.truncate(size);
    pool
}

/// Picks one question, or `None` if nothing matches the filter.
///
/// ```
/// use couple_quiz_questions::{pick_question, Category, Filter};
///
/// let question = pick_question(Filter::new().category(Category::Money), Some("7"));
/// assert_eq!(question, pick_question(Filter::new().category(Category::Money), Some("7")));
/// ```
pub fn pick_question(filter: Filter, seed: Option<&str>) -> Option<&'static Question> {
    pick_questions(1, filter, seed).pop()
}

/// FNV-1a over the characters of the seed. The npm package does the same, so seeds carry over.
fn hash(seed: &str) -> u32 {
    seed.chars().fold(0x811c_9dc5, |hash, c| {
        (hash ^ u32::from(c)).wrapping_mul(0x0100_0193)
    })
}

/// A different start for every call: the standard library keys its hash maps randomly.
fn random_state() -> u32 {
    RandomState::new().build_hasher().finish() as u32
}

/// One step of the mulberry32 generator.
fn next_random(state: &mut u32) -> u32 {
    *state = state.wrapping_add(0x6d2b_79f5);
    let mut t = (*state ^ (*state >> 15)).wrapping_mul(*state | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    t ^ (t >> 14)
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
