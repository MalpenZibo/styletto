//! Buttons, an action or a toggle as a tile is, a round icon button among
//! them, and the bar's pills.

use guido::prelude::*;

use crate::components::progress::busy_arc;
use crate::foundations::control::Size;
use crate::foundations::icons::{self, Icon};
use crate::foundations::motion;
use crate::foundations::tokens::radius;
use crate::foundations::tokens::{lift, opacity, stroke};
use crate::foundations::typography::LABEL_SMALL;
use crate::primitives::layout::centered_row;
use crate::primitives::text::{typed, whole_on_cut};
use crate::theme::palette::{Hue, Palette};
use crate::ui::{look, switch};

/// What a button does, by its colour: anything, the main thing, or what
/// can't be undone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Neutral,
    Accent,
    Danger,
}

impl Variant {
    /// Its hue, none while neutral.
    fn hue(self) -> Option<Hue> {
        match self {
            Variant::Neutral => None,
            Variant::Accent => Some(Hue::Accent),
            Variant::Danger => Some(Hue::Danger),
        }
    }
}

/// How a button sits at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    /// In its variant's fill (`surface` for a neutral one), its content in
    /// the colour that reads on it.
    #[default]
    Solid,
    /// Clear until hovered, then on `surface`; its content in the variant's
    /// hue as text (`text` for a neutral one), which reads on both.
    Ghost,
}

/// A fill one step brighter: more opaque if translucent, else lighter.
pub fn hovered(color: Color) -> Color {
    if color.a < 1.0 {
        color.with_alpha((color.a + lift::HOVER_ALPHA).min(1.0))
    } else {
        color.lighter(lift::HOVER)
    }
}

/// `base` filled with `rest`, and `lifted` while hovered: the fill of
/// something that turns on and off, its hover eased quicker than a change of
/// state ([`motion::toggling`], which needs the same two colours).
pub(crate) fn toggled(
    base: Container,
    rest: impl Fn() -> Color + Copy + 'static,
    lifted: impl Fn() -> Color + Copy + 'static,
) -> Container {
    base.background(rest.transition(motion::toggling(rest, lifted)))
        .when_hovered(move |s| s.background(lifted))
}

/// A pill with a label, an icon before it, or only the icon in a circle.
///
/// An action takes `on_click`. A toggle takes `active` and `on_toggle`, as
/// a tile does: while `active` it is on, filled with the accent, its
/// content in `accent.on`, whatever its variant and fill; a press calls
/// `on_toggle` with the opposite, and the owner sets `active` to what it
/// keeps. Given both, a press calls `on_click`, then `on_toggle`. Disabled,
/// on or off, it fades and takes no press.
///
/// While `busy`, as a refresh or a submit runs, it keeps its size and an arc
/// spins in place of its icon and label, in their ink; it neither lights up
/// nor gives under the pointer, and takes no press.
#[component]
pub fn button(
    label: String,
    icon: Option<Icon>,
    variant: Variant,
    fill: Fill,
    size: Size,
    /// On: filled with the accent, whatever its variant and fill. A solid
    /// accent button is filled with it already and looks the same on and
    /// off, so a toggle is a neutral or ghost one.
    active: bool,
    #[prop(default = true)] enabled: bool,
    /// Something it started runs: it spins and takes no press.
    busy: bool,
    #[prop(callback)] on_click: (),
    /// Called with the state a press asks for: the opposite of `active`.
    #[prop(callback)]
    on_toggle: fn(bool),
) -> impl Widget {
    let t = look();
    let size = size.get_untracked();
    // While off: the fill at rest, hovered, and the ink on both. A neutral
    // fill steps to the next surface, a hue brightens.
    let off = move |c: &Palette| match (fill.get(), variant.get().hue().map(|hue| c.hue(hue))) {
        (Fill::Solid, None) => (c.surface, c.surface2, c.text),
        (Fill::Solid, Some(hue)) => (hue.fill, hovered(hue.fill), hue.on),
        (Fill::Ghost, _) => (Color::TRANSPARENT, c.surface, c.ink(variant.get().hue())),
    };
    let rest = t.color(switch(active, |c| c.accent.fill, move |c| off(c).0));
    // On, the accent brightens as a hue does.
    let lifted = t.color(switch(
        active,
        |c| hovered(c.accent.fill),
        move |c| off(c).1,
    ));
    // Busy, the content stays, unseen, so the button keeps its size, and the
    // arc spins over it. A memo, so it is built again only when it changes.
    let busy = create_memo(move || busy.get());
    // As GTK's toggle button sends `clicked` before `toggled`. The state
    // asked for is the opposite of the one pressed, read before `on_click`
    // can change it or close the view it is in.
    let press = Callback::new(move || {
        let asked = !active.get_untracked();
        if let Some(on_click) = on_click.get_untracked() {
            on_click.run();
        }
        if let Some(on_toggle) = on_toggle.get_untracked() {
            on_toggle.run(asked);
        }
    });
    // Takes a press while given either, as they come and go, and not busy.
    let press = move || {
        (!busy.get() && (on_click.with(Option::is_some) || on_toggle.with(Option::is_some)))
            .then_some(press)
    };
    let ink = t.color(switch(active, |c| c.accent.on, move |c| off(c).2));
    // Busy, it doesn't light up or give under the pointer: it takes no press.
    let lifted = move || if busy.get() { rest() } else { lifted() };
    pressed_unless(
        toggled(sized(label, size), rest, lifted),
        motion::PRESS_SCALE,
        move || busy.get(),
    )
    .enabled(enabled)
    .on_click(press)
    .layout(centered_row(size.gap()).main_alignment(MainAlignment::Center))
    .children(move || {
        if busy.get() {
            vec![
                container()
                    .layout(ZStack::new().align(Alignment::CENTER))
                    .child(
                        container()
                            .opacity(0.0)
                            .layout(centered_row(size.gap()))
                            .children(content(label, icon, ink, size)),
                    )
                    .child(busy_arc(ink, size.icon_step())),
            ]
        } else {
            content(label, icon, ink, size)
        }
    })
}

/// A pill `size` tall: round ends, its content padded in from them. A
/// button with a label, a tag and the bar's pill are drawn in one.
pub(crate) fn pill_box(size: Size) -> Container {
    let height = size.height();
    container()
        .height(height)
        .padding([0.0, size.inline()])
        .corners(radius::pill(height))
}

/// A circle as wide as `size` is tall: a button without a label, and a
/// stepper's arrow.
pub(crate) fn round_box(size: Size) -> Container {
    let side = size.height();
    container()
        .width(side)
        .height(side)
        .corners(radius::pill(side))
}

/// A circle without a label, a pill with one.
fn sized(label: Signal<String>, size: Size) -> Container {
    if label.with_untracked(String::is_empty) {
        round_box(size)
    } else {
        pill_box(size)
    }
}

/// Shared button behaviour: squish and ripple on press, fade when disabled.
/// The ripple plays only where the press is taken, so the `on_click` goes on
/// the container this returns.
/// `pressed_scale` is a step of `motion`: [`motion::PRESS_SCALE`],
/// [`motion::PRESS_SCALE_WIDE`] or [`motion::PRESS_SCALE_INNER`].
pub fn pressable(base: Container, pressed_scale: f32) -> Container {
    pressed_unless(base, pressed_scale, || false)
}

/// [`pressable`], but still while `still` says so, as a busy button.
fn pressed_unless(
    base: Container,
    pressed_scale: f32,
    still: impl Fn() -> bool + Copy + 'static,
) -> Container {
    let ripple = look().color(|c| c.ripple);
    base.scale(Scale::NONE.transition(motion::tactile()))
        .when_pressed(move |s| {
            s.scale(move || {
                if still() {
                    Scale::NONE
                } else {
                    Scale::uniform(pressed_scale)
                }
            })
            // Guido plays it only where a handler takes the press, which a
            // busy button doesn't.
            .ripple_with_color(ripple)
        })
        .opacity(1.0.transition(motion::hover()))
        .when_disabled(|s| s.opacity(opacity::DISABLED).scale(Scale::NONE))
}

/// The icon, if any, then the label, if any. Whether each is there is
/// decided once; what they show follows their signals.
fn content(
    label: Signal<String>,
    kind: Signal<Option<Icon>>,
    ink: impl Fn() -> Color + Copy + 'static,
    size: Size,
) -> Vec<Container> {
    let mut children = Vec::new();
    if let Some(first) = kind.get_untracked() {
        let kind = move || kind.get().unwrap_or(first);
        children.push(icons::icon(kind, size.icon(), ink));
    }
    if !label.with_untracked(String::is_empty) {
        children.push(
            container().child(
                typed(label, size.label().em())
                    .text_box(TextEdge::Cap, TextEdge::Alphabetic)
                    .color(motion::eased_color(ink))
                    .nowrap(),
            ),
        );
    }
    children
}

/// A pill in a row of them, as under the island's resting row: clear, and
/// lit up under the pointer when it has something to do. Its icon and label,
/// if given, are quiet and light up with it, in the accent's ink while
/// `active`; anything else it holds follows them. With no `on_click` it is
/// inert: it shows what it holds, and nothing lights up or ripples, so it
/// doesn't read as a button that does nothing.
#[component]
pub fn pill(
    /// Fills it with the accent: the one chosen, as a workspace shown. A
    /// press calls `on_click` and the owner chooses, as with a row's
    /// `selected`; it is not a toggle.
    active: bool,
    /// A ring inside it, for attention.
    ring: Option<Color>,
    /// First, before the label.
    icon: Option<Icon>,
    /// Its words, with tabular figures, ellipsized when too narrow and then
    /// whole in a tooltip; none while empty.
    label: String,
    /// The label in the emphasised weight, as a workspace's number.
    bold: bool,
    /// What a press does; with none, the pill only shows.
    #[prop(callback)]
    on_click: (),
    #[prop(children)] children: (),
) -> impl Widget {
    let t = look();
    let size = Size::Sm;
    // Still while there is nothing to do, following `on_click` as it comes
    // and goes; lit up while the pointer is on one that does something.
    let inert = create_memo(move || on_click.with(Option::is_none));
    let over = create_signal(false);
    let lit_up = move || !inert.get() && over.get();
    let fill = move |off: fn(&Palette) -> Color| t.color(switch(active, |c| c.accent.fill, off));
    let (rest_fill, hover_fill) = (fill(|_| Color::TRANSPARENT), fill(|c| c.surface2));
    let background = move || if lit_up() { hover_fill() } else { rest_fill() };
    let ink = t.color(switch(
        active,
        |c| c.accent.on,
        move |c| {
            if lit_up() { c.text } else { c.sub }
        },
    ));
    let (regular, emphasised) = (
        LABEL_SMALL.resolve().weight,
        LABEL_SMALL.em().resolve().weight,
    );
    // Whether each is there, so a new label or icon changes it in place
    // rather than building it again.
    let has_icon = create_memo(move || icon.with(Option::is_some));
    let has_label = create_memo(move || !label.with(String::is_empty));
    pill_box(size)
        .background(background.transition(motion::hover()))
        // Guido plays it only while `on_click` takes the press.
        .when_pressed(move |s| s.ripple_with_color(t.color(|c| c.ripple)))
        .on_hover(move |inside| over.set(inside))
        .shadow(motion::eased_color(move || {
            Shadow::new(
                (0.0, 0.0),
                0.0,
                stroke::RING,
                ring.get().unwrap_or(Color::TRANSPARENT),
            )
            .inset()
        }))
        .on_click(on_click)
        .layout(centered_row(size.gap()))
        .child(move || {
            has_icon.get().then(|| {
                let first = icon.get_untracked().unwrap_or(Icon::X);
                icons::icon(move || icon.get().unwrap_or(first), size.icon(), ink)
            })
        })
        .child(move || {
            has_label.get().then(|| {
                whole_on_cut(label, |label| {
                    typed(label, LABEL_SMALL.tabular())
                        .font_weight(move || if bold.get() { emphasised } else { regular })
                        .text_box(TextEdge::Cap, TextEdge::Alphabetic)
                        // As the icon eases, so the two light up together.
                        .color(motion::eased_color(ink))
                        .nowrap()
                        .overflow(TextOverflow::Ellipsis)
                })
            })
        })
        .children(children)
}
