use std::time::Duration;

use guido::prelude::*;
use styletto::components::badge::{dot, icon_tile};
use styletto::components::button::{Fill, button};
use styletto::components::level::{Glyph, Level, Levels, level_indicator};
use styletto::components::notification::app_icon;
use styletto::components::progress::{progress_bar, ring};
use styletto::components::roll;
use styletto::components::sparkline::sparkline;
use styletto::components::tag::{Tone, tag};
use styletto::components::tooltip::tooltip;
use styletto::foundations::control::Size;
use styletto::foundations::icons::{artwork, initial, picture, spinning};
use styletto::foundations::tokens::{TileSize, icon as icon_box, size as space, tile};
use styletto::foundations::typography as ty;
use styletto::foundations::typography::Typeset;
use styletto::primitives::text::caption;
use styletto::{Icon, centered_row, icon, look};

use super::{ICON_SIZES, ICON_STEPS};
use crate::stories::story::Ctx;

pub fn progress(ctx: &Ctx) -> Container {
    let value = ctx.number("Value", 0.0..=100.0, 40.0);
    let size = ctx.choice("Ring size", ICON_STEPS, 4);
    let t = look();
    let fraction = move || value.get() / 100.0;
    let color = t.color(move |c| match value.get() {
        v if v <= 15.0 => c.danger.fill,
        v if v <= 30.0 => c.warning.fill,
        _ => c.accent.fill,
    });
    container()
        .layout(
            Flex::column()
                .spacing(space::S6.px())
                .cross_alignment(CrossAlignment::Center),
        )
        .child(
            container()
                .width(space::S60.px())
                .child(progress_bar(fraction).color(color)),
        )
        .child(container().child(move || ring(fraction).color(color).size(ICON_SIZES[size.get()])))
}

pub fn sparklines(ctx: &Ctx) -> Container {
    const SLOTS: usize = 40;
    let running = ctx.bool("Running", true);
    let fixed = ctx.bool("Scale to 100", true);
    let height = ctx.choice("Height", &["S4", "S6", "S8", "S10"], 2);
    let samples = create_signal(Vec::<f32>::new());
    // A random walk, from a seed of its own: no dependency for a demo.
    let seed = std::cell::Cell::new(0x2545_f491_u32);
    set_interval(Duration::from_millis(300), move || {
        if !running.get_untracked() {
            return;
        }
        let next = seed
            .get()
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        seed.set(next);
        let step = (next >> 16) as f32 / 65_536.0 * 24.0 - 12.0;
        samples.update(|samples| {
            let last = samples.last().copied().unwrap_or(30.0);
            samples.push((last + step).clamp(0.0, 100.0));
            if samples.len() > SLOTS {
                samples.remove(0);
            }
        });
    });
    let samples = samples.read_only();
    container().width(space::S60.px()).child(move || {
        let steps = [space::S4, space::S6, space::S8, space::S10];
        let line = sparkline(samples, SLOTS).height(steps[height.get()]);
        if fixed.get() { line.top(100.0) } else { line }
    })
}

const LOOKS: &[&str] = &["Label", "Title", "Display S", "Display M", "Display L"];
const LOOK_TYPES: [ty::Type; 5] = [
    ty::LABEL_MEDIUM,
    ty::TITLE_MEDIUM,
    ty::DISPLAY_SMALL,
    ty::DISPLAY_MEDIUM,
    ty::DISPLAY_LARGE,
];

pub fn rolling(ctx: &Ctx) -> Container {
    let value = ctx.number("Value", 0.0..=999.0, 128.0);
    let ticking = ctx.bool("Tick every second", true);
    let kind = ctx.choice("Type", LOOKS, 3);
    let seconds = create_signal(0u32);
    set_interval(Duration::from_secs(1), move || {
        if ticking.get_untracked() {
            seconds.update(|s| *s += 1);
        }
    });
    let t = look();
    container()
        .layout(
            Flex::column()
                .spacing(space::S4.px())
                .cross_alignment(CrossAlignment::Center),
        )
        .child(container().child(move || {
            roll::rolling(move || {
                let s = seconds.get();
                format!("{:02}:{:02}", s / 60 % 60, s % 60)
            })
            .look(LOOK_TYPES[kind.get()].em())
            .color(t.color(|c| c.text))
        }))
        .child(
            roll::rolling(move || format!("{:.0}%", value.get()))
                .look(ty::DISPLAY_XSMALL.em())
                .color(t.color(|c| c.accent.text)),
        )
}

const PRESETS: &[&str] = &[
    "Battery",
    "Volume",
    "Wi-Fi",
    "Secured",
    "Keyboard",
    "Mouse",
    "Headphones",
    "Headset",
    "Gamepad",
];
const PRESET_LEVELS: [Levels; 9] = [
    Levels::BATTERY,
    Levels::VOLUME,
    Levels::WIFI,
    Levels::WIFI_LOCK,
    Levels::KEYBOARD_BATTERY,
    Levels::MOUSE_BATTERY,
    Levels::HEADPHONES_BATTERY,
    Levels::HEADSET_BATTERY,
    Levels::GAMEPAD_BATTERY,
];
// The presets, by their index in `PRESETS`: a battery, a volume, and from
// `DEVICES` on a device's charge.
const BATTERY: usize = 0;
const VOLUME: usize = 1;
const DEVICES: usize = 4;
const LEVELS: &[&str] = &["As the app decides", "Normal", "Good", "Warn", "Alert"];
const LEVEL_CHOICES: [Option<Level>; 5] = [
    None,
    Some(Level::Normal),
    Some(Level::Good),
    Some(Level::Warn),
    Some(Level::Alert),
];
/// Where a battery turns to a warning, then an alert: the app's policy,
/// not styletto's.
const BATTERY_LEVELS: (f32, f32) = (30.0, 15.0);

/// The level an app would give a reading: a battery, or a device's, is
/// good on the charger, warns at 30% and alerts at 15%; a volume and a
/// signal stay normal.
fn decided(preset: usize, value: f32, charging: bool) -> Level {
    match preset {
        BATTERY | DEVICES.. if charging => Level::Good,
        BATTERY | DEVICES.. => Level::below(value, BATTERY_LEVELS.0, BATTERY_LEVELS.1),
        _ => Level::Normal,
    }
}

/// The icon of a state off the scale: a battery charging, a volume muted.
fn state_icon(preset: usize, charging: bool, muted: bool) -> Option<Icon> {
    match preset {
        BATTERY => charging.then_some(Icon::BatteryCharging),
        VOLUME => muted.then_some(Icon::VolumeOff),
        _ => None,
    }
}

/// A value as the icon of its level, picked from a preset's set, or as a
/// ring, inked by a level the app decides. Charging applies to the battery
/// and the devices, muted to the volume. Below, every preset at a few
/// values and in its states.
pub fn level_indicators(ctx: &Ctx) -> Container {
    let preset = ctx.choice("Preset", PRESETS, 0);
    let value = ctx.number("Value", 0.0..=100.0, 12.0);
    let charging = ctx.bool("Charging", false);
    let muted = ctx.bool("Muted", false);
    let percent = ctx.bool("Show percentage", true);
    let level = ctx.choice("Level", LEVELS, 0);
    let ring = ctx.bool("Ring", false);
    let glyph = move || if ring.get() { Glyph::Ring } else { Glyph::Icon };
    let chosen = level_indicator(move || PRESET_LEVELS[preset.get()], value)
        .icon(move || state_icon(preset.get(), charging.get(), muted.get()))
        .level(move || {
            LEVEL_CHOICES[level.get()]
                .unwrap_or_else(|| decided(preset.get(), value.get(), charging.get()))
        })
        .percent(percent)
        .glyph(glyph)
        .size(Size::Md);
    let gallery = |preset: usize, name: &'static str| {
        let at = move |value: f32, charging: bool, muted: bool| {
            level_indicator(PRESET_LEVELS[preset], value)
                .icon(state_icon(preset, charging, muted))
                .level(decided(preset, value, charging))
                .percent(percent)
                .glyph(glyph)
        };
        let state = match preset {
            BATTERY | DEVICES.. => Some(at(50.0, true, false)),
            VOLUME => Some(at(0.0, false, true)),
            _ => None,
        };
        container()
            .layout(centered_row(space::S4.px()))
            .child(container().width(space::S20.px()).child(caption(name)))
            .children([0.0, 12.0, 30.0, 60.0, 100.0].map(move |value| at(value, false, false)))
            .child(state)
    };
    container()
        .layout(
            Flex::column()
                .spacing(space::S6.px())
                .cross_alignment(CrossAlignment::Center),
        )
        .child(chosen)
        .child(
            container()
                .layout(Flex::column().spacing(space::S3.px()))
                .children((0..PRESETS.len()).map(|preset| gallery(preset, PRESETS[preset]))),
        )
}

/// What marks something wanting attention, as the island shows it: the
/// unread dot, the glowing tag of what is in use, the tile an alert opens
/// with, the initial of what has no icon, the spinner of what runs.
pub fn badges(ctx: &Ctx) -> Container {
    let urgent = ctx.bool("Urgent", false);
    let microphone = ctx.bool("Microphone", true);
    let camera = ctx.bool("Camera", true);
    let screen = ctx.bool("Screen share", false);
    let name = ctx.text("Initial of", "Firefox");
    let t = look();
    // A screen shared is graver than a microphone or a camera in use.
    let tone = move || {
        if screen.get() {
            Tone::Danger
        } else {
            Tone::Warning
        }
    };
    let used = |on: RwSignal<bool>, kind: Icon| {
        container()
            .visible(on)
            .child(icon(kind, icon_box::XSMALL.px(), move || tone().ink()))
    };
    container()
        .layout(centered_row(space::S8.px()))
        .child(labelled(
            "unread",
            MARK,
            dot(t.color(move |c| {
                if urgent.get() {
                    c.danger.fill
                } else {
                    c.accent.fill
                }
            })),
        ))
        .child(labelled(
            "privacy",
            MARK,
            container()
                .visible(move || microphone.get() || camera.get() || screen.get())
                .child(
                    tag()
                        .tone(tone)
                        .glow(true)
                        .child(used(microphone, Icon::Mic))
                        .child(used(camera, Icon::Webcam))
                        .child(used(screen, Icon::ScreenShare)),
                ),
        ))
        .child(labelled(
            "alert",
            MARK,
            icon_tile(Icon::Battery, t.color(|c| c.danger.text)),
        ))
        .child(labelled("initial", MARK, initial(name)))
        .child(labelled(
            "running",
            MARK,
            spinning(Icon::Refresh)
                .size(icon_box::MEDIUM)
                .color(t.color(|c| c.accent.text)),
        ))
}

const TONES: &[&str] = &["Neutral", "Accent", "Success", "Warning", "Danger"];
const TONE_OF: [Tone; 5] = [
    Tone::Neutral,
    Tone::Accent,
    Tone::Success,
    Tone::Warning,
    Tone::Danger,
];

/// Tags, which show and take no press: a count in a tone, the player
/// shown, readings on the surface.
pub fn tags(ctx: &Ctx) -> Container {
    let count = ctx.number("Updates", 0.0..=99.0, 12.0);
    let tone = ctx.choice("Tone", TONES, 1);
    let glow = ctx.bool("Glow", false);
    let chosen = ctx.bool("Player chosen", true);
    let t = look();
    let tone = move || TONE_OF[tone.get()];
    let player = move || {
        if chosen.get() {
            Tone::Accent
        } else {
            Tone::Neutral
        }
    };
    container()
        .layout(Flex::column().spacing(space::S4.px()))
        .child(sized(
            Size::Xxs,
            "Small",
            container()
                .layout(centered_row(space::S2.px()))
                .child(
                    tag()
                        .tone(tone)
                        .glow(glow)
                        .child(icon(Icon::Download, icon_box::SMALL.px(), move || {
                            tone().ink()
                        }))
                        .child(
                            text(move || count.get().round().to_string())
                                .typeset(ty::LABEL_SMALL)
                                .text_box(TextEdge::Cap, TextEdge::Alphabetic)
                                .color(move || tone().ink())
                                .nowrap(),
                        ),
                )
                .child(
                    tag().tone(player).child(
                        text("Spotify")
                            .typeset(ty::LABEL_XSMALL.em())
                            .text_box(TextEdge::Cap, TextEdge::Alphabetic)
                            .color(move || player().ink())
                            .nowrap(),
                    ),
                ),
        ))
        .child(sized(
            Size::Sm,
            "Medium",
            tag()
                .size(Size::Sm)
                .child(icon(
                    Icon::Headphones,
                    icon_box::SMALL.px(),
                    t.color(|c| c.sub),
                ))
                .child(
                    text("WH-1000XM4 · 70%")
                        .typeset(ty::LABEL_XSMALL)
                        .color(t.eased(|c| c.sub))
                        .nowrap(),
                ),
        ))
        .child(sized(
            Size::Md,
            "Large",
            tag()
                .size(Size::Md)
                .child(icon(
                    Icon::Battery,
                    icon_box::MEDIUM.px(),
                    t.color(|c| c.text),
                ))
                .child(
                    text("84%")
                        .typeset(ty::LABEL_MEDIUM)
                        .color(t.eased(|c| c.text))
                        .nowrap(),
                )
                .child(caption("Empty in 3h 10m")),
        ))
}

/// An app's icon and a cover drawn as SVGs, as the icon theme or a player
/// would hand them over.
const ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="40" rx="11" fill="#9ece6a"/><circle cx="24" cy="24" r="9" fill="#1a1b26"/></svg>"##;
const COVER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#bb9af7"/><stop offset="1" stop-color="#ff9e64"/></linearGradient></defs><rect width="64" height="64" fill="url(#g)"/><circle cx="32" cy="32" r="12" fill="#1a1b26" fill-opacity="0.5"/></svg>"##;

fn svg(source: &str) -> ImageSource {
    ImageSource::SvgBytes(source.as_bytes().to_vec().into())
}

const TILES: &[&str] = &["XSmall", "Small", "Medium", "Large", "XLarge", "XXLarge"];
const TILE_SIZES: [TileSize; 6] = [
    tile::XSMALL,
    tile::SMALL,
    tile::MEDIUM,
    tile::LARGE,
    tile::XLARGE,
    tile::XXLARGE,
];

pub fn pictures(ctx: &Ctx) -> Container {
    let found = ctx.bool("Found", true);
    let size = ctx.choice("Size", TILES, 2);
    let t = look();
    container()
        .layout(centered_row(space::S8.px()))
        .child(labelled(
            "picture",
            PICTURE,
            container().child(move || {
                let size = TILE_SIZES[size.get()];
                picture()
                    .source(found.get().then(|| svg(ICON_SVG)))
                    .size(size)
                    .fallback(initial("Slack").size(size))
            }),
        ))
        .child(labelled(
            "artwork",
            PICTURE,
            container().child(move || {
                let size = TILE_SIZES[size.get()];
                artwork()
                    .source(found.get().then(|| svg(COVER_SVG)))
                    .size(size)
                    .fallback(app_icon(Icon::Music, t.color(|c| c.accent.fill)).size(size))
            }),
        ))
}

/// The cells marks and pictures are centred in.
const MARK: f32 = 38.0;
const PICTURE: f32 = 64.0;

/// A mark centred in a cell `height` tall, named under it.
fn labelled(name: &'static str, height: f32, shown: impl Widget + 'static) -> Container {
    container()
        .layout(
            Flex::column()
                .spacing(space::S2.px())
                .cross_alignment(CrossAlignment::Center),
        )
        .child(
            container()
                .height(height)
                .layout(Flex::column().center())
                .child(shown),
        )
        .child(caption(name))
}

/// A tag of `size` in its row, named before it.
fn sized(size: Size, name: &'static str, shown: impl Widget + 'static) -> Container {
    container()
        .layout(centered_row(space::S4.px()))
        .child(container().width(space::S15.px()).child(caption(name)))
        .child(container().height(size.height()).child(shown))
}

/// A bar's icons, each with a tooltip saying what it stands for, the last
/// one long enough to wrap: the pointer resting on one shows it, and
/// running along the bar shows the next at once.
pub fn tooltips(ctx: &Ctx) -> Container {
    let network = ctx.text("Wi-Fi says", "Home network, 72%");
    let bar_icon = |kind| button().icon(kind).size(Size::Sm).fill(Fill::Ghost);
    container()
        .padding(space::S1.px())
        .layout(centered_row(space::S0_5.px()))
        .child(tooltip(network).child(bar_icon(Icon::Wifi)))
        .child(tooltip("VPN: Office").child(bar_icon(Icon::Vpn)))
        .child(tooltip("Bluetooth: 2 devices").child(bar_icon(Icon::Bluetooth)))
        .child(tooltip("Volume: 40%").child(bar_icon(Icon::Volume)))
        .child(
            tooltip(
                "Updates: couldn't check, as the package database is locked \
                 by another package manager",
            )
            .child(bar_icon(Icon::Package)),
        )
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use guido::prelude::*;
    use styletto::Icon;
    use styletto::components::list::empty;
    use styletto::components::tooltip::tooltip;
    use styletto::foundations::motion::{TOOLTIP_DELAY_MS, TOOLTIP_SKIP_MS};

    use crate::stories::mounted::{FRAME, Mounted};

    /// Simulated time, stepped frame by frame as the real loop does.
    struct Clock {
        start: Instant,
        now: u64,
    }

    impl Clock {
        fn new() -> Self {
            Clock {
                start: Instant::now(),
                now: 0,
            }
        }

        /// Steps `m` frame by frame to `ms`, and gives that moment.
        fn to(&mut self, m: &mut Mounted<()>, ms: u64) -> Instant {
            while self.now < ms {
                self.now = (self.now + FRAME.as_millis() as u64).min(ms);
                m.step_at(self.start + Duration::from_millis(self.now));
            }
            self.start + Duration::from_millis(self.now)
        }

        /// The pointer moved to `x`, 10 down, at `ms`.
        fn point(&mut self, m: &mut Mounted<()>, x: f32, ms: u64) {
            self.point_at(m, x, 10.0, ms);
        }

        /// The pointer moved to `x`, `y`, at `ms`.
        fn point_at(&mut self, m: &mut Mounted<()>, x: f32, y: f32, ms: u64) {
            let when = self.to(m, ms);
            m.send_at(Event::mouse_move(x, y), when);
        }
    }

    /// Two anchors side by side, 40 wide and 20 tall, each with a tooltip,
    /// and the first one's text.
    fn mounted() -> Option<(Mounted<()>, Clock, RwSignal<String>)> {
        let (m, first) = Mounted::<()>::new(|_| {
            let first = create_signal("First".to_string());
            let anchor = || container().width(40.0).height(20.0);
            let row = container()
                .layout(Flex::row())
                .child(tooltip(first).child(anchor()))
                .child(tooltip("A second, longer tooltip").child(anchor()));
            (row, first)
        })?;
        let clock = Clock::new();
        Some((m, clock, first))
    }

    #[test]
    fn a_tooltip_shows_once_the_pointer_rests_and_goes_when_it_leaves() {
        let Some((mut m, mut clock, _)) = mounted() else {
            return;
        };

        clock.point(&mut m, 10.0, 0);
        clock.to(&mut m, TOOLTIP_DELAY_MS - 100);
        assert!(m.popups().is_empty(), "not before the delay");
        clock.to(&mut m, TOOLTIP_DELAY_MS + 100);
        let popups = m.popups();
        assert_eq!(popups.len(), 1, "after the delay");
        // As wide as its bubble: more than its text's few letters.
        assert!(popups[0].1.0 > 20.0, "{popups:?}");

        // Off the anchors: gone.
        clock.point(&mut m, 150.0, TOOLTIP_DELAY_MS + 150);
        clock.to(&mut m, TOOLTIP_DELAY_MS + 200);
        assert!(m.popups().is_empty());
    }

    #[test]
    fn a_neighbours_tooltip_shows_at_once_just_after_one_closed() {
        let Some((mut m, mut clock, _)) = mounted() else {
            return;
        };
        let open = TOOLTIP_DELAY_MS + 100;

        clock.point(&mut m, 10.0, 0);
        clock.to(&mut m, open);
        let first = m.popups();
        assert_eq!(first.len(), 1);
        // Straight onto the second anchor: its tooltip, at once, wider than
        // the first, as its text is.
        clock.point(&mut m, 50.0, open + 16);
        clock.to(&mut m, open + 64);
        let second = m.popups();
        assert_eq!(second.len(), 1);
        assert_ne!(second[0].0, first[0].0);
        assert!(second[0].1.0 > first[0].1.0, "{first:?} {second:?}");
        // Wider than the window it is opened from: sized to the whole bubble.
        assert!(second[0].1.0 > 120.0, "{second:?}");

        // Off both for longer than the skip, then back: the delay again.
        clock.point(&mut m, 150.0, open + 80);
        clock.point(&mut m, 10.0, open + 80 + TOOLTIP_SKIP_MS + 100);
        clock.to(&mut m, open + 80 + TOOLTIP_SKIP_MS + 200);
        assert!(m.popups().is_empty());
    }

    #[test]
    fn a_press_of_any_button_puts_a_tooltip_away_and_still_reaches_the_anchor() {
        // A round after the first may open at once, the last one having just
        // closed: what is checked here is the press, not the delay.
        for button in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            let clicks = std::rc::Rc::new(std::cell::Cell::new(0));
            let counted = clicks.clone();
            let Some((mut m, ())) = Mounted::<()>::new(move |_| {
                let count = |counted: &std::rc::Rc<std::cell::Cell<i32>>| {
                    let counted = counted.clone();
                    move || counted.set(counted.get() + 1)
                };
                let anchor = container()
                    .width(40.0)
                    .height(20.0)
                    .on_click(count(&counted))
                    .on_right_click(count(&counted))
                    .on_middle_click(count(&counted));
                (container().child(tooltip("Pressed").child(anchor)), ())
            }) else {
                return;
            };
            let mut clock = Clock::new();
            let open = TOOLTIP_DELAY_MS + 100;

            clock.point(&mut m, 10.0, 0);
            clock.to(&mut m, open);
            assert_eq!(m.popups().len(), 1);
            let when = clock.to(&mut m, open + 16);
            m.send_at(Event::mouse_down(10.0, 10.0, button), when);
            m.send_at(Event::mouse_up(10.0, 10.0, button), when);
            clock.to(&mut m, open + 64);
            assert!(m.popups().is_empty(), "{button:?}");
            assert_eq!(clicks.get(), 1, "the {button:?} press reached the anchor");
            // Resting on it still, it doesn't come back.
            clock.to(&mut m, open + 64 + TOOLTIP_DELAY_MS + 100);
            assert!(m.popups().is_empty(), "{button:?}");
            // Once the pointer has left and come back, it does.
            let back = open + 64 + TOOLTIP_DELAY_MS + 200;
            clock.point(&mut m, 150.0, back);
            clock.point(&mut m, 10.0, back + 16);
            clock.to(&mut m, back + 16 + TOOLTIP_DELAY_MS + 100);
            assert_eq!(m.popups().len(), 1, "{button:?}");
        }
    }

    #[test]
    fn a_long_tooltip_wraps_at_its_max_width() {
        let Some((mut m, ())) = Mounted::<()>::new(|_| {
            let anchor = container().width(40.0).height(20.0);
            let tip = tooltip("A tooltip long enough to run past a hundred pixels")
                .max_width(100.0)
                .child(anchor);
            (container().child(tip), ())
        }) else {
            return;
        };
        let mut clock = Clock::new();

        clock.point(&mut m, 10.0, 0);
        clock.to(&mut m, TOOLTIP_DELAY_MS + 100);
        let popups = m.popups();
        assert_eq!(popups.len(), 1);
        let (width, height) = popups[0].1;
        // No wider than it was let be, and taller for it: its lines wrapped.
        assert!(width <= 100.0, "{popups:?}");
        assert!(height > 30.0, "{popups:?}");
    }

    /// Far longer than the 200 wide window holds on a line, or three.
    const LONG: &str = "A text far too long to fit the window it is shown in, which goes \
                        on and on past one line, past two, past three and more, until \
                        whatever holds it has to cut it short somewhere";

    /// The popups open, with the pointer resting at `x`, `y` on what `build`
    /// makes, 200 by 100.
    fn tips_at(build: impl Fn() -> Container + 'static, x: f32, y: f32) -> Option<Vec<(f32, f32)>> {
        let (mut m, ()) = Mounted::<()>::new(move |_| (build(), ()))?;
        let mut clock = Clock::new();
        clock.point_at(&mut m, x, y, 0);
        clock.to(&mut m, TOOLTIP_DELAY_MS + 100);
        Some(m.popups().into_iter().map(|(_, size)| size).collect())
    }

    /// `shown` across the window.
    fn wide(shown: impl Widget + 'static) -> Container {
        container().width(fill()).child(shown)
    }

    /// From a text, a component showing it where it may be cut short.
    type Build = fn(&'static str) -> Container;

    /// Each text a component cuts short, and a point on it in the window,
    /// near where a short one starts.
    fn cut_texts() -> [(&'static str, Build, (f32, f32)); 9] {
        use styletto::components::button::pill;
        use styletto::components::list::{page_header, row};
        use styletto::components::notification::{notification, notification_group};
        [
            ("row title", |text| wide(row(text)), (24.0, 15.0)),
            (
                "row subtitle",
                |text| wide(row("Title").subtitle(text)),
                (24.0, 33.0),
            ),
            (
                "page header title",
                |text| wide(page_header(text)),
                (24.0, 14.0),
            ),
            (
                "page header subtitle",
                |text| wide(page_header("Title").subtitle(text)),
                (24.0, 28.0),
            ),
            (
                "notification title",
                |text| wide(notification(text)),
                (24.0, 15.0),
            ),
            (
                "notification body",
                |text| wide(notification("Title").body(text)),
                (24.0, 34.0),
            ),
            (
                "group header",
                |text| wide(notification_group(text).count(2usize)),
                (24.0, 14.0),
            ),
            (
                "empty state detail",
                |text| {
                    wide(
                        empty(Icon::Package, "Couldn't check")
                            .detail(text)
                            .detail_lines(1),
                    )
                },
                (100.0, 88.0),
            ),
            (
                "pill label",
                |text| container().width(80.0).child(pill().label(text)),
                (24.0, 14.0),
            ),
        ]
    }

    #[test]
    fn a_text_cut_short_shows_whole_in_a_tooltip_and_one_that_fits_none() {
        let mut wrong = Vec::new();
        for (name, build, (x, y)) in cut_texts() {
            for (text, cut) in [(LONG, true), ("Short", false)] {
                let Some(tips) = tips_at(move || build(text), x, y) else {
                    return;
                };
                if tips.len() != usize::from(cut) {
                    wrong.push(format!("{name}, cut {cut}: {tips:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn of_a_tooltip_inside_another_only_the_innermost_with_something_to_say_opens() {
        use styletto::components::button::pill;
        let outer = |label: &'static str| {
            container()
                .width(80.0)
                .child(tooltip("Outer").child(pill().label(label)))
        };
        // On a cut label, its own tooltip, wrapping the whole label: wide.
        let Some(tips) = tips_at(move || outer(LONG), 24.0, 14.0) else {
            return;
        };
        assert_eq!(tips.len(), 1, "{tips:?}");
        assert!(tips[0].0 > 150.0, "{tips:?}");
        // On a label that fits, the one around it: a word wide.
        let Some(tips) = tips_at(move || outer("Short"), 24.0, 14.0) else {
            return;
        };
        assert_eq!(tips.len(), 1, "{tips:?}");
        assert!(tips[0].0 < 100.0, "{tips:?}");
    }

    #[test]
    fn from_an_inner_anchor_sticking_out_into_the_outer_one_the_inner_stays() {
        // The inner anchor runs 80 past the outer's 40 (natural, so the
        // outer doesn't hold it to its width).
        let Some((mut m, ())) = Mounted::<()>::new(|_| {
            let inner =
                tooltip("The inner one, longer").child(container().width(120.0).height(20.0));
            let outer = tooltip("O").child(
                container()
                    .width(40.0)
                    .height(20.0)
                    .child(container().width(natural()).child(inner)),
            );
            (container().child(outer), ())
        }) else {
            return;
        };
        let mut clock = Clock::new();
        let open = TOOLTIP_DELAY_MS + 100;
        // Onto the inner where it sticks out, past the outer's box: the
        // inner's opens.
        clock.point(&mut m, 100.0, 0);
        clock.to(&mut m, open);
        let first = m.popups();
        assert_eq!(first.len(), 1, "{first:?}");
        // Along it into the outer's box, still on the inner: the outer is
        // the one around, not a new innermost, and the inner's stays.
        clock.point(&mut m, 30.0, open + 16);
        clock.to(&mut m, open + 16 + open);
        assert_eq!(m.popups(), first);
    }

    #[test]
    fn off_a_cut_label_onto_the_pill_around_it_its_tooltip_opens() {
        use styletto::components::button::pill;
        let Some((mut m, ())) = Mounted::<()>::new(|_| {
            let tipped = tooltip("Outer").child(pill().icon(Icon::Package).label(LONG));
            (container().width(120.0).child(tipped), ())
        }) else {
            return;
        };
        let mut clock = Clock::new();
        let open = TOOLTIP_DELAY_MS + 100;
        clock.point_at(&mut m, 60.0, 14.0, 0);
        clock.to(&mut m, open);
        let label = m.popups();
        assert_eq!(label.len(), 1, "{label:?}");
        // Onto the icon, still on the pill: the label's goes, the pill's
        // comes, at once as one just closed.
        clock.point_at(&mut m, 16.0, 14.0, open + 16);
        clock.to(&mut m, open + 64);
        let pill = m.popups();
        assert_eq!(pill.len(), 1, "{pill:?}");
        assert_ne!(pill[0].0, label[0].0);
    }

    #[test]
    fn a_press_on_a_cut_notification_still_opens_it() {
        use styletto::components::notification::notification;
        let Some((mut m, ())) = Mounted::<&'static str>::new(|asked| {
            let card = notification(LONG)
                .body(LONG)
                .on_click(move || asked.borrow_mut().push("open"));
            (wide(card), ())
        }) else {
            return;
        };
        assert_eq!(m.click(100.0, 50.0), vec!["open"]);
    }

    #[test]
    fn a_tooltip_whose_text_changes_follows_its_width() {
        let Some((mut m, mut clock, first)) = mounted() else {
            return;
        };
        let open = TOOLTIP_DELAY_MS + 100;

        clock.point(&mut m, 10.0, 0);
        clock.to(&mut m, open);
        let before = m.popups();
        assert_eq!(before.len(), 1);

        first.set("First, and then some more".to_string());
        clock.to(&mut m, open + 64);
        let after = m.popups();
        assert_eq!(after.len(), 1);
        assert!(after[0].1.0 > before[0].1.0, "{before:?} {after:?}");
        // The same popup, grown with its text.
        assert_eq!(after[0].0, before[0].0);

        // Empty: none.
        first.set(String::new());
        clock.to(&mut m, open + 128);
        assert!(m.popups().is_empty());
    }
}
