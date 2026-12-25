use std::collections::HashSet;

use couple_quiz_questions::{
    list_questions, pick_question, pick_questions, Category, Filter, Question, QuestionType,
    UnknownName, QUESTIONS,
};

fn ids(questions: &[&Question]) -> Vec<&'static str> {
    questions.iter().map(|q| q.id).collect()
}

#[test]
fn deck_has_162_unique_questions() {
    assert_eq!(QUESTIONS.len(), 162);
    let ids: HashSet<_> = QUESTIONS.iter().map(|q| q.id).collect();
    let texts: HashSet<_> = QUESTIONS.iter().map(|q| q.text.to_lowercase()).collect();
    assert_eq!((ids.len(), texts.len()), (162, 162));
}

#[test]
fn every_question_has_unrepeated_categories() {
    for q in &QUESTIONS {
        let unique: HashSet<_> = q.categories.iter().collect();
        assert!(!unique.is_empty(), "{}", q.id);
        assert_eq!(unique.len(), q.categories.len(), "{}", q.id);
    }
}

#[test]
fn every_type_and_category_pair_has_questions() {
    for question_type in QuestionType::ALL {
        for category in Category::ALL {
            let filter = Filter::new()
                .question_type(question_type)
                .category(category);
            let found = list_questions(filter);
            assert!(!found.is_empty(), "{question_type} / {category}");
            assert!(found.iter().all(|q| q.question_type == question_type));
            assert!(found.iter().all(|q| q.categories.contains(&category)));
        }
    }
}

#[test]
fn an_empty_filter_lists_the_deck_in_order() {
    assert!(list_questions(Filter::new()).into_iter().eq(&QUESTIONS));
}

#[test]
fn seeds_vary_the_pick() {
    let picked: HashSet<_> = (0..50)
        .map(|seed| pick_question(Filter::new(), Some(&seed.to_string())))
        .collect();
    assert!(picked.len() > 25);
}

#[test]
fn unseeded_picks_are_random_and_never_repeat_a_card() {
    let hands: HashSet<_> = (0..20)
        .map(|_| ids(&pick_questions(10, Filter::new(), None)))
        .collect();
    assert!(hands.len() > 1);
    for hand in hands {
        assert_eq!(hand.iter().collect::<HashSet<_>>().len(), 10);
    }
}

#[test]
fn count_is_capped_at_what_matches() {
    let all = pick_questions(10_000, Filter::new(), Some("1"));
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), QUESTIONS.len());
    assert!(pick_questions(0, Filter::new(), None).is_empty());
}

#[test]
fn names_round_trip() {
    for t in QuestionType::ALL {
        assert_eq!(t.to_string().parse(), Ok(t));
    }
    for c in Category::ALL {
        assert_eq!(c.to_string().parse(), Ok(c));
    }
    let unknown = UnknownName("Food".into());
    assert_eq!("Food".parse::<Category>(), Err(unknown));
}

/// The remaining tests compare with the npm library (see fixtures/generate.mjs).
#[test]
fn deck_matches_the_npm_library() {
    let ours: String = QUESTIONS
        .iter()
        .map(|q| {
            let categories: Vec<_> = q.categories.iter().map(|c| c.as_str()).collect();
            format!(
                "{}\t{}\t{}\t{}\n",
                q.id,
                q.question_type,
                categories.join(","),
                q.text
            )
        })
        .collect();
    assert_eq!(ours, include_str!("fixtures/deck.tsv"));
}

#[test]
fn seeded_picks_match_the_npm_library() {
    let mut cases = 0;
    for line in include_str!("fixtures/picks.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [count, question_type, category, seed, expected] = fields[..] else {
            panic!("bad fixture line: {line}");
        };
        let mut filter = Filter::new();
        if question_type != "-" {
            filter = filter.question_type(question_type.parse().unwrap());
        }
        if category != "-" {
            filter = filter.category(category.parse().unwrap());
        }
        let picked = pick_questions(count.parse().unwrap(), filter, Some(seed));
        assert_eq!(ids(&picked).join(","), expected, "{line}");
        cases += 1;
    }
    assert_eq!(cases, 236);
}
