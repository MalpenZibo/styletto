//! What the slider and the stepper share: a scroll gathered into notches, and
//! the steps their owner has not answered yet.

use std::time::Duration;

use guido::prelude::*;
use guido::widgets::SCROLL_PIXELS_PER_LINE;

use crate::foundations::motion;

/// Adds `dy` to `left`, the pixels a scroll was short of a notch, and gives
/// the whole notches in them and the pixels short of the next. A notch is
/// Guido's `SCROLL_PIXELS_PER_LINE`, what a classic wheel's notch scrolls,
/// whatever sent the scroll: a touchpad's swipe steps as far as the same
/// distance on a wheel, a high-resolution wheel's eighths once a whole notch
/// is gathered. A scroll turning the other way drops what was left, so it
/// answers at once.
fn gather(left: f32, dy: f32) -> (f32, f32) {
    let left = if left * dy < 0.0 { 0.0 } else { left };
    let total = left + dy;
    let notches = (total / SCROLL_PIXELS_PER_LINE).trunc();
    // `%` is exact: what is left stays short of a notch, however large
    // the delta.
    (notches, total % SCROLL_PIXELS_PER_LINE)
}

/// Takes from `asks` those that `value`, the owner's, answers.
fn answer<T: PartialEq>(asks: &mut Vec<T>, value: T) {
    match asks.iter().position(|ask| *ask == value) {
        // A late answer: the steps asked after it still hold.
        Some(i) => {
            asks.drain(..=i);
        }
        // Anything else, a value of the owner's own or a change from
        // outside, is believed: the next step starts from it.
        None => asks.clear(),
    }
}

/// The run of steps under way on a control whose value its owner keeps, by
/// the wheel or, on a stepper, its arrows.
#[derive(Clone, Copy)]
pub(super) struct Wheel<T: 'static> {
    /// The steps the owner has not answered yet, in order: the last one is
    /// shown, and the next step starts from it, not from an answer on its
    /// way.
    asks: RwSignal<Vec<T>>,
    /// The pixels scrolled short of a notch, kept for the next event.
    scrolled: RwSignal<f32>,
}

impl<T: Copy + PartialEq + 'static> Wheel<T> {
    /// Follows `value`, the owner's, as the steps asked are written.
    pub(super) fn new(value: impl Fn() -> T + 'static) -> Self {
        let asks = create_signal(Vec::new());
        create_effect(move || {
            let value = value();
            asks.update(|asks| answer(asks, value));
        });
        // An answer may never come: the owner refused the step, or told only
        // where several ended, which tells nothing where that is the value it
        // had. So what is left unanswered is let go in time, counted again
        // from each step and each answer: a run of the effect takes the timer
        // of the one before with it.
        create_effect(move || {
            if asks.with(|asks| !asks.is_empty()) {
                let wait = Duration::from_millis(motion::ANSWER_MS);
                set_timeout(wait, move || asks.set(Vec::new()));
            }
        });
        Self {
            asks,
            scrolled: create_signal(0.0),
        }
    }

    /// The last step asked and not answered yet, followed.
    pub(super) fn held(self) -> Option<T> {
        self.asks.with(|asks| asks.last().copied())
    }

    /// [`held`](Self::held) as it is now.
    pub(super) fn held_untracked(self) -> Option<T> {
        self.asks.with_untracked(|asks| asks.last().copied())
    }

    /// Holds a step. Call it before telling the owner, so an answer given at
    /// once is seen catching up.
    pub(super) fn ask(self, value: T) {
        self.asks.update(|asks| asks.push(value));
    }

    /// The whole notches a scroll of `dy` completes, positive when it goes
    /// down; 0 for a delta that is not finite.
    pub(super) fn notches(self, dy: f32) -> f32 {
        if !dy.is_finite() {
            return 0.0;
        }
        let (notches, left) = gather(self.scrolled.get_untracked(), dy);
        self.scrolled.set(left);
        notches
    }

    /// Drops a scroll short of a notch, as the pointer leaves. The steps
    /// asked wait for their answers still.
    pub(super) fn drop_scroll(self) {
        self.scrolled.set(0.0);
    }

    /// Ends the run: an owner that refused a step, or never answered, is
    /// believed again, and a scroll short of a notch is dropped.
    pub(super) fn end(self) {
        self.asks.set(Vec::new());
        self.drop_scroll();
    }
}

#[cfg(test)]
mod tests {
    use guido::widgets::SCROLL_PIXELS_PER_LINE;

    use super::{answer, gather};

    #[test]
    fn a_scroll_steps_once_for_each_notch_it_gathers() {
        let line = SCROLL_PIXELS_PER_LINE;
        // A classic wheel: a notch at a time.
        assert_eq!(gather(0.0, line), (1.0, 0.0));
        assert_eq!(gather(0.0, -line), (-1.0, 0.0));
        // A swipe's small deltas add up, and what is short of a notch waits.
        let mut left = 0.0;
        let mut notches = 0.0;
        for _ in 0..25 {
            let (n, l) = gather(left, line / 10.0);
            notches += n;
            left = l;
        }
        assert_eq!((notches, left), (2.0, line / 2.0));
        // A fast one moves several at once.
        assert_eq!(gather(0.0, 3.5 * line), (3.0, 0.5 * line));
        // However large, what is left stays short of a notch.
        assert!(gather(0.0, 1e10).1.abs() < line);
        // Turning back drops what was left the other way.
        assert_eq!(gather(0.75 * line, -0.25 * line), (0.0, -0.25 * line));
        assert_eq!(gather(-0.75 * line, line), (1.0, 0.0));
    }

    #[test]
    fn an_answer_takes_the_steps_it_answers() {
        let left = |asks: &[i32], value: i32| {
            let mut asks = asks.to_vec();
            answer(&mut asks, value);
            asks
        };
        // A late one, the steps up to it; the last one, all of them.
        assert_eq!(left(&[1, 2, 3], 2), [3]);
        assert_eq!(left(&[1, 2, 3], 3), []);
        // One never asked is the owner's own.
        assert_eq!(left(&[1, 2, 3], 9), []);
        // Once round, 1 is asked first and last: it answers the first.
        assert_eq!(left(&[1, 2, 0, 1], 1), [2, 0, 1]);
    }
}
