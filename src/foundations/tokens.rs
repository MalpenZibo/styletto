//! The scales every component is built from. [`px`](Space::px) reads a
//! step in the current [`Ui`](crate::ui::Ui), shifted for density or shape.
//! The rest are fixed.

use guido::prelude::Corners;

use crate::foundations::typography::{
    DISPLAY_SMALL, LABEL_LARGE, LABEL_SMALL, LABEL_XSMALL, TITLE_LARGE, TITLE_MEDIUM, Type,
};
use crate::ui::with_ui;

/// Moves `index` by `shift` along a scale `len` long, never past its ends.
fn step(index: u8, shift: i8, low: u8, len: usize) -> usize {
    (index as i16 + shift as i16).clamp(low as i16, len as i16 - 1) as usize
}

/// A step of space or length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space(u8);

const SPACE: [f32; 16] = [
    0.0, 2.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 40.0, 60.0, 80.0, 120.0, 160.0, 240.0, 320.0, 400.0,
];

impl Space {
    /// The length, shifted for density up to [`size::S8`]; larger steps are
    /// layout lengths and stay. `S0` never shifts and no gap closes.
    pub fn px(self) -> f32 {
        if self.0 == 0 || self.0 > size::S8.0 {
            return self.base();
        }
        SPACE[step(self.0, with_ui(|u| u.density.shift()), 1, SPACE.len())]
    }

    /// The unshifted length, for values shifted already.
    pub(crate) fn base(self) -> f32 {
        SPACE[self.0 as usize]
    }
}

/// Space and length on a 4 px grid, plus a 2 px half step. Up to `S8` it
/// shifts with density; past it, it is a fixed layout length.
pub mod size {
    use super::Space;

    pub const S0: Space = Space(0);
    pub const S0_5: Space = Space(1);
    pub const S1: Space = Space(2);
    pub const S2: Space = Space(3);
    pub const S3: Space = Space(4);
    pub const S4: Space = Space(5);
    pub const S6: Space = Space(6);
    pub const S8: Space = Space(7);
    pub const S10: Space = Space(8);
    pub const S15: Space = Space(9);
    pub const S20: Space = Space(10);
    pub const S30: Space = Space(11);
    pub const S40: Space = Space(12);
    pub const S60: Space = Space(13);
    pub const S80: Space = Space(14);
    pub const S100: Space = Space(15);

    /// A length the app chose for its layout, such as a panel's width or a
    /// list's height before it scrolls, grown or shrunk with the density
    /// ([`Density::scale`](crate::ui::Density::scale)) as what it holds is.
    /// `scaled(392.0)` is 343 compact, 392 by default and 490 comfortable.
    pub fn scaled(length: f32) -> f32 {
        length * crate::ui::with_ui(|u| u.density.scale())
    }
}

/// A step of corner radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Radius(u8);

const RADIUS: [f32; 6] = [0.0, 4.0, 8.0, 16.0, 32.0, 64.0];

impl Radius {
    /// The radius, shifted for the shape.
    pub fn px(self) -> f32 {
        RADIUS[step(self.0, with_ui(|u| u.shape.shift()), 0, RADIUS.len())]
    }

    /// A box's corners at this radius.
    pub fn corners(self) -> Corners {
        radius::shape(self.px())
    }
}

/// Corner radii, doubling at each step. Boxes are squircles; pills and
/// circles are round, whatever the shape; a strip's corners follow it
/// ([`strip`](radius::strip)). A box around another gets its radius from
/// [`around`](radius::around), so the curves stay concentric.
pub mod radius {
    use guido::prelude::Corners;
    use guido::widgets::CornerRadii;

    use super::Radius;

    /// Squircle corners at any radius, such as one from [`around`].
    pub fn shape(radii: impl Into<CornerRadii>) -> Corners {
        Corners::squircle(radii)
    }

    /// Round ends for a pill or circle `height` tall, whatever the shape.
    pub fn pill(height: f32) -> Corners {
        Corners::rounded(height / 2.0)
    }

    /// The corners of a strip `height` tall, as an island at rest or a
    /// bar's group: they follow the shape, a box's at [`MEDIUM`] until
    /// twice that reaches the height, then round ends. So a box in square
    /// (8, above 16 px), a rounded box in soft (16, above 32 px, so a
    /// compact bar's 28 px strip is a pill), a pill in round.
    pub fn strip(height: f32) -> Corners {
        let box_radius = MEDIUM.px();
        if 2.0 * box_radius >= height {
            pill(height)
        } else {
            shape(box_radius)
        }
    }

    /// The radius of a box holding one of radius `inner`, `padding` in.
    pub fn around(inner: f32, padding: f32) -> f32 {
        inner + padding
    }

    /// The radius of a box held `padding` inside one of radius `outer`.
    pub fn within(outer: f32, padding: f32) -> f32 {
        (outer - padding).max(0.0)
    }

    pub const NONE: Radius = Radius(0);
    pub const XSMALL: Radius = Radius(1);
    pub const SMALL: Radius = Radius(2);
    pub const MEDIUM: Radius = Radius(3);
    pub const LARGE: Radius = Radius(4);
    pub const XLARGE: Radius = Radius(5);
}

/// A step of the box an icon is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconSize(u8);

const ICON: [f32; 5] = [12.0, 16.0, 20.0, 24.0, 32.0];

impl IconSize {
    pub fn px(self) -> f32 {
        ICON[self.drawn()]
    }

    /// The stroke of a ring or spinner in this box.
    pub fn stroke(self) -> f32 {
        self.drawn_step().base_stroke()
    }

    fn drawn(self) -> usize {
        step(self.0, with_ui(|u| u.density.shift()), 0, ICON.len())
    }

    /// The step after the density shift, to read its `base` values.
    pub(crate) fn drawn_step(self) -> IconSize {
        IconSize(self.drawn() as u8)
    }

    pub(crate) fn base(self) -> f32 {
        ICON[self.0 as usize]
    }

    /// [`stroke`](Self::stroke) of the step itself, not shifted for density.
    pub(crate) fn base_stroke(self) -> f32 {
        if self.0 < 3 {
            stroke::BOLD
        } else {
            stroke::HEAVY
        }
    }
}

/// The box an icon is drawn in.
pub mod icon {
    use super::IconSize;

    pub const XSMALL: IconSize = IconSize(0);
    pub const SMALL: IconSize = IconSize(1);
    pub const MEDIUM: IconSize = IconSize(2);
    pub const LARGE: IconSize = IconSize(3);
    pub const XLARGE: IconSize = IconSize(4);
}

/// A step of a square tile showing a picture: an app icon, a cover, an
/// initial. Corners, inner icon and letter follow from the step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileSize(u8);

const TILE: [f32; 6] = [16.0, 24.0, 32.0, 40.0, 48.0, 64.0];

impl TileSize {
    pub fn px(self) -> f32 {
        TILE[self.drawn()]
    }

    pub fn radius(self) -> Radius {
        match self.drawn() {
            0 => radius::XSMALL,
            1 | 2 => radius::SMALL,
            _ => radius::MEDIUM,
        }
    }

    /// The icon drawn on it, about half its side.
    pub fn icon(self) -> f32 {
        let step = match self.drawn() {
            0 | 1 => icon::XSMALL,
            2 => icon::SMALL,
            3 => icon::MEDIUM,
            4 => icon::LARGE,
            _ => icon::XLARGE,
        };
        step.base()
    }

    /// The initial's letter, already shifted for density.
    pub fn letter(self) -> Type {
        match self.drawn() {
            0 => LABEL_XSMALL,
            1 => LABEL_SMALL,
            2 => LABEL_LARGE,
            3 => TITLE_MEDIUM,
            4 => TITLE_LARGE,
            _ => DISPLAY_SMALL,
        }
        .em()
        .fixed()
    }

    fn drawn(self) -> usize {
        step(self.0, with_ui(|u| u.density.shift()), 0, TILE.len())
    }
}

/// A square tile showing a picture.
pub mod tile {
    use super::TileSize;

    pub const XSMALL: TileSize = TileSize(0);
    pub const SMALL: TileSize = TileSize(1);
    pub const MEDIUM: TileSize = TileSize(2);
    pub const LARGE: TileSize = TileSize(3);
    pub const XLARGE: TileSize = TileSize(4);
    pub const XXLARGE: TileSize = TileSize(5);
}

/// Lines drawn around or between things.
pub mod stroke {
    /// A separator, a border.
    pub const HAIRLINE: f32 = 1.0;
    /// The ring inside a field or a pill.
    pub const RING: f32 = 1.5;
    /// A mark meant to be seen: a dot's ring, the urgent bar.
    pub const BOLD: f32 = 2.0;
    /// A ring or a spinner in a large icon box; a level's bar beside its
    /// icon.
    pub const HEAVY: f32 = 3.0;
}

/// The alpha of a whole control or of a stroke, or the share of a colour's
/// alpha it is drawn with. A hue's wash over the island is a [`tint`] step
/// instead.
pub mod opacity {
    /// A disabled control.
    pub const DISABLED: f32 = 0.4;
    /// A field's ring in the accent, softened so it frames what is typed.
    pub const RING: f32 = 0.7;
    /// The edge below a folded group of notifications, for the ones stacked
    /// behind: a share of `surface`'s alpha.
    pub const STACKED: f32 = 0.6;
    /// The island's halo around a state worth seeing: a share of the glow's
    /// alpha.
    pub const HALO: f32 = 0.5;
    /// The most of the accent's fill a field's selection takes: each
    /// palette takes as much of it as keeps its text at 3:1 on the
    /// selection, on every material
    /// ([`Palette::selection`](crate::theme::palette::Palette::selection)).
    pub const SELECTION: f32 = 0.4;
    /// The least of it a selection takes, where not even that keeps the
    /// text at 3:1 (an accent the app sets near its text's colour): a
    /// selection that is faint beats one that doesn't show. Below it, the
    /// band over a field is hard to tell from the field; every preset keeps
    /// 3:1 at 0.26 or more.
    pub const SELECTION_MIN: f32 = 0.2;
    /// The part of a level's icon its value hasn't reached: the outer arcs a
    /// Wi-Fi signal's icon lacks, drawn faint in its own glyph.
    pub const UNREACHED: f32 = 0.25;
}

/// How far a glow spreads around what it lights.
pub mod glow {
    use guido::prelude::{Color, Shadow};

    use super::tint;

    pub const SMALL: f32 = 4.0;
    pub const MEDIUM: f32 = 8.0;
    /// The island's halo around a state worth seeing.
    pub const LARGE: f32 = 16.0;

    /// A glow `spread` wide around what lights up in a hue: its fill at
    /// [`tint::MEDIUM`], nothing when there is none. A tag's and a card's.
    pub(crate) fn halo(fill: Option<Color>, spread: f32) -> Shadow {
        let color = fill.map_or(Color::TRANSPARENT, |fill| fill.with_alpha(tint::MEDIUM));
        Shadow::new((0.0, 0.0), spread, 0.0, color)
    }
}

/// How strongly a hue tints what it fills or lights: the alpha its fill is
/// laid over the island with. What sits on a tint is drawn in the hue as
/// text.
pub mod tint {
    /// A card's wash while it warns or does well: faint, as a card is large.
    pub const SUBTLE: f32 = 0.12;
    /// A card's wash while it alerts, and a glow around a mark or a card.
    pub const MEDIUM: f32 = 0.15;
    /// Behind a small mark's ink: a tag, an alert's tile.
    pub const STRONG: f32 = 0.2;
}

/// How far a fill's colour moves to light it up: toward white
/// (`Color::lighter`), or toward opaque if it is translucent; a sheen moves
/// it both ways.
pub mod lift {
    /// An opaque fill under the pointer.
    pub const HOVER: f32 = 0.12;
    /// The alpha a translucent fill gains under the pointer, in place of
    /// [`HOVER`].
    pub const HOVER_ALPHA: f32 = 0.06;
    /// An app icon's tile: its colour this much lighter at one corner, as
    /// much darker (`Color::darker`) at the other.
    pub const SHEEN: f32 = 0.15;
}

/// The alpha of the black ([`palette::SHADE`](crate::theme::palette::SHADE))
/// laid over a fill to sink a box into it: the box behind an active quick
/// tile's icon.
pub mod shade {
    /// At rest.
    pub const REST: f32 = 0.13;
    /// Under the pointer.
    pub const HOVER: f32 = 0.2;
}

/// What the island casts, the same in every density: a black shadow below
/// it and, around a state worth seeing, a ring ([`stroke::HAIRLINE`]) and a
/// halo ([`glow::LARGE`], at [`opacity::HALO`]) in that state's glow.
pub mod shadow {
    /// How far below the island the shadow falls.
    pub const DROP: f32 = 4.0;
    /// How far the shadow blurs.
    pub const BLUR: f32 = 12.0;
    /// The alpha of its black
    /// ([`palette::SHADE`](crate::theme::palette::SHADE)).
    pub const ALPHA: f32 = 0.3;
    /// How far inside the island's edge the halo starts.
    pub const HALO_INSET: f32 = 4.0;
}

/// A scrollbar's measures. It shows where a list is rather than taking room
/// in it, so they stay the same in every density.
pub mod scrollbar {
    /// Its width at rest.
    pub const WIDTH: f32 = 4.0;
    /// Its width under the pointer.
    pub const HOVER_WIDTH: f32 = 8.0;
    /// The gap between it and the list's edge.
    pub const MARGIN: f32 = 2.0;
    /// How short the handle may get, so it stays grabbable.
    pub const MIN_HANDLE: f32 = 24.0;
}

/// A page indicator's dots. It shows where a flow stands rather than taking
/// room in it, and a dot that shrank with the density, as space does, would
/// all but vanish in compact (4 px), so they stay the same in every
/// density, as Material's page indicator and Apple's page control do.
pub mod indicator {
    /// A dot, and the gap between two; also the least a badge's dot
    /// (`badge::dot`) shrinks to.
    pub const DOT: f32 = 8.0;
    /// The current page's dot, stretched into a short pill.
    pub const CURRENT: f32 = 24.0;
}

#[cfg(test)]
mod tests {
    use guido::reactive::__internal::with_owner;

    use super::radius;
    use crate::ui::{Shape, Ui, provide_ui};

    #[test]
    fn a_strip_follows_the_shape_until_its_ends_meet() {
        // A box's corners at MEDIUM (8, 16, 32), round ends once twice that
        // reaches the height.
        for (shape, height, want) in [
            (Shape::Square, 36.0, radius::shape(8.0)),
            (Shape::Soft, 36.0, radius::shape(16.0)),
            (Shape::Round, 36.0, radius::pill(36.0)),
            (Shape::Soft, 28.0, radius::pill(28.0)),
            (Shape::Square, 16.0, radius::pill(16.0)),
        ] {
            let (strip, _scope) = with_owner(|| {
                provide_ui(Ui::default().with_shape(shape));
                radius::strip(height)
            });
            assert_eq!(strip, want, "{shape:?} at {height}");
        }
    }
}
