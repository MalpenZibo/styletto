//! The mechanism of a tooltip: a bubble on a popup of its own, opened by a
//! pointer resting on what it is added to.

use std::cell::{Cell, RefCell};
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

/// A tooltip whose anchor the pointer is on.
struct Hovered {
    id: u64,
    text: Signal<String>,
    /// Starts it again, as the pointer coming onto its anchor does.
    enter: Rc<dyn Fn()>,
    /// Puts its bubble away, and whatever was about to open.
    close: Rc<dyn Fn() -> bool>,
}

thread_local! {
    /// The tooltips the pointer is on, outermost first: more than one where
    /// one holds another, as an app's tooltip on a row whose cut title has
    /// its own. Guido tells the outermost of them first that the pointer
    /// came, so the order they come in is the order they nest in, as long
    /// as an inner anchor stays inside the one around it, which a cut text
    /// does: one sticking out could be reached first.
    static HOVERED: RefCell<Vec<Hovered>> = const { RefCell::new(Vec::new()) };
    static NEXT_ID: Cell<u64> = const { Cell::new(0) };
}

/// Whether a tooltip held inside `id`'s has something to say: then that one
/// shows, not this, so one bubble opens and it is the nearest.
fn outranked(id: u64) -> bool {
    HOVERED.with_borrow(|hovered| {
        hovered
            .iter()
            .skip_while(|h| h.id != id)
            .skip(1)
            .any(|h| !h.text.with_untracked(String::is_empty))
    })
}

/// `base` with a tooltip of `text`, as [`tipped`], anchored to `base`: by a
/// ref that only names it, so no frame keeps where it is and the popup
/// asks when it opens.
pub(crate) fn anchored(
    base: Container,
    text: Signal<String>,
    max_width: Signal<Option<f32>>,
) -> Container {
    let anchor = create_untracked_widget_ref();
    tipped(base.widget_ref(anchor), anchor, text, max_width)
}

/// What the others the pointer is on do, outside the borrow, as it may
/// reach back here.
fn others<T>(id: u64, each: impl Fn(&Hovered) -> T) -> Vec<T> {
    HOVERED.with_borrow(|hovered| hovered.iter().filter(|h| h.id != id).map(each).collect())
}

/// `base`, which `anchor` names, with a
/// [`tooltip`](crate::components::tooltip::tooltip) of `text`: empty, none
/// opens. Its bubble is at most `max_width` wide, past which the text
/// wraps; none is `S60`, scaled with the density. Of tooltips one inside
/// another, the innermost with something to say opens, and only it. It
/// takes `base`'s hover callback and its mouse-down capture, so `base` must
/// have neither.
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
    let pending: Rc<Cell<Option<TimerHandle>>> = Rc::default();
    let id = NEXT_ID.with(|next| next.replace(next.get() + 1));
    let cancel = {
        let pending = pending.clone();
        move || {
            if let Some(timer) = pending.take() {
                timer.cancel();
            }
        }
    };

    let show = {
        let open = open.clone();
        move || {
            let Some(surface) = surface else { return };
            if open.get().is_some() || text.with_untracked(String::is_empty) || outranked(id) {
                return;
            }
            // One that held it gives way, as this is nearer.
            for close in others(id, |h| h.close.clone()) {
                close();
            }
            let popup = spawn_popup(
                surface,
                // Sized to the bubble, and again as its text changes.
                PopupConfig::new()
                    .anchor_widget(anchor)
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
        let (open, cancel) = (open.clone(), cancel.clone());
        move || {
            cancel();
            open.take().map(|popup| popup.close()).is_some()
        }
    };
    // Gone as the pointer leaves: the next one opens at once for a moment.
    // Put away by a press, it doesn't: a menu the press opened would have a
    // neighbour's tooltip pop up beside it.
    // One it held back, still under the pointer, gets its turn.
    let hide = {
        let close = close.clone();
        move || {
            let was_on = HOVERED.with_borrow_mut(|hovered| {
                let before = hovered.len();
                hovered.retain(|h| h.id != id);
                hovered.len() < before
            });
            if close() {
                closed();
            }
            // Only for a pointer that was on it: one torn down elsewhere, as
            // a list building its rows again, leaves the others' wait alone.
            if was_on {
                for enter in others(id, |h| h.enter.clone()) {
                    enter();
                }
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

    let start = {
        let cancel = cancel.clone();
        move || {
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
        }
    };
    let enter = {
        let (start, close) = (start.clone(), close.clone());
        move || {
            HOVERED.with_borrow_mut(|hovered| {
                if hovered.iter().all(|h| h.id != id) {
                    hovered.push(Hovered {
                        id,
                        text,
                        enter: Rc::new(start.clone()),
                        close: Rc::new(close.clone()),
                    });
                }
            });
            start();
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
    // A memo: the tooltip reads it often, and it changes only as the cut
    // or the text does.
    create_memo(move || if cut() { text.get() } else { String::new() }).into_signal()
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
