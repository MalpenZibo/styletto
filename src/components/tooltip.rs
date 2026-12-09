//! Tooltips: a short text that shows what something says in full when the
//! pointer rests on it.

use guido::prelude::*;

#[cfg(doc)]
use crate::foundations::motion;
use crate::primitives::tooltip::tipped;

/// Its children with `text` in a small bubble under them, after the pointer
/// rests on them for [`motion::TOOLTIP_DELAY_MS`], or at once where another
/// tooltip closed in the last [`motion::TOOLTIP_SKIP_MS`]. It goes when the
/// pointer leaves or presses any button, and doesn't come back until
/// the pointer has left; the press still reaches the anchor.
///
/// The bubble opens on a popup of its own, so it reaches past the surface
/// its anchor is on, as a bar; below its anchor, or above where the screen
/// ends. It is inverted, the text's colour as its fill, so it reads apart
/// from whatever it is over. An empty text shows none.
///
/// A long text wraps: the bubble grows to `max_width` and no wider, as
/// Material's plain tooltip and most web libraries' do.
///
/// Give it one child, the anchor: a second one would sit over it. It is as
/// big as its anchor, not as its parent: an anchor that fills its parent
/// takes the tooltip's size instead.
#[component]
pub fn tooltip(
    #[prop(required)] text: String,
    /// The widest the bubble grows before its text wraps; none is `S60`,
    /// scaled with the density.
    max_width: Option<f32>,
    #[prop(children)] children: (),
) -> impl Widget {
    let anchor = create_widget_ref();
    tipped(
        container()
            .widget_ref(anchor)
            .layout(ZStack::new())
            .children(children),
        anchor,
        text,
        max_width,
    )
}
