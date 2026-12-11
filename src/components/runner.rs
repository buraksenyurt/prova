use std::sync::Arc;
use std::time::Duration;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::question::{self, ChoiceMode};
use crate::app::{AppState, Screen, Session, now_ms, use_app};
use crate::domain::{Attempt, Mode, Outcome};
use crate::i18n::{I18n, use_i18n};

#[component]
pub fn Runner() -> impl IntoView {
    let i18n = use_i18n();
    let app = use_app();
    let Some(session) = app.session.get_untracked() else {
        app.go(Screen::Home);
        return ().into_any();
    };
    if app.attempt.with_untracked(|a| a.is_none()) {
        app.go(Screen::Intro);
        return ().into_any();
    }

    let now = use_clock(app);
    let mode = app
        .attempt
        .with_untracked(|a| a.as_ref().map(|a| a.mode))
        .unwrap_or(Mode::Practice);
    let actions = Actions {
        app,
        mode,
        confirm: RwSignal::new(false),
        map_open: RwSignal::new(false),
    };

    let keys = window_event_listener(leptos::ev::keydown, move |ev: web_sys::KeyboardEvent| {
        actions.on_key(&ev)
    });
    on_cleanup(move || keys.remove());

    view! {
        <section class="runner">
            <RunBar actions now title=session.quiz.title.clone() />
            <div class="run-layout">
                <article class="card question-card" data-testid="question">
                    <QuestionCard actions session=session.clone() />
                    <Show when=move || app.grade_failed.get()>
                        <div class="alert error">{move || i18n.t().grading_failed}</div>
                    </Show>
                </article>
                <QuestionMap actions session />
            </div>
            <FinishDialog actions />
        </section>
    }
    .into_any()
}

/// A clock signal that ticks twice a second for as long as the runner is shown,
/// and ends the exam by itself when the time is up.
fn use_clock(app: AppState) -> RwSignal<f64> {
    let now = RwSignal::new(now_ms());
    let ticker =
        set_interval_with_handle(move || now.set(now_ms()), Duration::from_millis(500)).ok();
    on_cleanup(move || {
        if let Some(t) = ticker {
            t.clear();
        }
    });

    Effect::new(move |_| {
        let t = now.get();
        let timed_out = app.attempt.with_untracked(|a| {
            a.as_ref()
                .is_some_and(|a| !a.is_finished() && a.is_timed_out(t))
        });
        if timed_out {
            app.finish();
        }
    });
    now
}

// ---------- actions ----------

/// Everything the runner's controls and keyboard shortcuts can do.
#[derive(Clone, Copy)]
struct Actions {
    app: AppState,
    mode: Mode,
    /// The "finish the test?" dialog is open.
    confirm: RwSignal<bool>,
    /// The question map is open (it is a drawer on small screens).
    map_open: RwSignal<bool>,
}

impl Actions {
    /// Runs `f` on the attempt with the current position, if there is an attempt.
    fn on_current(self, f: impl FnOnce(&mut Attempt, usize)) {
        self.app.attempt.update(|a| {
            if let Some(a) = a {
                let p = a.current;
                f(a, p);
            }
        });
    }

    /// Selects a choice (index into `question.choices`). Practice mode grades it at once.
    fn pick(self, choice: usize) {
        let mut to_grade = None;
        self.on_current(|a, p| {
            if a.select(p, choice) && a.mode == Mode::Practice {
                to_grade = Some(p);
            }
        });
        if let Some(p) = to_grade {
            self.app.grade(vec![p], || ());
        }
    }

    /// Selects the choice shown at display position `k` (A = 0).
    fn pick_display(self, k: usize) {
        let choice = self.app.attempt.with_untracked(|a| {
            a.as_ref()
                .and_then(|a| a.current_slot().choice_order.get(k).copied())
        });
        if let Some(c) = choice {
            self.pick(c);
        }
    }

    fn strike(self, choice: usize) {
        self.on_current(|a, p| a.toggle_eliminated(p, choice));
    }

    fn flag(self) {
        self.on_current(|a, p| a.toggle_flag(p));
    }

    fn clear(self) {
        self.on_current(|a, p| a.clear(p));
    }

    fn next(self) {
        self.app
            .attempt
            .update(|a| a.iter_mut().for_each(|a| a.next()));
    }

    fn prev(self) {
        self.app
            .attempt
            .update(|a| a.iter_mut().for_each(|a| a.prev()));
    }

    fn go_to(self, p: usize) {
        self.app
            .attempt
            .update(|a| a.iter_mut().for_each(|a| a.go_to(p)));
        self.map_open.set(false);
    }

    /// Finishes at once when nothing is left in practice mode, otherwise asks first.
    fn request_finish(self) {
        let unanswered = self
            .app
            .attempt
            .with_untracked(|a| a.as_ref().map_or(0, |a| a.unanswered()));
        if self.mode == Mode::Practice && unanswered == 0 {
            self.app.finish();
        } else {
            self.confirm.set(true);
        }
    }

    fn on_key(self, ev: &web_sys::KeyboardEvent) {
        if ev.ctrl_key() || ev.meta_key() || ev.alt_key() || typing_in_field(ev) {
            return;
        }
        let key = ev.key();
        if self.confirm.get_untracked() {
            if key == "Escape" {
                self.confirm.set(false);
            }
            return;
        }
        let Some(action) = key_action(&key) else {
            return;
        };
        match action {
            KeyAction::Next => self.next(),
            KeyAction::Prev => self.prev(),
            KeyAction::Flag => self.flag(),
            KeyAction::CloseMap => self.map_open.set(false),
            KeyAction::Pick(k) => self.pick_display(k),
        }
        ev.prevent_default();
    }
}

fn typing_in_field(ev: &web_sys::KeyboardEvent) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|el| matches!(el.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA"))
}

/// What a key press does while a question is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyAction {
    Next,
    Prev,
    Flag,
    CloseMap,
    /// Display position of a choice: `A`/`1` = 0.
    Pick(usize),
}

fn key_action(key: &str) -> Option<KeyAction> {
    match key {
        "ArrowRight" => Some(KeyAction::Next),
        "ArrowLeft" => Some(KeyAction::Prev),
        "f" | "F" => Some(KeyAction::Flag),
        "Escape" => Some(KeyAction::CloseMap),
        _ => {
            let mut chars = key.chars();
            let c = chars.next()?.to_ascii_lowercase();
            if chars.next().is_some() {
                return None;
            }
            match c {
                'a'..='h' => Some(KeyAction::Pick(c as usize - 'a' as usize)),
                '1'..='9' => Some(KeyAction::Pick(c as usize - '1' as usize)),
                _ => None,
            }
        }
    }
}

// ---------- top bar ----------

#[component]
fn RunBar(actions: Actions, now: RwSignal<f64>, title: String) -> impl IntoView {
    let i18n = use_i18n();
    let app = actions.app;

    let progress = move || {
        app.attempt.with(|a| {
            a.as_ref()
                .map_or((0, 1), |a| (a.answered(), a.len().max(1)))
        })
    };

    let timer = move || {
        let t = now.get();
        app.attempt.with(|a| {
            let a = a.as_ref()?;
            let (label, value, urgent) = match a.remaining_ms(t) {
                Some(left) => (i18n.t().time_left, i18n.lang().clock(left), left < 60_000.0),
                None => (i18n.t().elapsed, i18n.lang().clock(a.elapsed_ms(t)), false),
            };
            Some(view! {
                <span class="timer" class:urgent=urgent title=label>
                    "⏱ "
                    {value}
                </span>
            })
        })
    };

    view! {
        <div class="run-bar card">
            <div class="run-title">
                <strong>{title}</strong>
                <span class="muted small">
                    {move || {
                        let (n, total) = progress();
                        i18n.lang().answered_of(n, total)
                    }}
                </span>
            </div>
            <div class="progress" aria-hidden="true">
                <div
                    class="progress-fill"
                    style:width=move || {
                        let (n, total) = progress();
                        format!("{}%", n * 100 / total)
                    }
                ></div>
            </div>
            <div class="run-actions">
                {timer}
                <button
                    class="btn small map-toggle"
                    on:click=move |_| actions.map_open.update(|o| *o = !*o)
                >
                    "▦"
                    <span class="btn-label">{move || i18n.t().question_map}</span>
                </button>
                <button
                    class="btn small primary"
                    data-testid="finish"
                    on:click=move |_| actions.request_finish()
                >
                    {move || i18n.t().finish}
                </button>
            </div>
        </div>
    }
}

// ---------- question card ----------

#[component]
fn QuestionCard(actions: Actions, session: Arc<Session>) -> impl IntoView {
    let i18n = use_i18n();
    let pick = Callback::new(move |c: usize| actions.pick(c));
    let strike = Callback::new(move |c: usize| actions.strike(c));

    move || {
        actions.app.attempt.with(|a| {
            let a = a.as_ref()?;
            let pos = a.current;
            let slot = &a.slots[pos];
            let quiz = &session.quiz;
            let reveal = a.mode == Mode::Practice && slot.answer.is_some();
            let choice_mode = ChoiceMode {
                reveal,
                locked: a.is_locked(pos),
                on_pick: Some(pick),
                on_strike: Some(strike),
            };
            let place = Place {
                pos,
                is_last: pos + 1 == a.len(),
                answered: slot.answer.is_some(),
            };
            Some(view! {
                <div class="q-head">
                    <span class="q-number">{i18n.lang().question_of(pos + 1, a.len())}</span>
                    <div class="q-topics">{question::topics(quiz, slot)}</div>
                    {flag_button(actions, slot.flagged, i18n)}
                </div>
                {question::stem(quiz, slot)}
                {question::choices(quiz, slot, choice_mode, i18n)}
                {reveal.then(|| question::feedback(quiz, slot, i18n))}
                {question_nav(actions, place, i18n)}
            })
        })
    }
}

fn flag_button(actions: Actions, flagged: bool, i18n: I18n) -> impl IntoView + use<> {
    view! {
        <button
            class="btn small flag-btn"
            class:active=flagged
            on:click=move |_| actions.flag()
            aria-pressed=flagged.to_string()
        >
            "⚑ "
            {move || if flagged { i18n.t().unflag } else { i18n.t().flag }}
        </button>
    }
}

/// Where the shown question sits in the attempt; decides the navigation buttons.
#[derive(Clone, Copy)]
struct Place {
    pos: usize,
    is_last: bool,
    answered: bool,
}

fn question_nav(actions: Actions, place: Place, i18n: I18n) -> impl IntoView + use<> {
    let mode = actions.mode;
    let clear = (mode == Mode::Exam && place.answered).then(|| {
        view! {
            <button class="btn link" on:click=move |_| actions.clear()>
                {move || i18n.t().clear_answer}
            </button>
        }
    });
    let forward = if place.is_last {
        let label = move || {
            if mode == Mode::Practice {
                i18n.t().see_results
            } else {
                i18n.t().finish
            }
        };
        view! {
            <button
                class="btn primary"
                data-testid="see-results"
                on:click=move |_| actions.request_finish()
            >
                {label}
            </button>
        }
        .into_any()
    } else {
        view! {
            <button
                class="btn"
                class:primary=mode == Mode::Exam || place.answered
                data-testid="next"
                on:click=move |_| actions.next()
            >
                {move || i18n.t().next}
                " →"
            </button>
        }
        .into_any()
    };

    view! {
        <div class="q-nav">
            <button class="btn" on:click=move |_| actions.prev() disabled=place.pos == 0>
                "← "
                {move || i18n.t().prev}
            </button>
            {clear}
            {forward}
        </div>
    }
}

// ---------- question map ----------

#[component]
fn QuestionMap(actions: Actions, session: Arc<Session>) -> impl IntoView {
    let i18n = use_i18n();
    let items = move || {
        actions.app.attempt.with(|a| {
            let a = a.as_ref()?;
            Some(
                (0..a.len())
                    .map(|p| {
                        let class = map_item_class(a, &session, p);
                        view! {
                            <button class=class on:click=move |_| actions.go_to(p)>
                                {(p + 1).to_string()}
                            </button>
                        }
                    })
                    .collect_view(),
            )
        })
    };

    view! {
        <aside class="qmap card" class:open=move || actions.map_open.get()>
            <div class="qmap-head">
                <strong>{move || i18n.t().question_map}</strong>
                <button class="icon-btn map-close" on:click=move |_| actions.map_open.set(false)>
                    "✕"
                </button>
            </div>
            <div class="qmap-grid">{items}</div>
            <div class="legend small muted">
                <span>
                    <i class="dot answered"></i>
                    {move || i18n.t().legend_answered}
                </span>
                <span>
                    <i class="dot flagged"></i>
                    {move || i18n.t().legend_flagged}
                </span>
            </div>
            <p class="small muted shortcuts">{move || i18n.t().shortcuts}</p>
        </aside>
    }
}

fn map_item_class(a: &Attempt, session: &Session, p: usize) -> String {
    let slot = &a.slots[p];
    // Outcomes are only shown while practising; in an exam they wait for the results.
    let outcome = match a.mode {
        Mode::Practice => a.outcome(&session.quiz, p),
        Mode::Exam => None,
    };
    item_class(p == a.current, slot.answer.is_some(), slot.flagged, outcome)
}

fn item_class(current: bool, answered: bool, flagged: bool, outcome: Option<Outcome>) -> String {
    let mut class = String::from("qmap-item");
    let parts = [
        (current, " current"),
        (answered, " answered"),
        (flagged, " flagged"),
        (outcome == Some(Outcome::Correct), " correct"),
        (outcome == Some(Outcome::Wrong), " wrong"),
    ];
    for (on, name) in parts {
        if on {
            class.push_str(name);
        }
    }
    class
}

// ---------- finish dialog ----------

#[component]
fn FinishDialog(actions: Actions) -> impl IntoView {
    let i18n = use_i18n();
    let app = actions.app;
    let confirm = actions.confirm;
    let message = move || {
        let n = app
            .attempt
            .with(|a| a.as_ref().map_or(0, |a| a.unanswered()));
        if n == 0 {
            i18n.t().confirm_all_answered.to_string()
        } else {
            i18n.lang().unanswered_warning(n)
        }
    };

    view! {
        <Show when=move || confirm.get()>
            <div class="modal-backdrop" on:click=move |_| confirm.set(false)>
                <div
                    class="modal card"
                    role="dialog"
                    aria-modal="true"
                    on:click=|ev| ev.stop_propagation()
                >
                    <h3>{move || i18n.t().confirm_title}</h3>
                    <p>{message}</p>
                    <div class="row end">
                        <button class="btn ghost" on:click=move |_| confirm.set(false)>
                            {move || i18n.t().cancel}
                        </button>
                        <button
                            class="btn primary"
                            data-testid="confirm-finish"
                            on:click=move |_| {
                                confirm.set(false);
                                app.finish();
                            }
                        >
                            {move || i18n.t().confirm_yes}
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_flag_and_escape() {
        assert_eq!(key_action("ArrowRight"), Some(KeyAction::Next));
        assert_eq!(key_action("ArrowLeft"), Some(KeyAction::Prev));
        assert_eq!(key_action("f"), Some(KeyAction::Flag));
        assert_eq!(key_action("F"), Some(KeyAction::Flag));
        assert_eq!(key_action("Escape"), Some(KeyAction::CloseMap));
    }

    #[test]
    fn letters_and_digits_pick_by_display_position() {
        assert_eq!(key_action("a"), Some(KeyAction::Pick(0)));
        assert_eq!(key_action("C"), Some(KeyAction::Pick(2)));
        assert_eq!(key_action("h"), Some(KeyAction::Pick(7)));
        assert_eq!(key_action("1"), Some(KeyAction::Pick(0)));
        assert_eq!(key_action("9"), Some(KeyAction::Pick(8)));
    }

    #[test]
    fn other_keys_are_ignored() {
        for key in ["i", "z", "0", "Enter", "Tab", " ", "ArrowUp", ""] {
            assert_eq!(key_action(key), None, "{key:?}");
        }
    }

    #[test]
    fn map_item_classes() {
        assert_eq!(item_class(false, false, false, None), "qmap-item");
        assert_eq!(
            item_class(true, true, true, Some(Outcome::Correct)),
            "qmap-item current answered flagged correct"
        );
        assert_eq!(
            item_class(false, true, false, Some(Outcome::Wrong)),
            "qmap-item answered wrong"
        );
        assert_eq!(
            item_class(false, false, false, Some(Outcome::Empty)),
            "qmap-item"
        );
    }
}
