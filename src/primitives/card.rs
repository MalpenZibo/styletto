//! The plain card.

use guido::prelude::*;

use crate::foundations::tokens::{radius, size};
use crate::ui::look;

/// A surface that sets a part of a panel apart: padded, rounded and filled,
/// the fill easing into a new palette. The app gives it its size, its layout
/// and its children; setting the padding, the corners or the fill again
/// replaces the card's own, as `stat_card` does with its fill.
pub fn card() -> Container {
    container()
        .padding(size::S3.px())
        .corners(radius::MEDIUM.corners())
        .background(look().eased(|c| c.surface))
}
