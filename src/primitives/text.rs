//! Text in the theme's colours, set in the type scale.

use std::time::Duration;

use guido::prelude::*;

use crate::foundations::motion;
use crate::foundations::typography::{
    LABEL_MEDIUM, LABEL_SMALL, MICRO_XSMALL, TITLE_SMALL, Type, Typeset,
};
use crate::primitives::tooltip::{tipped, whole_while};
use crate::ui::look;

/// `content` set in `kind`, in its case.
pub fn typed<M>(content: impl IntoSignal<String, M>, kind: Type) -> Text {
    let content = content.into_signal();
    text(move || content.with(|content| kind.cased(content))).typeset(kind)
}

pub fn label<M>(content: impl IntoSignal<String, M>) -> Text {
    typed(content, LABEL_MEDIUM)
        .color(look().eased(|c| c.text))
        .nowrap()
}

/// The text `line` makes of `content`, with a tooltip that shows `content`
/// whole while the text is cut short: by its limit on lines, or at its box
/// with an ellipsis ([`Text::cut`]). One that fits shows none.
pub fn whole_on_cut(
    content: Signal<String>,
    line: impl FnOnce(Signal<String>) -> Text,
) -> Container {
    let line = line(content);
    let cut = line.cut();
    let anchor = create_widget_ref();
    tipped(
        container().widget_ref(anchor).child(line),
        anchor,
        whole_while(move || cut.get(), content),
        None.into_signal(),
    )
}

pub fn caption<M>(content: impl IntoSignal<String, M>) -> Text {
    typed(content, LABEL_SMALL)
        .color(look().eased(|c| c.sub))
        .nowrap()
}

pub fn heading<M>(content: impl IntoSignal<String, M>) -> Text {
    typed(content, TITLE_SMALL.em())
        .color(look().eased(|c| c.text))
        .nowrap()
}

/// A small uppercase label over a group.
pub fn overline<M>(content: impl IntoSignal<String, M>) -> Text {
    typed(content, MICRO_XSMALL.em()).color(look().eased(|c| c.sub))
}

/// A number that keeps its width while its digits change.
pub fn figure<M>(content: impl IntoSignal<String, M>) -> Text {
    typed(content, LABEL_MEDIUM.tabular())
        .color(look().eased(|c| c.text))
        .nowrap()
}

/// A text field's text in the palette's colours: `text`, `sub` for the
/// placeholder, `accent.text` for the cursor and `selection`, each easing
/// into a new palette. For a `text_input` or a `password_input`:
/// `text_input(typed).palette_colors()`.
pub trait PaletteColors {
    fn palette_colors(self) -> Self;
}

/// One impl per kind of field: Guido's `TextInput` is generic over what it
/// holds, and that is sealed.
macro_rules! palette_colors {
    ($($input:ty),*) => {$(
        impl PaletteColors for $input {
            fn palette_colors(self) -> Self {
                let t = look();
                self.color(t.eased(|c| c.text))
                    .placeholder_color(t.eased(|c| c.sub))
                    .cursor_color(t.eased(|c| c.accent.text))
                    .selection_color(t.eased(|c| c.selection))
            }
        }
    )*};
}

palette_colors!(TextInput, PasswordInput);

/// A figure beside its icon (a level's) or set apart (a slider's): set in
/// `kind`, its digits tabular, its box trimmed to the capitals, in `ink`.
/// In a line of icons and labels `kind` keeps its regular weight, which
/// matches the icons' stroke; a readout set apart passes it `em`.
pub(crate) fn figure_text<M>(
    content: impl IntoSignal<String, M>,
    kind: Type,
    ink: impl Fn() -> Color + 'static,
) -> Text {
    text(content)
        .typeset(kind.tabular())
        .text_box(TextEdge::Cap, TextEdge::Alphabetic)
        .color(motion::eased_color(ink))
        .nowrap()
}

/// A line of text that, when it doesn't fit, slides to show its end and
/// back, three times, as Android's quick-settings labels do.
///
/// `content` is the text, which `set` sets and colours; it is made twice, a
/// copy cut with an ellipsis that rests and one at its whole width that
/// slides. A text that fits shows whole and never moves. One that doesn't
/// rests cut, and slides [`MARQUEE_LAPS`](motion::MARQUEE_LAPS) times a
/// moment after it first shows or its width changes, and again each time
/// `replay` counts up while it rests, as a tile's does when the pointer
/// comes over it (`0` where nothing plays it again). Under reduced motion it
/// never slides and stays cut, and a [`tooltip`](crate::components::tooltip::tooltip)
/// shows it whole when the pointer rests on it.
pub fn marquee<M1, M2>(
    content: impl IntoSignal<String, M1>,
    set: impl Fn(Text) -> Text + 'static,
    replay: impl IntoSignal<u32, M2>,
) -> Container {
    let content = content.into_signal();
    let line = move || set(text(content));
    let replay = replay.into_signal();
    let bounds = create_widget_ref();
    let whole = create_widget_ref();
    // How far its end lies past the box, in whole pixels rounded up, so
    // that a layout settling a fraction of a pixel off doesn't start it
    // again while the slide still reaches the end: nothing for a text that
    // fits. Laid out, without transforms, so that a press scaling the tile,
    // or the slide itself, doesn't start it again either.
    let over = create_memo(move || {
        (whole.layout_rect().get().width - bounds.layout_rect().get().width - 0.01)
            .ceil()
            .max(0.0)
    })
    .into_signal();
    // The time a slide takes, one way.
    let travel = move || Duration::from_secs_f32(over.get_untracked() / motion::MARQUEE_SPEED);
    let laps = Laps {
        run: create_signal(0),
        playing: create_signal(false),
        sliding: create_signal(false),
        out: create_signal(false),
    };
    // The laps' timers belong to the marquee, not to the effect that starts
    // them, so a new count doesn't cut them short; a run's number tells the
    // ones a newer run replaced.
    let owner = current_owner();
    let play = move || {
        laps.rest();
        if over.get_untracked() <= 0.0 || !motion::moves() {
            return;
        }
        let start = move || laps.start(travel());
        match owner {
            Some(owner) => owner.run(start),
            None => start(),
        }
    };
    // A new width starts again from rest, and slides if it is cut.
    create_effect(move || {
        over.get();
        play();
    });
    create_effect(move || {
        if replay.get() > 0 && !laps.playing.get_untracked() {
            play();
        }
    });
    // Where it can't slide, a tooltip shows it whole, while it is cut. A
    // change of motion builds the tree again.
    let tip = (!motion::moves()).then(|| whole_while(move || over.get() > 0.0, content));
    let root = container()
        .width(fill())
        .widget_ref(bounds)
        .overflow(Overflow::Hidden)
        .layout(ZStack::new())
        .child(
            container()
                .width(fill())
                .opacity(move || if laps.sliding.get() { 0.0 } else { 1.0 })
                .child(line().nowrap().overflow(TextOverflow::Ellipsis)),
        )
        .child(
            container()
                .width(natural())
                .widget_ref(whole)
                .opacity(move || if laps.sliding.get() { 1.0 } else { 0.0 })
                .translate(
                    (move || Translate::new(if laps.out.get() { -over.get() } else { 0.0 }, 0.0))
                        // Back to its start at once when it comes to rest,
                        // hidden, so a new run starts there.
                        .transition(move |_| {
                            let ms = if laps.sliding.get_untracked() {
                                travel().as_secs_f32() * 1000.0
                            } else {
                                0.0
                            };
                            Transition::new(ms, TimingFunction::EaseInOut)
                        }),
                )
                .child(line().nowrap()),
        );
    match tip {
        Some(tip) => tipped(root, bounds, tip, None.into_signal()),
        None => root,
    }
}

/// Where a [`marquee`] stands.
#[derive(Clone, Copy)]
struct Laps {
    /// Each run's number, so that the timers of a run cut short do nothing.
    run: RwSignal<u32>,
    /// From a run's start to its end, its first pause included.
    playing: RwSignal<bool>,
    /// The sliding copy showing in place of the cut one, from a run's first
    /// slide to its end.
    sliding: RwSignal<bool>,
    /// Slid to its end.
    out: RwSignal<bool>,
}

impl Laps {
    /// Back at rest, cut, whatever run was playing.
    fn rest(self) {
        self.run.update(|run| *run += 1);
        self.playing.set(false);
        self.sliding.set(false);
        self.out.set(false);
    }

    /// A run of laps, each sliding to the end in `travel`: a pause, the slide
    /// out, a pause at the end, the slide back. After the last it rests cut.
    fn start(self, travel: Duration) {
        let run = self.run.get_untracked();
        self.playing.set(true);
        let pause = Duration::from_millis(motion::MARQUEE_PAUSE_MS);
        let lap = 2 * (pause + travel);
        for n in 0..motion::MARQUEE_LAPS {
            let from = lap * n;
            self.at(run, from + pause, move || {
                self.sliding.set(true);
                self.out.set(true);
            });
            self.at(run, from + 2 * pause + travel, move || self.out.set(false));
        }
        self.at(run, lap * motion::MARQUEE_LAPS, move || self.rest());
    }

    /// `f` after `delay`, unless a newer run than `run` has started; at rest
    /// instead if motion was reduced meanwhile.
    fn at(self, run: u32, delay: Duration, f: impl FnOnce() + 'static) {
        set_timeout(delay, move || {
            if self.run.get_untracked() != run {
                return;
            }
            if motion::moves() {
                f();
            } else {
                self.rest();
            }
        });
    }
}
