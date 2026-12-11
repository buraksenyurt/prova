//! A shuffled exam is graded by choice id, not by display position: answering
//! every question with a wrong choice must never score, whatever the order.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use prova::domain::{Attempt, AttemptOptions, Mode, Outcome};
use prova::grading::{Grader, LocalGrader, Submission};
use prova::source::{Origin, from_text};

fn ready<T>(mut f: Pin<Box<dyn Future<Output = T>>>) -> T {
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("local grading should be ready at once"),
    }
}

#[test]
fn shuffled_exam_scores_only_correct_choices() {
    let file = "exams/ai-dev-final-00.md";
    let raw = std::fs::read_to_string(file).unwrap();
    let origin = Origin::Catalog {
        id: "ai-dev-final-00".into(),
        title: "t".into(),
        url: file.into(),
    };
    let loaded = from_text(raw, origin).unwrap();
    let quiz = loaded.parsed.quiz;
    let key = loaded.parsed.key.unwrap();
    let grader = LocalGrader::new(key.clone());

    for want_correct in [true, false] {
        let mut a = Attempt::new(
            &quiz,
            0,
            AttemptOptions {
                mode: Mode::Exam,
                shuffle_questions: true,
                shuffle_choices: true,
                time_limit_minutes: None,
                seed: 7,
                now_ms: 0.0,
                subset: None,
            },
        );
        // Learn the correct choice of every question from the grader itself.
        let probe: Vec<Submission> = a
            .slots
            .iter()
            .map(|s| Submission {
                question: quiz.questions[s.question].id.clone(),
                choice: None,
            })
            .collect();
        let correct = ready(grader.grade(probe)).unwrap();
        for (p, verdict) in correct.iter().enumerate() {
            let q = &quiz.questions[a.slots[p].question];
            let right = q.choice_index(&verdict.correct_choice).unwrap();
            let pick = if want_correct {
                right
            } else {
                (right + 1) % q.choices.len()
            };
            assert!(a.select(p, pick));
        }
        let subs: Vec<Submission> = a
            .slots
            .iter()
            .map(|s| {
                let q = &quiz.questions[s.question];
                Submission {
                    question: q.id.clone(),
                    choice: s.answer.map(|i| q.choices[i].id.clone()),
                }
            })
            .collect();
        for (p, v) in ready(grader.grade(subs)).unwrap().into_iter().enumerate() {
            a.set_verdict(p, v);
        }
        let score = (0..a.len())
            .filter(|&p| a.outcome(&quiz, p) == Some(Outcome::Correct))
            .count();
        assert_eq!(score, if want_correct { a.len() } else { 0 });
    }
}
