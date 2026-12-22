//! An exact number, set in steps: an hour, a minute, a count. A slider sets
//! a level along a track instead.

use std::time::Duration;

use guido::prelude::*;

use crate::components::button::{pressable, round_box, toggled};
use crate::components::wheel::Wheel;
use crate::foundations::control::Size;
use crate::foundations::icons::{self, Icon};
use crate::foundations::motion;
use crate::foundations::tokens::{opacity, size as space};
use crate::foundations::typography::DISPLAY_SMALL;
use crate::primitives::text::figure_text;
use crate::ui::look;

/// The numbers a stepper goes through.
#[derive(Clone, Copy, PartialEq)]
struct Range {
    min: i32,
    /// Never under `min`.
    max: i32,
    /// At least 1.
    step: i32,
    wrap: bool,
}

impl Range {
    /// A `max` under `min` is taken as `min`, as an app may set one before
    /// the other, and a `step` under 1 as 1.
    fn new(min: i32, max: i32, step: i32, wrap: bool) -> Self {
        Self {
            min,
            max: max.max(min),
            step: step.max(1),
            wrap,
        }
    }

    /// The nearest number to `value` in the range.
    fn nearest(self, value: i32) -> i32 {
        value.clamp(self.min, self.max)
    }

    /// Where `steps` from `from` lead; none where they change nothing, as at
    /// an end that doesn't wrap. Without `wrap` the last step is as short as
    /// it takes to reach the end; with it, a step past an end goes on from
    /// the other by what is left of it, so 57 and 5 more minutes are 2.
    fn stepped(self, from: i32, steps: i32) -> Option<i32> {
        // Wide enough for any of the sums below.
        let [min, max, step, from] =
            [self.min, self.max, self.step, self.nearest(from)].map(i64::from);
        let to = from + i64::from(steps) * step;
        let to = if self.wrap {
            min + (to - min).rem_euclid(max - min + 1)
        } else {
            to.clamp(min, max)
        };
        // In the range, so it fits.
        (to != from).then_some(to as i32)
    }
}

/// `value` in at least `digits` figures, a minus sign apart: 5 in two is 05.
fn written(value: i32, digits: u8) -> String {
    let width = usize::from(digits) + usize::from(value < 0);
    format!("{value:0width$}")
}

/// A number with an arrow above it and one below. A press on an arrow, or a
/// notch of the wheel over any of it, moves it by one step, up being more;
/// an arrow held down goes on stepping. An arrow that leads nowhere fades
/// and takes no press.
///
/// The number is the app's, as a slider's value: `on_change` asks for a new
/// one, and the app sets `value` to what it keeps. A time is a row of
/// steppers with a colon between them.
#[component]
pub fn stepper(
    /// Out of the range, it is drawn at the nearest end and steps from there.
    #[prop(required)]
    value: i32,
    min: i32,
    /// Under `min`, it counts as `min`.
    #[prop(default = 99)]
    max: i32,
    /// What one step adds or takes; under 1, it counts as 1.
    #[prop(default = 1)]
    step: i32,
    /// Goes round at the ends, 59 to 0, instead of stopping there.
    wrap: bool,
    /// The fewest figures it is written in: with 2, 5 is 05.
    #[prop(default = 1)]
    digits: u8,
    #[prop(default = true)] enabled: bool,
    /// Called with each number asked for.
    #[prop(callback)]
    on_change: fn(i32),
) -> impl Widget {
    let t = look();
    let range =
        create_memo(move || Range::new(min.get(), max.get(), step.get(), wrap.get())).into_signal();
    let wheel = Wheel::new(move || value.get());
    let shown = create_memo(move || {
        let value = wheel.held().unwrap_or_else(|| value.get());
        range.get().nearest(value)
    })
    .into_signal();
    // Asks for the number `steps` away, if there is one.
    let go = move |steps: i32| {
        if let Some(next) = range.get_untracked().stepped(shown.get_untracked(), steps) {
            wheel.ask(next);
            if let Some(on_change) = on_change.get_untracked() {
                on_change.run(next);
            }
        }
    };
    let arrow = move |icon: Icon, steps: i32| {
        let leads =
            create_memo(move || enabled.get() && range.get().stepped(shown.get(), steps).is_some());
        arrow(icon, leads.into_signal(), move || go(steps))
    };

    let ink = move || t.colors().text;
    // Laid out and never drawn, as Guido draws nothing in a box of no height,
    // so the figure is always as wide as the widest it can be, and nothing
    // beside it moves as it changes.
    let room = |end: fn(Range) -> i32| {
        container().height(0.0).child(figure_text(
            move || written(end(range.get()), digits.get()),
            DISPLAY_SMALL.em(),
            ink,
        ))
    };
    let figure = container()
        .padding([space::S1.px(), space::S2.px()])
        .layout(ZStack::new().align(Alignment::CENTER))
        // Guido hands a disabled state down, and the arrows fade by
        // themselves: a fade of the whole would fade them twice.
        .opacity(1.0.transition(motion::hover()))
        .when_disabled(|s| s.opacity(opacity::DISABLED))
        // First, as the box takes its baseline from its first child.
        .child(figure_text(
            move || written(shown.get(), digits.get()),
            DISPLAY_SMALL.em(),
            ink,
        ))
        .child(room(|range| range.min))
        .child(room(|range| range.max));

    container()
        .enabled(enabled)
        .layout(
            Flex::column()
                .spacing(space::S1.px())
                .cross_alignment(CrossAlignment::Center),
        )
        // The steps asked are kept: a finger leaves too, as it lifts from each
        // tap.
        .on_hover(move |inside| {
            if !inside {
                wheel.drop_scroll();
            }
        })
        .on_scroll(move |_, dy, _| {
            go(-wheel.notches(dy) as i32);
        })
        .child(arrow(Icon::ChevronUp, 1))
        .child(figure)
        .child(arrow(Icon::ChevronDown, -1))
}

/// A round arrow, as a ghost button, that calls `go` when pressed, then again
/// and again while held. Off while it `leads` nowhere.
fn arrow(icon: Icon, leads: Signal<bool>, go: impl Fn() + Copy + 'static) -> Container {
    let t = look();
    let repeat = create_signal(None::<TimerHandle>);
    let stop = move || {
        if let Some(timer) = repeat.get_untracked() {
            timer.cancel();
        }
    };
    // Guido tells an arrow that is off nothing of the button let go: turned
    // off under a press, it is let go there and then.
    create_effect(move || {
        if !leads.get() {
            stop();
        }
    });
    let go_on = move || {
        let every = Duration::from_millis(motion::HOLD_STEP_MS);
        repeat.set(Some(set_interval(every, go)));
    };
    // The timers belong to the arrow, not to the handler that sets them, which
    // runs in no scope: they go with it, and pause while it plays an exit.
    let owner = current_owner();
    let hold = move || {
        let delay = Duration::from_millis(motion::HOLD_DELAY_MS);
        repeat.set(Some(set_timeout(delay, go_on)));
    };
    let pressed = pressable(
        toggled(
            round_box(Size::Sm),
            || Color::TRANSPARENT,
            t.color(|c| c.surface),
        ),
        motion::PRESS_SCALE,
    )
    .enabled(leads)
    .on_mouse_down(move |_, _| {
        stop();
        go();
        // Not where that step was the last one.
        if leads.get_untracked() {
            match owner {
                Some(owner) => owner.run(hold),
                None => hold(),
            }
        }
    })
    .on_mouse_up(move |_, _| stop())
    .layout(Flex::row().center())
    .child(icons::icon(icon, Size::Sm.icon(), t.color(|c| c.text)));
    // Told of the pointer leaving by a box that is never off with it: an
    // arrow turned on under a resting pointer doesn't know it is there.
    container()
        .on_hover(move |inside| {
            if !inside {
                stop();
            }
        })
        .child(pressed)
}

#[cfg(test)]
mod tests {
    use super::{Range, written};

    #[test]
    fn it_wraps_at_both_ends_or_stops_there() {
        let round = Range::new(0, 59, 1, true);
        assert_eq!(round.stepped(59, 1), Some(0));
        assert_eq!(round.stepped(0, -1), Some(59));
        assert_eq!(round.stepped(58, 3), Some(1));
        let stops = Range::new(0, 59, 1, false);
        assert_eq!(stops.stepped(59, 1), None);
        assert_eq!(stops.stepped(0, -1), None);
        assert_eq!(stops.stepped(58, 3), Some(59));
        // A range that doesn't start at 0.
        let month = Range::new(1, 12, 1, true);
        assert_eq!(month.stepped(12, 1), Some(1));
        assert_eq!(month.stepped(1, -1), Some(12));
    }

    #[test]
    fn a_step_that_does_not_fit_the_range() {
        // It reaches the end by a shorter one.
        let stops = Range::new(0, 50, 15, false);
        assert_eq!(stops.stepped(45, 1), Some(50));
        assert_eq!(stops.stepped(50, -1), Some(35));
        // Round, it keeps its beat, both ways.
        let round = Range::new(0, 59, 5, true);
        assert_eq!(round.stepped(57, 1), Some(2));
        assert_eq!(round.stepped(2, -1), Some(57));
        // As long as the range, it leads back to where it was.
        assert_eq!(Range::new(0, 59, 60, true).stepped(7, 1), None);
        // Under 1 it counts as 1.
        for step in [0, -5, i32::MIN] {
            assert_eq!(Range::new(0, 59, step, false).stepped(7, 1), Some(8));
            assert_eq!(Range::new(0, 59, step, true).stepped(0, -1), Some(59));
        }
    }

    #[test]
    fn a_range_that_makes_no_sense_and_a_value_out_of_it() {
        for wrap in [false, true] {
            // Only the min, and nowhere to go.
            let none = Range::new(10, 5, 1, wrap);
            assert_eq!(none.nearest(7), 10);
            assert_eq!([none.stepped(7, 1), none.stepped(7, -1)], [None, None]);
        }
        let minutes = Range::new(0, 59, 1, false);
        assert_eq!([minutes.nearest(75), minutes.nearest(-3)], [59, 0]);
        // Drawn at 59, so one less is 58.
        assert_eq!(minutes.stepped(75, -1), Some(58));
        assert_eq!(minutes.stepped(75, 1), None);
    }

    #[test]
    fn the_largest_numbers_do_not_overflow() {
        let (low, high) = (i32::MIN, i32::MAX);
        for steps in [low, -1, 1, high] {
            let end = if steps < 0 { low } else { high };
            let stops = Range::new(low, high, high, false);
            assert_eq!(stops.stepped(end, steps), None);
            assert!(
                Range::new(low, high, high, true)
                    .stepped(end, steps)
                    .is_some()
            );
        }
        assert_eq!(Range::new(low, high, 1, true).stepped(high, 1), Some(low));
        assert_eq!(Range::new(low, high, 1, true).stepped(low, -1), Some(high));
        assert_eq!(written(low, 0), "-2147483648");
    }

    #[test]
    fn it_is_written_in_at_least_its_digits() {
        assert_eq!(written(5, 1), "5");
        assert_eq!(written(5, 2), "05");
        assert_eq!(written(0, 2), "00");
        assert_eq!(written(-5, 2), "-05");
        assert_eq!(written(123, 2), "123");
        assert_eq!(written(0, 0), "0");
        assert_eq!(written(7, u8::MAX).len(), 255);
    }
}
