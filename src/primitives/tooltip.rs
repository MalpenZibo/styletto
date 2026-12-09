//! The mechanism of a tooltip: a bubble on a popup of its own, opened by a
//! pointer resting on what it is added to.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use guido::prelude::*;
use guido::reactive::GlobalSignal;

use crate::foundations::motion;
use crate::foundations::tokens::{radius, size as space};
use crate::foundations::typography::LABEL_SMALL;
use crate::primitives::text::typed;
use crate::ui::{carried, look};

/// The moment after a tooltip closed, while the next one opens at once, so
/// a pointer run along a bar reads each icon without waiting: the timer
/// that ends it, pending.
static COOLING: GlobalSignal<Option<TimerHandle>> = GlobalSignal::new(|| None);

/// `base`, which `anchor` measures, with a
/// [`tooltip`](crate::components::tooltip::tooltip) of `text`: empty, none
/// opens. Its bubble is at most `max_width` wide, past which the text
/// wraps; none is `S60`, scaled with the density. It takes `base`'s hover callback
/// and its mouse-down capture, so `base` must have neither.
pub(crate) fn tipped(
    base: Container,
    anchor: WidgetRef,
    text: Signal<String>,
    max_width: Signal<Option<f32>>,
) -> Container {
    let surface = use_context::<SurfaceHandle>().map(|surface| surface.id());
    // The popup's tree is its own: it takes this one's look along.
    let carried = carried();
    // A popup's handle isn't comparable, so it can't sit in a signal.
    let open: Rc<Cell<Option<PopupHandle>>> = Rc::default();
    let pending = create_signal(None::<TimerHandle>);
    let cancel = move || {
        if let Some(timer) = pending.get_untracked() {
            timer.cancel();
            pending.set(None);
        }
    };

    let show = {
        let open = open.clone();
        move || {
            let Some(surface) = surface else { return };
            if open.get().is_some() || text.with_untracked(String::is_empty) {
                return;
            }
            let popup = spawn_popup(
                surface,
                // Sized to the bubble, and again as its text changes.
                PopupConfig::new()
                    .anchor_rect(anchor.rect().get_untracked())
                    .anchor(PopupAnchor::Bottom)
                    .gravity(PopupGravity::Bottom)
                    .offset(0, space::S1.px().round() as i32),
                move || {
                    carried();
                    shown(bubble(text, max_width))
                },
            );
            open.set(Some(popup));
        }
    };
    // Gone, and whatever was about to open with it; whether one showed.
    let close = {
        let open = open.clone();
        move || {
            cancel();
            open.take().map(|popup| popup.close()).is_some()
        }
    };
    // Gone as the pointer leaves: the next one opens at once for a moment.
    // Put away by a press, it doesn't: a menu the press opened would have a
    // neighbour's tooltip pop up beside it.
    let hide = {
        let close = close.clone();
        move || {
            if close() {
                closed();
            }
        }
    };
    on_cleanup(hide.clone());
    // A text emptied while it shows takes it away. One still to open is
    // left to `show`, which looks again: an empty text for a moment, as a
    // marquee's while it is laid out, doesn't cancel it.
    let empty = create_memo(move || text.with(String::is_empty));
    create_effect({
        let open = open.clone();
        move || {
            if empty.get()
                && let Some(popup) = open.take()
            {
                popup.close();
            }
        }
    });

    let enter = move || {
        cancel();
        let warm = COOLING
            .get()
            .get_untracked()
            .is_some_and(TimerHandle::is_pending);
        if warm {
            show();
        } else {
            let delay = Duration::from_millis(motion::TOOLTIP_DELAY_MS);
            pending.set(Some(set_timeout(delay, show.clone())));
        }
    };
    // A press puts it away without taking the press, which goes on to the
    // anchor; the menu it opens, as a bar's icon often does, isn't covered.
    // It shows again only once the pointer has left and come back.
    let pressed = move |_: f32, _: f32, _: MouseButton| {
        close();
        EventResponse::Ignored
    };
    base.on_hover(move |inside| if inside { enter() } else { hide() })
        .on_mouse_down_capture(pressed)
}

/// `text` while `cut`, and nothing, which opens none, while it isn't: the
/// tooltip of a text cut short, which shows it whole.
pub(crate) fn whole_while(
    cut: impl Fn() -> bool + 'static,
    text: Signal<String>,
) -> Signal<String> {
    create_derived(move || if cut() { text.get() } else { String::new() })
}

/// How wide a bubble grows before its text wraps, unless its tooltip says:
/// about forty characters of its type, near Material's 200 dp and GTK's
/// fifty characters, and grown or shrunk with the density.
fn default_max_width() -> f32 {
    space::scaled(space::S60.px())
}

/// The text in the inverted bubble, wrapping past `max_width`.
fn bubble(text: Signal<String>, max_width: Signal<Option<f32>>) -> Container {
    let t = look();
    container()
        .width(move || at_most(max_width.get().unwrap_or_else(default_max_width)))
        .padding([space::S1.px(), space::S2.px()])
        .corners(radius::SMALL.px())
        .background(t.eased(|c| c.text))
        .child(
            typed(text, LABEL_SMALL)
                // Opaque, as a see-through material's island isn't.
                .color(t.eased(|c| c.island.with_alpha(1.0)))
                .wrap(true),
        )
}

/// The bubble fading in as its popup opens, unless motion is none.
fn shown(bubble: Container) -> Container {
    if !motion::colors_ease() {
        return bubble;
    }
    container()
        .child(bubble)
        .opacity(1.0.transition(motion::hover()).entering_from(0.0))
}

/// A tooltip closed: the next opens at once for a moment.
fn closed() {
    let cooling = COOLING.get();
    if let Some(timer) = cooling.get_untracked() {
        timer.cancel();
    }
    let delay = Duration::from_millis(motion::TOOLTIP_SKIP_MS);
    cooling.set(Some(set_timeout(delay, move || cooling.set(None))));
}
