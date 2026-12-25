# couple-quiz-questions

How well do you know the person across the table? This Rust crate is a stack of 162 playful cards to find out, ready to drop into a CLI, a bot or a game server. All cards are compiled in, and the crate pulls in no other crates.

```sh
cargo add couple-quiz-questions
```

## Play a round

```rust
use couple_quiz_questions::{list_questions, pick_questions, Category, Filter, QuestionType};

// Three surprise cards for tonight.
for card in pick_questions(3, Filter::new(), None) {
    println!("({}) {}", card.question_type, card.text);
}

// Both players type the same word and see the same cards on their own screens.
let guessing = Filter::new().question_type(QuestionType::GuessMyAnswer);
let mine = pick_questions(4, guessing, Some("pineapple"));
let yours = pick_questions(4, guessing, Some("pineapple"));
assert_eq!(mine, yours);

// Browse a topic.
let about_money = list_questions(Filter::new().category(Category::Money));
println!("{} cards about money", about_money.len());
```

## What is on a card

- `id`: stays with the question for good, so you can store which ones were played.
- `question_type`: `WouldYouRather` (pick a side), `NewlywedGame` (predict your partner) or `GuessMyAnswer` (your partner predicts you).
- `categories`: from `Food`, `Travel`, `Home`, `Romance`, `Habits`, `Memories`, `Future`, `Silly`, `Money` and `Entertainment`.
- `text`: the words to read out.

Types and categories convert to and from their text names (`"newlywed-game"`, `"food"`) with `to_string` and `parse`.

A single call never deals a card twice. Ask for more cards than match and you get all that do; ask for zero and you get an empty `Vec`.

## Seeds across languages

There is a JavaScript twin, [couple-quiz-questions on npm](https://www.npmjs.com/package/couple-quiz-questions). It has the same cards and the same shuffling, so a seed deals the same hand in both, and the tests here check that against hands recorded from it. A numeric seed there, such as `7`, is `"7"` here. Two differences: the npm version throws when asked for zero cards, and only it contains an MCP server. New cards in a later release can change what a seed deals.

## Credits

The cards were written by the team that makes [Synced](https://syncedai.app/). Code and cards are under the MIT license.
