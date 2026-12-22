use guido::prelude::*;
use styletto::centered_row;
use styletto::components::button::{Fill, button};
use styletto::components::input::{field as frame, password_field as secret};
use styletto::components::slider::slider as quick_slider;
use styletto::components::stepper::stepper as number_stepper;
use styletto::components::toggle::toggle as switch;
use styletto::foundations::control::Size;
use styletto::foundations::motion;
use styletto::foundations::tokens::{icon as icon_box, opacity, size as space};
use styletto::foundations::typography as ty;
use styletto::foundations::typography::Typeset;
use styletto::primitives::text::{PaletteColors, caption, label, typed};
use styletto::{Icon, icon, look};

use crate::stories::story::Ctx;

pub fn toggle(ctx: &Ctx) -> Container {
    let on = ctx.bool("On", true);
    let enabled = ctx.bool("Enabled", true);
    let toggled = ctx.action_with::<bool>("on_toggle");
    container()
        .layout(centered_row(space::S3.px()))
        .child(label("Bluetooth"))
        .child(switch(on).enabled(enabled).on_toggle(move |value| {
            on.set(value);
            toggled(value);
        }))
}

/// A slider; a max past 100 shows where 100 is, and a wheel notch, or a
/// touchpad swipe as long, moves it by its step.
pub fn slider(ctx: &Ctx) -> Container {
    let value = ctx.number("Value", 0.0..=150.0, 60.0);
    let max = ctx.number("Max", 100.0..=150.0, 100.0);
    let step = ctx.number("Step", 1.0..=20.0, 5.0);
    let width = ctx.number("Width", 120.0..=480.0, 280.0);
    let changed = ctx.action_with::<f32>("on_change");
    container()
        .width(move || width.get())
        .child(quick_slider(value).max(max).step(step).on_change(move |v| {
            value.set(v);
            changed(v);
        }))
}

/// `body` over its name.
fn named(name: &'static str, body: impl Widget + 'static) -> Container {
    container()
        .layout(
            Flex::column()
                .spacing(space::S2.px())
                .cross_alignment(CrossAlignment::Center),
        )
        .child(body)
        .child(caption(name))
}

/// A stepper, and the times a row of them makes with a colon between, an
/// alarm's and a timer's, which go round at their ends.
pub fn stepper(ctx: &Ctx) -> Container {
    let value = ctx.number("Value", -20.0..=120.0, 5.0);
    let min = ctx.number("Min", -20.0..=20.0, 0.0);
    let max = ctx.number("Max", 0.0..=120.0, 99.0);
    let step = ctx.number("Step", 1.0..=20.0, 1.0);
    let digits = ctx.number("Digits", 1.0..=4.0, 1.0);
    let wrap = ctx.bool("Wrap", false);
    let enabled = ctx.bool("Enabled", true);
    let changed = ctx.action_with::<i32>("on_change");
    let whole = |n: RwSignal<f32>| move || n.get().round() as i32;
    let t = look();
    let time = |parts: &[(i32, i32)]| {
        let mut row = container().layout(centered_row(space::S1.px()));
        for (index, &(start, max)) in parts.iter().enumerate() {
            if index > 0 {
                let colon = typed(":", ty::DISPLAY_SMALL.em())
                    .text_box(TextEdge::Cap, TextEdge::Alphabetic)
                    .color(t.eased(|c| c.sub));
                row = row.child(
                    container()
                        .enabled(enabled)
                        .opacity(1.0.transition(motion::hover()))
                        .when_disabled(|s| s.opacity(opacity::DISABLED))
                        .child(colon),
                );
            }
            let part = create_signal(start);
            row = row.child(
                number_stepper(part)
                    .max(max)
                    .wrap(true)
                    .digits(2)
                    .enabled(enabled)
                    .on_change(move |v| part.set(v)),
            );
        }
        row
    };
    let count = number_stepper(whole(value))
        .min(whole(min))
        .max(whole(max))
        .step(whole(step))
        .digits(move || digits.get().round() as u8)
        .wrap(wrap)
        .enabled(enabled)
        .on_change(move |v| {
            value.set(v as f32);
            changed(v);
        });
    container()
        .layout(centered_row(space::S6.px()))
        .child(named("Count", count))
        .child(named("Alarm", time(&[(7, 23), (42, 59)])))
        .child(named("Timer", time(&[(0, 23), (5, 59), (0, 59)])))
}

/// The frame a text field sits in, ringed in the accent or, refused, in red,
/// in the launcher's size or the Wi-Fi password's.
pub fn field(ctx: &Ctx) -> Container {
    let refused = ctx.bool("Refused", false);
    let small = ctx.bool("Small", false);
    let typed = create_signal(String::new());
    let submitted = ctx.action_with::<String>("on_submit");
    let t = look();
    container().width(space::S80.px()).child(move || {
        let submitted = submitted.clone();
        frame()
            .size(if small.get() { Size::Sm } else { Size::Md })
            .refused(refused)
            .child(icon(Icon::Search, icon_box::SMALL.px(), t.color(|c| c.dim)))
            .child(
                container().width(fill()).child(
                    text_input(typed)
                        .typeset(ty::TITLE_XSMALL)
                        .palette_colors()
                        .placeholder("Search apps".to_string())
                        .on_submit(move |value| submitted(value.to_string())),
                ),
            )
    })
}

/// The password's field as a polkit request or a lock screen asks for it:
/// the ring turns red on a refusal, the end spins while the answer is
/// checked, and a reveal button can go before it.
pub fn password_field(ctx: &Ctx) -> Container {
    let refused = ctx.bool("Refused", false);
    let busy = ctx.bool("Busy", false);
    let held = ctx.bool("Held", false);
    let revealer = ctx.bool("Reveal button", true);
    let submitted = ctx.action("on_submit");
    let revealed = ctx.action("reveal");
    let password = create_password();
    let t = look();
    container().width(space::S80.px()).child(move || {
        let reveal = revealer.get().then(|| {
            button()
                .icon(Icon::Eye)
                .size(Size::Sm)
                .fill(Fill::Ghost)
                .on_click(revealed.clone())
        });
        let mut field = secret()
            .refused(refused)
            .busy(busy)
            .held(held)
            .on_submit(submitted.clone())
            .child(icon(Icon::Lock, icon_box::SMALL.px(), t.color(|c| c.sub)))
            .child(
                container().width(fill()).child(
                    password_input(password)
                        .typeset(ty::LABEL_MEDIUM)
                        .palette_colors()
                        .placeholder("Password".to_string())
                        .readonly(held)
                        .on_submit(submitted.clone()),
                ),
            );
        if let Some(reveal) = reveal {
            field = field.extra(reveal);
        }
        field
    })
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use guido::prelude::*;
    use guido::widgets::SCROLL_PIXELS_PER_LINE;
    use styletto::components::input::field;
    use styletto::components::slider::{Slider, slider};
    use styletto::components::stepper::{Stepper, stepper};
    use styletto::foundations::motion::{self, ANSWER_MS, HOLD_DELAY_MS, HOLD_STEP_MS};
    use styletto::foundations::tokens::opacity;
    use styletto::look;

    use crate::stories::mounted::{Asked, Clock, Mounted};

    /// A slider whose owner takes every value at once.
    fn taking(value: RwSignal<f32>, log: Asked<f32>) -> Slider {
        slider(value).on_change(move |v| {
            value.set(v);
            log.borrow_mut().push(v);
        })
    }

    /// A slider at 60 whose owner answers only when the test says so, and
    /// the owner's value.
    fn answering_late() -> Option<(Mounted<f32>, RwSignal<f32>)> {
        Mounted::new(|log| {
            let value = create_signal(60.0);
            let slider = slider(value).on_change(move |v| log.borrow_mut().push(v));
            (container().width(200.0).child(slider), value)
        })
    }

    #[test]
    fn wheel_notches_add_up_while_the_owner_answers() {
        let Some((mut m, value)) = answering_late() else {
            return;
        };

        // No answer yet: each notch steps from the one before.
        assert_eq!(m.notch(true), [65.0]);
        assert_eq!(m.notch(true), [70.0]);
        // A late answer to the first notch does not undo the second.
        value.set(65.0);
        m.step();
        assert_eq!(m.notch(true), [75.0]);
        // Caught up, a value set from outside is where the next notch starts.
        value.set(75.0);
        m.step();
        value.set(20.0);
        m.step();
        assert_eq!(m.notch(false), [15.0]);
        // A refused step holds until the pointer leaves.
        assert_eq!(m.notch(false), [10.0]);
        m.send(Event::MouseLeave);
        assert_eq!(m.notch(false), [15.0]);
        // At an end, a notch past it asks nothing.
        value.set(15.0);
        m.step();
        value.set(100.0);
        m.step();
        assert_eq!(m.notch(true), Vec::<f32>::new());
    }

    #[test]
    fn a_notch_steps_from_the_level_an_owner_snaps_to() {
        let Some((mut m, ())) = Mounted::<f32>::new(|log| {
            // A backlight of 16 levels: it takes the one nearest the ask.
            let value = create_signal(40.0);
            let slider = slider(value).on_change(move |v: f32| {
                value.set((v / 100.0 * 15.0).round() / 15.0 * 100.0);
                log.borrow_mut().push(v);
            });
            (container().width(200.0).child(slider), ())
        }) else {
            return;
        };

        // Asked 45, it answers 46.67: the next notch steps from there, and
        // asks 51.67 rounded, not 50.
        assert_eq!(m.notch(true), [45.0]);
        assert_eq!(m.notch(true), [52.0]);
        // 53.33, then down: 48.33 and 41.67, rounded.
        assert_eq!(m.notch(false), [48.0]);
        assert_eq!(m.notch(false), [42.0]);
    }

    #[test]
    fn a_change_from_outside_ends_the_wheels_run() {
        let Some((mut m, value)) = answering_late() else {
            return;
        };

        assert_eq!(m.notch(true), [65.0]);
        assert_eq!(m.notch(true), [70.0]);
        // A media key, with the pointer still on the slider: the next notch
        // steps from what it set, not from the asks it overtook.
        value.set(30.0);
        m.step();
        assert_eq!(m.notch(true), [35.0]);
        // A late answer still holds a run started after the change.
        assert_eq!(m.notch(true), [40.0]);
        value.set(35.0);
        m.step();
        assert_eq!(m.notch(true), [45.0]);
    }

    /// A notch over the middle of the top, up or down, on `clock`.
    fn notch_at<T: 'static>(clock: &mut Clock, m: &mut Mounted<T>, up: bool) -> Vec<T> {
        let dy = SCROLL_PIXELS_PER_LINE * if up { -1.0 } else { 1.0 };
        clock.send(m, Event::scroll(100.0, 8.0, 0.0, dy, ScrollSource::Wheel))
    }

    #[test]
    fn an_owner_that_answers_every_step_late_is_followed_to_the_last() {
        let Some((mut m, value)) = answering_late() else {
            return;
        };

        // Up, down and up again: 65 is asked twice, and its first answer is
        // not the end of the run.
        assert_eq!(m.notch(true), [65.0]);
        assert_eq!(m.notch(false), [60.0]);
        assert_eq!(m.notch(true), [65.0]);
        for answer in [65.0, 60.0] {
            value.set(answer);
            m.step();
        }
        assert_eq!(m.notch(true), [70.0]);
    }

    #[test]
    fn steps_no_answer_came_for_are_let_go_in_time() {
        // An owner that tells only where the steps ended: at a level asked
        // twice, or where they started, which tells nothing new.
        for (ups, ended, outside, next) in [
            (&[true, false, true][..], 65.0, 60.0, 65.0),
            (&[true, false], 60.0, 65.0, 70.0),
        ] {
            let Some((mut m, value)) = answering_late() else {
                return;
            };
            let mut clock = Clock::new();
            for &up in ups {
                notch_at(&mut clock, &mut m, up);
            }
            value.set(ended);
            clock.wait(&mut m, ANSWER_MS + 100);
            // Then a media key, to a level asked on the way: it is not a
            // late answer, so the next notch steps from it.
            value.set(outside);
            clock.wait(&mut m, 20);
            assert_eq!(notch_at(&mut clock, &mut m, true), [next]);
        }
    }

    #[test]
    fn wheel_and_press_reach_the_max() {
        let Some((mut m, max)) = Mounted::<f32>::new(|log| {
            let (value, max) = (create_signal(140.0), create_signal(150.0));
            (
                container().width(200.0).child(taking(value, log).max(max)),
                max,
            )
        }) else {
            return;
        };

        // Past 100, up to the max and no further.
        assert_eq!(m.notch(true), [145.0]);
        assert_eq!(m.notch(true), [150.0]);
        assert_eq!(m.notch(true), Vec::<f32>::new());
        // A press halfway asks for half the max.
        assert_eq!(m.press(100.0), [75.0]);
        // A max lowered under the value asks nothing by itself; the next
        // notch steps from the max, where the value is drawn.
        max.set(50.0);
        m.step();
        assert!(m.asked.borrow().is_empty());
        assert_eq!(m.notch(false), [45.0]);
        // A max that is not a positive finite number counts as 100.
        max.set(0.0);
        m.step();
        assert_eq!(m.notch(true), [50.0]);
        max.set(f32::NAN);
        assert_eq!(m.press(150.0), [75.0]);
        max.set(f32::INFINITY);
        m.step();
        assert_eq!(m.notch(true), [80.0]);
        max.set(-10.0);
        m.step();
        assert_eq!(m.notch(true), [85.0]);
    }

    #[test]
    fn a_notch_moves_by_the_step() {
        let Some((mut m, step)) = Mounted::<f32>::new(|log| {
            let (value, step) = (create_signal(50.0), create_signal(2.0));
            let slider = taking(value, log).max(150.0).step(step);
            (container().width(200.0).child(slider), step)
        }) else {
            return;
        };

        assert_eq!(m.notch(true), [52.0]);
        assert_eq!(m.notch(false), [50.0]);
        // A sideways scroll moves nothing.
        let sideways = Event::scroll(100.0, 8.0, 1.0, 0.0, ScrollSource::Wheel);
        assert_eq!(m.send(sideways), Vec::<f32>::new());
        // A fraction is rounded, to 1 at least.
        step.set(2.6);
        m.step();
        assert_eq!(m.notch(true), [53.0]);
        step.set(0.2);
        m.step();
        assert_eq!(m.notch(true), [54.0]);
        // One that is not a positive finite number counts as 5.
        for bad in [0.0, -3.0, f32::NAN, f32::INFINITY] {
            step.set(bad);
            m.step();
            assert_eq!(m.notch(false), [49.0], "{bad}");
            assert_eq!(m.notch(true), [54.0], "{bad}");
        }
        // The same past 100.
        step.set(20.0);
        m.step();
        assert_eq!(
            [m.notch(true), m.notch(true), m.notch(true)].concat(),
            [74.0, 94.0, 114.0]
        );
    }

    #[test]
    fn a_swipe_steps_as_far_as_a_wheel_would() {
        let Some((mut m, ())) = Mounted::<f32>::new(|log| {
            let slider = taking(create_signal(50.0), log);
            (container().width(200.0).child(slider), ())
        }) else {
            return;
        };
        let swipe = |m: &mut Mounted<f32>, dy: f32, times: usize, source: ScrollSource| {
            (0..times)
                .flat_map(|_| m.scroll(dy, source))
                .collect::<Vec<_>>()
        };

        let line = SCROLL_PIXELS_PER_LINE;
        // A touchpad's small deltas step once for each notch's worth, a
        // line: two and a half lines down are two steps, and half waits.
        assert_eq!(
            swipe(&mut m, line / 10.0, 25, ScrollSource::Finger),
            [45.0, 40.0]
        );
        // The half left and half more make a third.
        assert_eq!(swipe(&mut m, line / 10.0, 5, ScrollSource::Finger), [35.0]);
        // Turning back answers at once, from nothing left.
        assert_eq!(swipe(&mut m, -line / 5.0, 5, ScrollSource::Finger), [40.0]);
        // A high-resolution wheel's eighths make one step per notch.
        assert_eq!(swipe(&mut m, -line / 8.0, 8, ScrollSource::Wheel), [45.0]);
        // A continuous source gathers as a finger does.
        assert_eq!(
            swipe(&mut m, -line / 2.0, 2, ScrollSource::Continuous),
            [50.0]
        );
        // Leaving drops what is short of a notch.
        let most = 0.75 * line;
        assert_eq!(
            swipe(&mut m, most, 1, ScrollSource::Finger),
            Vec::<f32>::new()
        );
        m.send(Event::mouse_move(100.0, 90.0));
        m.send(Event::mouse_move(100.0, 8.0));
        assert_eq!(
            swipe(&mut m, most, 1, ScrollSource::Finger),
            Vec::<f32>::new()
        );
        assert_eq!(swipe(&mut m, line / 4.0, 1, ScrollSource::Finger), [45.0]);
        // So does a press.
        assert_eq!(
            swipe(&mut m, most, 1, ScrollSource::Finger),
            Vec::<f32>::new()
        );
        assert_eq!(m.press(100.0), [50.0]);
        assert_eq!(
            swipe(&mut m, most, 1, ScrollSource::Finger),
            Vec::<f32>::new()
        );
    }

    /// `of` in the middle of the top of the 200 by 100 surface: its up arrow
    /// at (100, 14), its figure under it.
    fn centred(of: impl Widget + 'static) -> Container {
        container()
            .width(200.0)
            .layout(Flex::column().cross_alignment(CrossAlignment::Center))
            .child(of)
    }

    /// A stepper whose owner takes every number at once.
    fn keeping(value: RwSignal<i32>, log: Asked<i32>) -> Stepper {
        stepper(value).on_change(move |v| {
            value.set(v);
            log.borrow_mut().push(v);
        })
    }

    const FIGURE: f32 = 47.0;
    const UP: f32 = 14.0;
    const DOWN: f32 = 81.0;

    #[test]
    fn a_steppers_arrows_step_wrap_and_stop() {
        let Some((mut m, (value, wrap))) = Mounted::<i32>::new(|log| {
            let (value, wrap) = (create_signal(58), create_signal(true));
            let minutes = keeping(value, log).max(59).wrap(wrap);
            (centred(minutes), (value, wrap))
        }) else {
            return;
        };

        assert_eq!(m.click(100.0, UP), [59]);
        assert_eq!(m.click(100.0, UP), [0]);
        assert_eq!(m.click(100.0, DOWN), [59]);
        assert_eq!(m.click(100.0, DOWN), [58]);
        // A press on the figure moves nothing.
        assert_eq!(m.click(100.0, FIGURE), []);
        // Without the wrap, the arrow at an end asks nothing.
        wrap.set(false);
        m.step();
        assert_eq!(m.click(100.0, UP), [59]);
        assert_eq!(m.click(100.0, UP), []);
        value.set(0);
        m.step();
        assert_eq!(m.click(100.0, DOWN), []);
        assert_eq!(m.click(100.0, UP), [1]);
    }

    #[test]
    fn a_steppers_wheel_gathers_over_any_of_it() {
        let Some((mut m, enabled)) = Mounted::<i32>::new(|log| {
            let enabled = create_signal(true);
            let minutes = keeping(create_signal(58), log).max(59).wrap(true);
            (centred(minutes.enabled(enabled)), enabled)
        }) else {
            return;
        };
        let scroll = |m: &mut Mounted<i32>, y: f32, dy: f32, times: usize| {
            (0..times)
                .flat_map(|_| m.send(Event::scroll(100.0, y, 0.0, dy, ScrollSource::Finger)))
                .collect::<Vec<_>>()
        };

        let line = SCROLL_PIXELS_PER_LINE;
        // Up is more, over an arrow and over the figure.
        assert_eq!(scroll(&mut m, UP, -line, 1), [59]);
        assert_eq!(scroll(&mut m, FIGURE, -line, 1), [0]);
        assert_eq!(scroll(&mut m, DOWN, line, 1), [59]);
        // A notch in eight parts is one step, at the last of them.
        assert_eq!(scroll(&mut m, FIGURE, line / 8.0, 7), []);
        assert_eq!(scroll(&mut m, FIGURE, line / 8.0, 1), [58]);
        // Several at once are one ask, round the end.
        assert_eq!(scroll(&mut m, FIGURE, -3.0 * line, 1), [1]);
        // Disabled, it takes none, nor a press.
        enabled.set(false);
        m.step();
        assert_eq!(scroll(&mut m, FIGURE, -line, 1), []);
        assert_eq!(m.click(100.0, UP), []);
    }

    #[test]
    fn steps_add_up_while_a_steppers_owner_answers() {
        let Some((mut m, value)) = Mounted::<i32>::new(|log| {
            // An owner that answers only when the test says so.
            let value = create_signal(0);
            let round = stepper(value)
                .max(2)
                .wrap(true)
                .on_change(move |v| log.borrow_mut().push(v));
            (centred(round), value)
        }) else {
            return;
        };

        // Presses and notches alike step from the one before, once round.
        assert_eq!(m.click(100.0, UP), [1]);
        assert_eq!(m.click(100.0, UP), [2]);
        assert_eq!(m.notch(true), [0]);
        assert_eq!(m.notch(true), [1]);
        // A late answer to the first undoes none of them.
        value.set(1);
        m.step();
        assert_eq!(m.notch(true), [2]);
        // Caught up, a number set from outside is where the next one starts.
        for answer in [2, 0, 1, 2, 0] {
            value.set(answer);
            m.step();
        }
        assert_eq!(m.notch(true), [1]);
    }

    #[test]
    fn a_held_arrow_goes_on_stepping_until_it_is_let_go() {
        let down = || Event::mouse_down(100.0, UP, MouseButton::Left);
        let up = || Event::mouse_up(100.0, UP, MouseButton::Left);
        let Some((mut m, (value, enabled, there))) = Mounted::<i32>::new(|log| {
            let value = create_signal(0);
            let (enabled, there) = (create_signal(true), create_signal(true));
            let tree = container().child(move || {
                let log = log.clone();
                there
                    .get()
                    .then(|| centred(keeping(value, log).max(59).enabled(enabled)))
            });
            (tree, (value, enabled, there))
        }) else {
            return;
        };
        let mut clock = Clock::new();
        let (delay, every) = (HOLD_DELAY_MS, HOLD_STEP_MS);

        // One step at the press, and no other before the delay is over.
        assert_eq!(clock.send(&mut m, down()), [1]);
        assert_eq!(clock.wait(&mut m, delay - 20), []);
        // Then one at each beat: ten of them, give or take the frame a timer
        // is armed in.
        let held = clock.wait(&mut m, 10 * every + 40).len();
        assert!((9..=11).contains(&held), "{held} steps");
        // Let go, nothing more.
        assert_eq!(clock.send(&mut m, up()), []);
        assert_eq!(clock.wait(&mut m, 2 * delay), []);

        // Let go before the delay is over, one step only.
        value.set(0);
        assert_eq!(clock.send(&mut m, down()), [1]);
        clock.wait(&mut m, delay / 2);
        clock.send(&mut m, up());
        assert_eq!(clock.wait(&mut m, 2 * delay), []);

        // The pointer gone from the arrow, the button still down.
        assert_eq!(clock.send(&mut m, down()), [2]);
        assert!(!clock.wait(&mut m, delay + 2 * every).is_empty());
        clock.send(&mut m, Event::mouse_move(100.0, FIGURE));
        assert_eq!(clock.wait(&mut m, 2 * delay), []);
        clock.send(&mut m, up());

        // At the end, which it doesn't pass.
        clock.send(&mut m, Event::mouse_move(100.0, UP));
        value.set(56);
        assert_eq!(clock.send(&mut m, down()), [57]);
        assert_eq!(clock.wait(&mut m, 3 * delay), [58, 59]);
        clock.send(&mut m, up());

        // Disabled under the press; enabled again, it doesn't take it up.
        value.set(0);
        clock.wait(&mut m, 20);
        assert_eq!(clock.send(&mut m, down()), [1]);
        assert!(!clock.wait(&mut m, delay + 2 * every).is_empty());
        enabled.set(false);
        assert_eq!(clock.wait(&mut m, delay), []);
        enabled.set(true);
        assert_eq!(clock.wait(&mut m, delay), []);
        clock.send(&mut m, up());

        // Taken away under the press.
        value.set(0);
        clock.wait(&mut m, 20);
        assert_eq!(clock.send(&mut m, down()), [1]);
        there.set(false);
        assert_eq!(clock.wait(&mut m, 3 * delay), []);
    }

    #[test]
    fn an_arrow_let_go_while_off_does_not_go_on() {
        let press = |clock: &mut Clock, m: &mut Mounted<i32>| {
            let asked = clock.send(m, Event::mouse_down(100.0, UP, MouseButton::Left));
            clock.wait(m, 50);
            clock.send(m, Event::mouse_up(100.0, UP, MouseButton::Left));
            asked
        };
        let Some((mut m, (value, enabled))) = Mounted::<i32>::new(|log| {
            let (value, enabled) = (create_signal(58), create_signal(true));
            let minutes = keeping(value, log).max(59).enabled(enabled);
            (centred(minutes), (value, enabled))
        }) else {
            return;
        };
        let mut clock = Clock::new();

        // To the end, which turns the arrow off under the press, twice: the
        // second time it was turned on again under a pointer that rested.
        clock.send(&mut m, Event::mouse_move(100.0, UP));
        for _ in 0..2 {
            assert_eq!(press(&mut clock, &mut m), [59]);
            value.set(58);
            assert_eq!(clock.wait(&mut m, 2 * HOLD_DELAY_MS), []);
        }

        // Turned off by the app as it takes the step, and on again after the
        // button is let go.
        value.set(0);
        let down = Event::mouse_down(100.0, UP, MouseButton::Left);
        assert_eq!(clock.send(&mut m, down), [1]);
        enabled.set(false);
        clock.wait(&mut m, 50);
        clock.send(&mut m, Event::mouse_up(100.0, UP, MouseButton::Left));
        enabled.set(true);
        assert_eq!(clock.wait(&mut m, 2 * HOLD_DELAY_MS), []);
    }

    #[test]
    fn an_arrow_turned_on_under_a_resting_pointer_stops_when_it_leaves() {
        let Some((mut m, ())) = Mounted::<i32>::new(|log| {
            let minutes = keeping(create_signal(59), log).max(59);
            (centred(minutes), ())
        }) else {
            return;
        };
        let mut clock = Clock::new();

        // Resting on the up arrow, off at the max, which the wheel turns on.
        clock.send(&mut m, Event::mouse_move(100.0, UP));
        for left in [58, 57, 56, 55, 54, 53, 52, 51] {
            let down = Event::scroll(100.0, UP, 0.0, SCROLL_PIXELS_PER_LINE, ScrollSource::Wheel);
            assert_eq!(clock.send(&mut m, down), [left]);
        }
        let down = Event::mouse_down(100.0, UP, MouseButton::Left);
        assert_eq!(clock.send(&mut m, down), [52]);
        clock.send(&mut m, Event::mouse_move(100.0, FIGURE));
        assert_eq!(clock.wait(&mut m, 2 * HOLD_DELAY_MS), []);
    }

    #[test]
    fn an_arrow_held_as_it_leaves_the_screen_asks_nothing_more() {
        let Some((mut m, there)) = Mounted::<i32>::new(|log| {
            let there = create_signal(true);
            let tree = container().child(move || {
                let log = log.clone();
                there.get().then(|| {
                    container()
                        .opacity(1.0.transition(motion::color()).exiting_to(0.0))
                        .child(centred(keeping(create_signal(0), log).max(59)))
                })
            });
            (tree, there)
        }) else {
            return;
        };
        let mut clock = Clock::new();

        let down = Event::mouse_down(100.0, UP, MouseButton::Left);
        assert_eq!(clock.send(&mut m, down), [1]);
        assert!(
            !clock
                .wait(&mut m, HOLD_DELAY_MS + 3 * HOLD_STEP_MS)
                .is_empty()
        );
        there.set(false);
        assert_eq!(clock.wait(&mut m, 2 * HOLD_DELAY_MS), []);
    }

    #[test]
    fn two_taps_of_a_finger_are_two_steps_while_the_owner_answers() {
        let Some((mut m, ())) = Mounted::<i32>::new(|log| {
            // An owner that hasn't answered yet.
            let hours = stepper(5)
                .max(23)
                .on_change(move |v| log.borrow_mut().push(v));
            (centred(hours), ())
        }) else {
            return;
        };
        let mut clock = Clock::new();

        for asked in [6, 7] {
            clock.send(&mut m, Event::finger_move(100.0, UP));
            assert_eq!(clock.send(&mut m, Event::finger_down(100.0, UP)), [asked]);
            clock.send(&mut m, Event::mouse_up(100.0, UP, MouseButton::Left));
            // A finger that lifts leaves too.
            clock.send(&mut m, Event::MouseLeave);
        }
    }

    #[test]
    fn a_stepper_goes_back_to_what_its_owner_keeps() {
        let Some((mut m, ())) = Mounted::<i32>::new(|log| {
            // An owner that keeps to 30, under the stepper's own max.
            let value = create_signal(30);
            let minutes = stepper(value).max(59).on_change(move |v: i32| {
                value.set(v.min(30));
                log.borrow_mut().push(v);
            });
            (centred(minutes), ())
        }) else {
            return;
        };
        let mut clock = Clock::new();
        let down = || Event::mouse_down(100.0, UP, MouseButton::Left);
        let up = || Event::mouse_up(100.0, UP, MouseButton::Left);

        assert_eq!(clock.send(&mut m, down()), [31]);
        assert!(
            !clock
                .wait(&mut m, HOLD_DELAY_MS + 5 * HOLD_STEP_MS)
                .is_empty()
        );
        clock.send(&mut m, up());
        // The pointer still on it, it shows 30 again and steps from there.
        assert_eq!(clock.wait(&mut m, ANSWER_MS + 100), []);
        assert_eq!(clock.send(&mut m, down()), [31]);
        clock.send(&mut m, up());
    }

    #[test]
    fn a_steppers_figure_keeps_its_width() {
        let (min, max) = (-5, 100);
        let Some((mut m, (value, digits, beside))) = Mounted::<()>::new(move |_| {
            let (value, digits) = (create_signal(0), create_signal(1_u8));
            let beside = create_widget_ref();
            let row = container()
                .layout(Flex::row())
                .child(stepper(value).min(min).max(max).digits(digits))
                .child(container().widget_ref(beside).width(10.0).height(10.0));
            (row, (value, digits, beside))
        }) else {
            return;
        };
        // Where what is beside it starts: how wide it is.
        let measured = |m: &mut Mounted<()>| {
            m.step();
            beside.rect().get_untracked().x
        };

        // Written in one figure, in two, in three and with a sign.
        let at_rest = measured(&mut m);
        assert!(at_rest > 0.0);
        for v in [min, 1, 9, 10, 11, 88, max] {
            value.set(v);
            assert_eq!(measured(&mut m), at_rest, "{v}");
        }
        // More digits are more room.
        digits.set(4);
        assert!(measured(&mut m) > at_rest);
    }

    #[test]
    fn a_field_is_ringed_in_the_accent_and_refused_in_danger() {
        let Some((mut m, (refused, own))) = Mounted::<()>::new(|_| {
            let t = look();
            let refused = create_signal(false);
            let own = create_signal(Some(Color::rgb(0.0, 1.0, 0.0)));
            // The field, the rule's two rings set by hand beside it, and a
            // field with a ring of its own.
            let row = container()
                .width(200.0)
                .layout(Flex::row())
                .child(field().refused(refused))
                .child(field().ring(t.color(|c| c.accent.fill.with_alpha(opacity::RING))))
                .child(field().ring(t.color(|c| c.danger.fill)))
                .child(field().refused(refused).ring(own));
            (row, (refused, own))
        }) else {
            return;
        };
        // The middle of each one's top edge, once the ring's change has
        // played.
        let rings = |m: &mut Mounted<()>, at: Instant| {
            m.step_at(at);
            m.step_at(at + Duration::from_secs(2));
            [0, 1, 2, 3].map(|index| m.pixel(25.0 + index as f32 * 50.0, 0.0))
        };
        let start = Instant::now();

        let [field, accent, danger, green] = rings(&mut m, start);
        assert_ne!(accent, danger);
        assert_eq!(field, accent);

        refused.set(true);
        let [field, _, _, kept] = rings(&mut m, start + Duration::from_secs(3));
        assert_eq!(field, danger);
        // A ring the caller set is kept through a refusal, and `None` hands
        // it back to the rule.
        assert_eq!(kept, green);
        own.set(None);
        let [.., handed_back] = rings(&mut m, start + Duration::from_secs(6));
        assert_eq!(handed_back, danger);

        refused.set(false);
        let [field, ..] = rings(&mut m, start + Duration::from_secs(9));
        assert_eq!(field, accent);
    }
}
