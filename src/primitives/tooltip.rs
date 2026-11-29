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

/// `base`, a stack that `anchor` measures, with a
/// [`tooltip`](crate::components::tooltip::tooltip) of `text`: empty, none
/// opens. It takes `base`'s hover callback, so `base` must have none.
pub(crate) fn tipped(base: Container, anchor: WidgetRef, text: Signal<String>) -> Container {
    // The bubble, unseen and clipped to nothing, laid out at its natural
    // width: the popup's width, which it needs as it opens.
    let measured = create_widget_ref();
    // In whole pixels, so a layout settling a fraction off changes nothing.
    let width =
        create_memo(move || measured.layout_rect().get().width.ceil().max(1.0)).into_signal();
    let surface = use_context::<SurfaceHandle>().map(|surface| surface.id());
    // The popup's tree is its own: it takes this one's look along.
    let carried = carried();
    // A popup's handle isn't comparable, so it can't sit in a signal.
    let open: Rc<Cell<Option<PopupHandle>>> = Rc::default();
    let pending = create_signal(None::<TimerHandle>);
    let inside = create_signal(false);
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
                PopupConfig::new(width.get_untracked() as u32)
                    .anchor_rect(anchor.rect().get_untracked())
                    .anchor(PopupAnchor::Bottom)
                    .gravity(PopupGravity::Bottom)
                    .offset(0, space::S1.px().round() as i32),
                move || {
                    carried();
                    shown(bubble(text))
                },
            );
            open.set(Some(popup));
        }
    };
    // Gone, and whatever was about to open with it.
    let hide = {
        let open = open.clone();
        move || {
            cancel();
            if let Some(popup) = open.take() {
                popup.close();
                closed();
            }
        }
    };
    on_cleanup(hide.clone());
    // A text of another width while it shows: the popup, sized as it
    // opened, opens again at the new one, or goes where the text is empty.
    create_effect({
        let show = show.clone();
        move || {
            width.get();
            if let Some(popup) = open.take() {
                popup.close();
                if inside.get_untracked() {
                    show();
                }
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
    base.on_hover(move |now| {
        inside.set(now);
        if now { enter() } else { hide() }
    })
    .child(
        container()
            .width(0.0)
            .height(0.0)
            .overflow(Overflow::Hidden)
            .child(
                container()
                    .width(natural())
                    .widget_ref(measured)
                    .child(bubble(text)),
            ),
    )
}

/// The text in the inverted bubble.
fn bubble(text: Signal<String>) -> Container {
    let t = look();
    container()
        .padding([space::S1.px(), space::S2.px()])
        .corners(radius::SMALL.px())
        .background(t.eased(|c| c.text))
        .child(
            typed(text, LABEL_SMALL)
                // Opaque, as a see-through material's island isn't.
                .color(t.eased(|c| c.island.with_alpha(1.0)))
                .nowrap(),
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
