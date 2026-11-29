//! Quick-settings tiles: a pill on the surface while off, filled with the
//! accent and squircle-cornered while on.

use guido::prelude::*;

use crate::components::button::{hovered, pressable, toggled};
use crate::foundations::control::Size;
use crate::foundations::icons::{self, Icon};
use crate::foundations::motion;
use crate::foundations::tokens::{radius, shade, size};
use crate::foundations::typography::{LABEL_MEDIUM, LABEL_SMALL, Typeset};
use crate::primitives::layout::centered_row;
use crate::primitives::text::marquee;
use crate::theme::palette;
use crate::ui::{flip, look, switch};

fn icon_box() -> f32 {
    Size::Lg.height()
}
/// Inset from the tile's edges.
fn inset() -> f32 {
    size::S3.px()
}
fn height() -> f32 {
    icon_box() + 2.0 * inset()
}

/// A pill while off, a squircle of `on_radius` while on.
fn shape(active: Signal<bool>, height: f32, on_radius: f32) -> impl Fn() -> Corners + Copy {
    move || {
        if active.get() {
            radius::shape(on_radius)
        } else {
            radius::pill(height)
        }
    }
}

/// The icon box's radius, concentric with the tile's at `inset`.
fn box_radius() -> f32 {
    radius::within(radius::MEDIUM.px(), inset())
}

/// A wide tile with two targets, as on Android: the icon toggles, the rest
/// opens the details.
///
/// On while `active`; a press that toggles calls `on_toggle` with the
/// opposite, and the owner sets `active` to what it keeps.
///
/// As tall as a small tile, whatever its title and subtitle say: a long one
/// takes one line and slides to show its end, as a [`marquee`] does. In a
/// row that stretches its children, as a `Flex::row()` does by default, the
/// tiles side by side are all as tall as the tallest, should a large font
/// make one taller.
#[component]
pub fn tile(
    #[prop(required)] icon: Icon,
    #[prop(required)] title: String,
    /// Empty, the title stands alone in the middle of the tile. A long one
    /// slides to show its end, as a long title does: a tile keeps one height.
    subtitle: String,
    active: bool,
    #[prop(callback)] on_toggle: fn(bool),
    /// Without it, the whole tile toggles.
    #[prop(callback)]
    on_open: (),
) -> impl Widget {
    let t = look();
    // What reads on the tile: the accent's on-colour while on.
    let ink = t.color(switch(active, |c| c.accent.on, |c| c.text));
    let toggle = flip(active, on_toggle);
    let label_click = move || match on_open.get_untracked() {
        Some(open) => open.run(),
        None => toggle(),
    };

    let rest = t.color(switch(
        active,
        |_| palette::SHADE.with_alpha(shade::REST),
        |c| c.surface2,
    ));
    let lifted = t.color(switch(
        active,
        |_| palette::SHADE.with_alpha(shade::HOVER),
        |c| hovered(c.surface2),
    ));
    // Where the pointer is on the icon box, a press toggles: the box lights
    // up and the body, whose press opens, stays at rest.
    let over_box = create_signal(false);
    let icon_box = pressable(
        toggled(
            container()
                .width(icon_box())
                .height(icon_box())
                .corners(shape(active, icon_box(), box_radius()).transition(motion::spring())),
            rest,
            lifted,
        ),
        motion::PRESS_SCALE_INNER,
    )
    .layout(Flex::column().center())
    .on_hover(move |inside| over_box.set(inside))
    .on_click(toggle)
    .child(icons::icon(icon, Size::Md.icon(), ink));

    // An empty subtitle takes no line, so the title sits in the middle. A
    // memo, so that the line is rebuilt only when it comes or goes. As tall
    // as its lines, the label is centred on the icon box by the tile's row,
    // with a subtitle or without.
    let has_subtitle = create_memo(move || subtitle.with(|s| !s.is_empty()));
    // The pointer coming anywhere on the tile plays a long title and
    // subtitle again.
    let entered = create_signal(0_u32);
    let label = container()
        .width(fill())
        .padding([0.0, size::S4.px(), 0.0, inset()])
        .layout(Flex::column().spacing(size::S0_5.px()))
        .child(marquee(
            move || {
                text(title)
                    .typeset(LABEL_MEDIUM.em())
                    .color(motion::eased_color(ink))
            },
            entered,
        ))
        .child(move || {
            has_subtitle.get().then(|| {
                marquee(
                    move || {
                        text(subtitle)
                            .typeset(LABEL_SMALL)
                            // On a fill the on-colour is the only one that
                            // reads; off it, the secondary text.
                            .color(t.eased(switch(active, |c| c.accent.on, |c| c.sub)))
                    },
                    entered,
                )
            })
        });

    // The icon box or the label, whichever is taller, with the inset around
    // it: `height()` unless a large font makes the label taller. No fixed height, so
    // a row that stretches its children gives the tiles in it the height of
    // the tallest. The corners stay those of `height()`, as the neighbours'.
    //
    // Under the pointer the body lights up as a small tile does, unless the
    // pointer is on the icon box.
    let body = t.color(switch(active, |c| c.accent.fill, |c| c.surface));
    let body_lifted = move || {
        if over_box.get() {
            body()
        } else {
            hovered(body())
        }
    };
    pressable(
        toggled(
            container()
                .width(fill())
                .corners(shape(active, height(), radius::MEDIUM.px()).transition(motion::spring()))
                .overflow(Overflow::Hidden),
            body,
            body_lifted,
        ),
        motion::PRESS_SCALE_WIDE,
    )
    .layout(centered_row(0.0))
    .padding([inset(), 0.0, inset(), inset()])
    .on_hover(move |inside| {
        if inside {
            entered.update(|n| *n += 1);
        }
    })
    .on_click(label_click)
    .child(icon_box)
    .child(label)
}

/// A compact icon-only tile; the whole tile toggles, as a wide tile's icon
/// does.
#[component]
pub fn small_tile(
    #[prop(required)] icon: Icon,
    active: bool,
    #[prop(callback)] on_toggle: fn(bool),
) -> impl Widget {
    let t = look();
    let rest = t.color(switch(active, |c| c.accent.fill, |c| c.surface));
    pressable(
        toggled(
            container()
                .width(fill())
                // At least, so that beside a wide tile a large font made
                // taller it can be stretched to its height.
                .height(at_least(height()))
                .corners(shape(active, height(), radius::MEDIUM.px()).transition(motion::spring())),
            rest,
            move || hovered(rest()),
        ),
        motion::PRESS_SCALE,
    )
    .layout(Flex::column().center())
    .on_click(flip(active, on_toggle))
    .child(icons::icon(
        icon,
        Size::Md.icon(),
        t.color(switch(active, |c| c.accent.on, |c| c.text)),
    ))
}
