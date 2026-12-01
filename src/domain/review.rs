//! Review deck: questions the student got wrong come back on a Leitner
//! schedule until they are learned. One deck per quiz, keyed by question id.
//!
//! - A miss (a wrong answer, or an empty one in exam mode) puts the question
//!   in box 1, due at once.
//! - A correct answer to a *due* question moves it up one box; the next review
//!   is 1, 3, 7 or 14 days later. A correct answer in the last box means the
//!   question is learned and it leaves the deck.
//! - A correct answer before the question is due changes nothing, so solving
//!   the same quiz again right away does not empty the deck.
//! - An empty answer in practice mode is ignored: the student may simply have
//!   finished before reaching the question.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::attempt::{Attempt, Mode, Outcome};
use super::quiz::Quiz;

pub const DAY_MS: f64 = 86_400_000.0;

/// Days until the next review after moving up into box 2, 3, 4 and 5.
const INTERVAL_DAYS: [f64; 4] = [1.0, 3.0, 7.0, 14.0];
/// The last box; a correct answer here means the question is learned.
pub const LAST_BOX: u8 = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewCard {
    /// 1..=LAST_BOX
    pub level: u8,
    pub due_ms: f64,
    /// How many times the question was missed in total.
    pub misses: u32,
    pub last_seen_ms: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReviewDeck {
    /// By question id.
    pub cards: BTreeMap<String, ReviewCard>,
}

/// What one finished attempt changed in the deck.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReviewUpdate {
    /// Questions put (back) into box 1.
    pub missed: usize,
    /// Questions that moved up a box but are not learned yet.
    pub promoted: usize,
    /// Questions that left the deck.
    pub learned: usize,
}

impl ReviewDeck {
    /// Records every graded question of a finished attempt.
    pub fn record(&mut self, quiz: &Quiz, attempt: &Attempt, now_ms: f64) -> ReviewUpdate {
        self.retain_in(quiz);
        let mut update = ReviewUpdate::default();
        for p in 0..attempt.len() {
            let Some(outcome) = attempt.outcome(quiz, p) else {
                continue;
            };
            let id = &quiz.questions[attempt.slots[p].question].id.0;
            match outcome {
                Outcome::Wrong => self.miss(id, now_ms, &mut update),
                Outcome::Empty if attempt.mode == Mode::Exam => self.miss(id, now_ms, &mut update),
                Outcome::Empty => {}
                Outcome::Correct => self.hit(id, now_ms, &mut update),
            }
        }
        update
    }

    fn miss(&mut self, id: &str, now_ms: f64, update: &mut ReviewUpdate) {
        let card = self.cards.entry(id.to_string()).or_insert(ReviewCard {
            level: 1,
            due_ms: now_ms,
            misses: 0,
            last_seen_ms: now_ms,
        });
        card.level = 1;
        card.due_ms = now_ms;
        card.misses += 1;
        card.last_seen_ms = now_ms;
        update.missed += 1;
    }

    fn hit(&mut self, id: &str, now_ms: f64, update: &mut ReviewUpdate) {
        let Some(card) = self.cards.get_mut(id) else {
            return;
        };
        card.last_seen_ms = now_ms;
        if card.due_ms > now_ms {
            return;
        }
        if card.level >= LAST_BOX {
            self.cards.remove(id);
            update.learned += 1;
            return;
        }
        card.level += 1;
        card.due_ms = now_ms + INTERVAL_DAYS[usize::from(card.level) - 2] * DAY_MS;
        update.promoted += 1;
    }

    /// Drops questions that are no longer in the quiz (its content changed).
    pub fn retain_in(&mut self, quiz: &Quiz) {
        self.cards
            .retain(|id, _| quiz.questions.iter().any(|q| q.id.0 == *id));
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn due_count(&self, now_ms: f64) -> usize {
        self.cards.values().filter(|c| c.due_ms <= now_ms).count()
    }

    /// Due questions as indices into `quiz.questions`, in quiz order.
    pub fn due_questions(&self, quiz: &Quiz, now_ms: f64) -> Vec<usize> {
        quiz.questions
            .iter()
            .enumerate()
            .filter(|(_, q)| self.cards.get(&q.id.0).is_some_and(|c| c.due_ms <= now_ms))
            .map(|(i, _)| i)
            .collect()
    }

    /// When the next question becomes due, if none is due yet.
    pub fn next_due_ms(&self, now_ms: f64) -> Option<f64> {
        if self.due_count(now_ms) > 0 {
            return None;
        }
        self.cards.values().map(|c| c.due_ms).reduce(f64::min)
    }
}

/// Whole days from `now` until `at`, rounded up (at least 1).
pub fn days_until(now_ms: f64, at_ms: f64) -> u32 {
    (((at_ms - now_ms) / DAY_MS).ceil().max(1.0)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        AttemptOptions, Choice, ChoiceId, Question, QuestionId, QuizSettings, Verdict,
    };

    fn quiz(ids: &[&str]) -> Quiz {
        Quiz {
            id: "q".into(),
            title: "Q".into(),
            description: None,
            assets_base_url: None,
            settings: QuizSettings::default(),
            questions: ids
                .iter()
                .map(|id| Question {
                    id: QuestionId((*id).into()),
                    topics: Vec::new(),
                    stem: String::new(),
                    choices: ["a", "b"]
                        .iter()
                        .map(|c| Choice {
                            id: ChoiceId((*c).into()),
                            text: String::new(),
                        })
                        .collect(),
                    lock_choices: false,
                })
                .collect(),
        }
    }

    /// A finished attempt over all questions. `answers[i]`: Some(true) = correct,
    /// Some(false) = wrong, None = empty. The correct choice is always "a".
    fn attempt(quiz: &Quiz, mode: Mode, answers: &[Option<bool>]) -> Attempt {
        let mut a = Attempt::new(
            quiz,
            0,
            AttemptOptions {
                mode,
                shuffle_questions: false,
                shuffle_choices: false,
                time_limit_minutes: None,
                seed: 1,
                now_ms: 0.0,
                subset: None,
            },
        );
        for (p, ans) in answers.iter().enumerate() {
            if let Some(correct) = ans {
                a.select(p, if *correct { 0 } else { 1 });
            }
            a.set_verdict(
                p,
                Verdict {
                    correct_choice: ChoiceId("a".into()),
                    explanation: None,
                },
            );
        }
        a
    }

    const T0: f64 = 1_000.0 * DAY_MS;

    #[test]
    fn wrong_answers_enter_box_one_due_now() {
        let q = quiz(&["q1", "q2", "q3"]);
        let mut deck = ReviewDeck::default();
        let u = deck.record(
            &q,
            &attempt(&q, Mode::Practice, &[Some(false), Some(true), Some(false)]),
            T0,
        );
        assert_eq!(
            u,
            ReviewUpdate {
                missed: 2,
                promoted: 0,
                learned: 0
            }
        );
        assert_eq!(deck.len(), 2);
        assert_eq!(deck.due_count(T0), 2);
        assert_eq!(deck.due_questions(&q, T0), vec![0, 2]);
        assert_eq!(deck.cards["q1"].level, 1);
    }

    #[test]
    fn empty_counts_as_miss_only_in_exam_mode() {
        let q = quiz(&["q1"]);
        let mut deck = ReviewDeck::default();
        deck.record(&q, &attempt(&q, Mode::Practice, &[None]), T0);
        assert!(deck.is_empty());
        deck.record(&q, &attempt(&q, Mode::Exam, &[None]), T0);
        assert_eq!(deck.len(), 1);
    }

    #[test]
    fn correct_answers_climb_the_boxes_then_leave() {
        let q = quiz(&["q1"]);
        let mut deck = ReviewDeck::default();
        deck.record(&q, &attempt(&q, Mode::Practice, &[Some(false)]), T0);

        let mut now = T0;
        for (level, days) in [(2, 1.0), (3, 3.0), (4, 7.0), (5, 14.0)] {
            let u = deck.record(&q, &attempt(&q, Mode::Practice, &[Some(true)]), now);
            assert_eq!(u.promoted, 1);
            let card = &deck.cards["q1"];
            assert_eq!(card.level, level);
            assert_eq!(card.due_ms, now + days * DAY_MS);
            assert_eq!(deck.due_count(now), 0);
            assert_eq!(deck.next_due_ms(now), Some(card.due_ms));
            now = card.due_ms;
        }
        let u = deck.record(&q, &attempt(&q, Mode::Practice, &[Some(true)]), now);
        assert_eq!(
            u,
            ReviewUpdate {
                missed: 0,
                promoted: 0,
                learned: 1
            }
        );
        assert!(deck.is_empty());
    }

    #[test]
    fn early_correct_answer_does_not_promote() {
        let q = quiz(&["q1"]);
        let mut deck = ReviewDeck::default();
        deck.record(&q, &attempt(&q, Mode::Practice, &[Some(false)]), T0);
        deck.record(&q, &attempt(&q, Mode::Practice, &[Some(true)]), T0);
        let due = deck.cards["q1"].due_ms;
        assert_eq!(deck.cards["q1"].level, 2);

        let early = due - DAY_MS / 2.0;
        let u = deck.record(&q, &attempt(&q, Mode::Practice, &[Some(true)]), early);
        assert_eq!(u, ReviewUpdate::default());
        assert_eq!(deck.cards["q1"].level, 2);
        assert_eq!(deck.cards["q1"].due_ms, due);
        assert_eq!(deck.cards["q1"].last_seen_ms, early);
    }

    #[test]
    fn a_miss_sends_the_question_back_to_box_one() {
        let q = quiz(&["q1"]);
        let mut deck = ReviewDeck::default();
        deck.record(&q, &attempt(&q, Mode::Practice, &[Some(false)]), T0);
        deck.record(&q, &attempt(&q, Mode::Practice, &[Some(true)]), T0);
        let later = T0 + 2.0 * DAY_MS;
        deck.record(&q, &attempt(&q, Mode::Exam, &[Some(false)]), later);
        let card = &deck.cards["q1"];
        assert_eq!((card.level, card.due_ms, card.misses), (1, later, 2));
    }

    #[test]
    fn correct_answers_outside_the_deck_change_nothing() {
        let q = quiz(&["q1", "q2"]);
        let mut deck = ReviewDeck::default();
        let u = deck.record(&q, &attempt(&q, Mode::Exam, &[Some(true), Some(true)]), T0);
        assert_eq!(u, ReviewUpdate::default());
        assert!(deck.is_empty());
        assert_eq!(deck.next_due_ms(T0), None);
    }

    #[test]
    fn questions_removed_from_the_quiz_are_dropped() {
        let old = quiz(&["q1", "q2"]);
        let mut deck = ReviewDeck::default();
        deck.record(
            &old,
            &attempt(&old, Mode::Practice, &[Some(false), Some(false)]),
            T0,
        );
        let new = quiz(&["q2", "q3"]);
        deck.retain_in(&new);
        assert_eq!(deck.cards.keys().collect::<Vec<_>>(), vec!["q2"]);
        assert_eq!(deck.due_questions(&new, T0), vec![0]);
    }

    #[test]
    fn ungraded_positions_are_skipped() {
        let q = quiz(&["q1"]);
        let a = Attempt::new(
            &q,
            0,
            AttemptOptions {
                mode: Mode::Exam,
                shuffle_questions: false,
                shuffle_choices: false,
                time_limit_minutes: None,
                seed: 1,
                now_ms: 0.0,
                subset: None,
            },
        );
        let mut deck = ReviewDeck::default();
        assert_eq!(deck.record(&q, &a, T0), ReviewUpdate::default());
    }

    #[test]
    fn days_until_rounds_up() {
        assert_eq!(days_until(0.0, 1.0), 1);
        assert_eq!(days_until(0.0, DAY_MS), 1);
        assert_eq!(days_until(0.0, DAY_MS + 1.0), 2);
        assert_eq!(days_until(0.0, 7.0 * DAY_MS), 7);
    }
}
