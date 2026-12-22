<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/wordmark-dark.svg">
    <img alt="styletto" src="assets/wordmark-light.svg" height="140">
  </picture>
</p>

# styletto

A design system for [Guido](https://github.com/MalpenZibo/guido): tokens,
themes and components. Every piece of it is on show in the
[storybook](storybook).

## Principles

- Every length, corner, icon and type size is a step on a scale, and every
  colour a name in the palette. Components hold no numbers of their own.
- What a surface chose (palette, density, shape, fonts, material, motion)
  is its `Ui`, declared once and read where the tree is built.
- A word a component shows is asked for by its key, in the app's language,
  and is English where the app has none.
- Components are `#[component]`s: closed, set through their props, slots
  and callbacks. A callback can follow the app's state, given as a closure
  that returns an `Option<Callback>`, and what it shows (a back button, a
  row's chevron) comes and goes with it. Primitives stay plain functions
  returning a container, so an app can add to them: `icon`, the text
  styles, `centered_row`, `card`, `pressable`, `island`.

## Layout

| Module | Holds |
|---|---|
| `foundations` | `tokens`, `typography`, `control`, `motion`, `icons`: the scales, the motion and the icons |
| `theme` | `palette`, `presets`, `material`, `wallpaper`, `config`: colours by meaning, the preset themes, themes from a colour, the wallpapers read for theirs, the `[appearance]` table |
| `primitives` | `text`, `layout`, `card`, `island`, `satellite`: plain functions an app can add to |
| `components` | the components, below |
| `words` | `KEYS`, every word a component shows, by key, with its English; `provide_translations`, and `fill`, which fills a text's `{ $name }` arguments |

`Icon`, `icon`, `centered_row`, `Ui`, `provide_ui`, `ui`, `look`, `Look` and
`provide_translations` (from `words`) are also at the root. Below, a path such as `tokens::size` is short for
`foundations::tokens::size`.

## Use

```toml
[dependencies]
styletto = { git = "https://github.com/MalpenZibo/styletto", features = ["serde", "wallpaper"] }
```

```rust
use styletto::{Icon, themed};
use styletto::components::list::row;
use styletto::components::toggle::toggle;

// The Ui as the config asks, a wallpaper once it is read, and in auto mode
// the side the desktop prefers: worked out once per change.
let drawn = create_memo(move || config.with(|c| c.appearance.ui()));

// Built again only when what sizes it changes; repainted in place on a new
// palette. Or a fixed Ui, as Ui::default().
themed(drawn, || {
    row("Wi-Fi")
        .icon(Icon::Wifi)
        .subtitle("Home 5G")
        .trailing(toggle(true))
})
```

| Feature | Adds |
|---|---|
| `serde` | `theme::config::UiConfig`, read from an `[appearance]` table and written back, and the controls that edit it (`components::appearance`) |
| `material` | themes worked out from a seed colour |
| `wallpaper` | themes worked out from an image, read on a thread of its own, once per path until read again (`theme::wallpaper`; implies `material`) |

## The Ui

`provide_ui` declares it for a subtree: a `Ui`, or a signal or a closure of
one, worked out once per change. `themed(ui, build)` is what an app usually
wants: it provides `ui` to what `build` makes and builds it again only when
`Ui::sizes()` changes, so a new palette or material repaints it in place.
Each choice moves the scales rather than setting numbers:

| Choice | Values | What it does |
|---|---|---|
| `Density` | `Compact`, `Default`, `Comfortable` | moves type, controls, icons, tiles and space up to `S8` one step |
| `Shape` | `Square`, `Soft`, `Round` | moves every radius one step, and with it a strip's corners; a pill stays a pill |
| `Material` | `Solid`, `Translucent`, `Glass` | the island's opacity (1, 0.86, 0.75) and blur (0, 24, 48); the text on it darkens or lightens as far as it must to read with the island's opposite behind |
| `Motion` | `Full`, `Reduced`, `None` | springs, fades only, or instant changes |
| `Fonts` | `sans`, `mono` | the families, the system's by default |

A component reads it two ways, both while it is built:

- `ui()` is the `Ui` as it is now, for what sizes and times what is built:
  density, shape, fonts and motion (`Ui::sizes()`). A change of these
  builds the tree again: `themed` reads `Ui::sizes()` and nothing else of
  the `Ui`.
- `look()` is a `Copy` handle on the `Ui` as it changes, for its colours
  and material. Read inside the closures a widget's properties take
  (`t.colors()`, `t.color(|c| c.text)`, `t.material()`), they follow a new
  palette in place: a wallpaper that changes, or the system turning dark,
  repaints the tree without building it again, and whatever is open,
  typed or scrolled stays so. The role `t.color` and `t.eased` take is a
  closure that picks a colour from the palette, and may read what it
  captures: `t.color(move |c| c.hue(hue).fill)`, or a signal, as
  `t.eased(move |c| if on.get() { c.accent.fill } else { c.surface })`.
  `t.ui()` is the whole `Ui` as it changes, for a subtree that provides
  its own from it and follows it:
  `provide_ui(move || t.ui().with_density(Density::Compact))`.
- `t.eased(|c| c.surface)` is a colour that eases at `motion::color()`,
  into a new palette as into a new state, for a property with no motion of
  its own; one with a motion (a hover at `motion::hover()`, a toggling
  fill) moves with that. Under `Motion::None` it changes at once, and keeps
  no motion. `motion::eased_color(value)` does the same for a colour, or a
  shadow of one, worked out of more than the palette (`colors_ease()` says
  whether colours ease at all). Every colour of the components eases so, those an app gives
  them too (a dot's, a ring's, an app icon's, rolling digits'), a text
  field's text, placeholder, cursor and selection, an app icon's gradient
  and a sparkline's line. Nothing changes at once but under
  `Motion::None`.

A colour copied while building (`ui().colors.text`) stays as it was: an app
that no longer builds its tree again on a new palette reads its own colours
through `look()` too.

## Tokens

A step reads its value with `.px()` in the current `Ui`.

| Scale | Steps | px |
|---|---|---|
| `tokens::size` | `S0` `S0_5` `S1` `S2` `S3` `S4` `S6` `S8` `S10` `S15` `S20` `S30` `S40` `S60` `S80` `S100` | 0 2 4 8 12 16 24 32 40 60 80 120 160 240 320 400 |
| `tokens::radius` | `NONE` `XSMALL` `SMALL` `MEDIUM` `LARGE` `XLARGE` | 0 4 8 16 32 64 |
| `tokens::icon` | `XSMALL` `SMALL` `MEDIUM` `LARGE` `XLARGE` | 12 16 20 24 32 |
| `tokens::tile` | `XSMALL` `SMALL` `MEDIUM` `LARGE` `XLARGE` `XXLARGE` | 16 24 32 40 48 64 |

Up to `S8` a size step is space and follows the density; past it, it is a
layout length and stays. A length an app lays out with, a panel's width or
a list's height before it scrolls, follows the density through
`size::scaled(length)`: ×0.875 compact, ×1.25 comfortable
(`Density::scale`), about as much as what a panel holds grows, so it keeps
its proportions. A tile step also sets its corners, the icon on it
and the letter of an initial; an icon step sets the stroke of a ring.

Corners: a box is a squircle (`radius::shape`, or `Radius::corners`), a pill
or a circle is round (`radius::pill(height)`), whatever the shape: a
control's pill, a toggle's track, a dot. A strip, as an island at rest or a
bar's group, takes `radius::strip(height)`, which follows the shape: a box's
corners at `MEDIUM` until twice that reaches the height, then round ends:
a box in square (8, above 16 px), a rounded box in soft (16, above 32 px,
so a compact bar's 28 px strip is a pill) and a pill in round. A box around another takes `radius::around(inner, padding)`, so
the curves stay concentric.

Fixed values: `stroke::HAIRLINE` 1, `RING` 1.5, `BOLD` 2, `HEAVY` 3;
`opacity::DISABLED` 0.4, `RING` 0.7 (a field's ring in the accent),
`SELECTION` 0.4 (the most of the accent a field's selection takes; each
palette's `selection` takes as much of it as keeps its text at 3:1, for
each material) and `SELECTION_MIN` 0.2 (the least it takes, where nothing
keeps 3:1, as an accent set near the text's colour: a faint selection
beats none),
`STACKED` 0.6 (a share of `surface`'s alpha, for the edge below a folded
group of notifications), `HALO` 0.5 (a share of the glow's alpha, for the
island's halo), `UNREACHED` 0.25 (the arcs a Wi-Fi signal lacks);
`glow::SMALL` 4, `MEDIUM` 8, `LARGE` 16 (the island's halo);
`scrollbar::WIDTH` 4, `HOVER_WIDTH` 8, `MARGIN` 2,
`MIN_HANDLE` 24, the same in every density; `indicator::DOT` 8 (a page
indicator's dot, the gap between two, and the least a badge's dot shrinks
to) and `CURRENT` 24 (the current
page's pill), the same in every density too, as a dot that shrank with the
space would all but vanish in compact.

A fill lights up by a `lift` step. Under the pointer, an opaque one moves
`HOVER` 0.12 toward white and a translucent one gains `HOVER_ALPHA` 0.06 of
alpha. An app icon's tile runs from `SHEEN` 0.15 lighter than its colour to
as much darker.

A `shade` step is the alpha of the black (`palette::SHADE`) that sinks a
box into a fill, as the box behind an active quick tile's icon: `REST`
0.13, `HOVER` 0.2.

The island's `shadow` is that black at `ALPHA` 0.3, `DROP` 4 below it,
blurred by `BLUR` 12. Around a state worth seeing its halo starts
`HALO_INSET` 4 inside the edge.

A hue tints what it fills or lights at a `tint` step, the alpha of its fill
over the island: `SUBTLE` 0.12 a card's wash while it warns or does well,
`MEDIUM` 0.15 a card's while it alerts and a glow, `STRONG` 0.2 behind a
small mark's ink (a tag, an alert's tile). What sits on a tint is drawn in
the hue as text.

## Type

Six categories in four sizes, `LARGE` to `XSMALL` (`typography::TITLE_SMALL`
and so on). Sizes are even and line heights multiples of 4; the density may
move a size within its category.

| Category | Use | Sizes / line heights |
|---|---|---|
| `DISPLAY` | big numbers: a clock, a level | 48/48 40/40 32/32 24/24 |
| `TITLE` | a page's or a group's title | 24/28 20/24 16/20 14/20 |
| `LABEL` | one line of a control | 16/20 14/16 12/16 10/12 |
| `BODY` | running text | 16/24 14/20 12/16 10/16 |
| `MICRO` | uppercase, tracked: section names | as `LABEL` |
| `MONO` | code, logs | as `LABEL` |

`.em()` is the semibold weight, `.tabular()` keeps figures one width. A
figure in a line of icons and labels (a level indicator's percentage, a
level figure, a count in a tag) stays in the regular weight, which matches
the icons' stroke and the labels around it; a readout set apart from them,
as a slider's on its track or a stat card's value, is `em`.
`.typeset(kind)` applies a type to a text or an input; a `Resolved` style
off the scale works too. `text::{label, caption, heading, overline, figure}`
are the common ones, already coloured.

## Controls

`control::Size` is the height of a control and what follows from it:

| Size | `Xxs` | `Xs` | `Sm` | `Md` | `Lg` | `Xl` |
|---|---|---|---|---|---|---|
| Height | 20 | 24 | 28 | 36 | 40 | 48 |

`icon()`, `inline()` (the padding from a pill's ends), `gap()` and
`label()` give the rest, already moved for the density.

## Colours

A theme sets a `Scheme`: `background`, `text`, `sub`, `dim`, and four hues
(`accent`, `success`, `warning`, `danger`), each a `SchemeHue`: its fill
`color`, the colour that reads `on` it and its `text`. An on-colour left
unset is worked out to reach a 4.5:1 contrast. `Scheme::named()` lists its
colours by the names of the config file (`background`, `on_accent`,
`accent_text`, ...) and `Scheme::with(name, colour)` sets one by that name.

Components read the `Palette` derived from it: `island`, `surface`,
`surface2`, `line`, `text`, `sub`, `dim`, the four hues `accent`, `success`,
`warning` and `danger`, `ripple`, and `selection`, a field's selection: the
accent's fill at as much of `opacity::SELECTION` (0.4) as keeps `text` at
3:1 on it, on a field, worked out when the palette is built and again for
each material, as its text is (0.39 to 0.4 on a solid island, from 0.26
with the palest accents to 0.4 on a see-through one). It is derived, as the
text over glass is: a value set by hand is replaced when a `Ui` is built. Each hue is a `HueColors`: its `fill`,
the colour `on` it and its `text`; `palette.hue(Hue::Danger)` reads one by
its `Hue` (`Scheme::fill(hue)` its theme's colours), `Hue::ALL` lists the
four and `hue.name()` names one. `palette.ink(hue)` is the hue as text, or
`text` without one (`None`), what a component toned or left neutral writes
in. `Palette::ROLES` lists every colour but `selection` by its name with
the `Role` that picks it (`fn(&Palette) -> Color`, what `t.color` takes),
and `palette.named()` gives them with their colours. One colour is the same
in every theme: `palette::SHADE`, the black of a shadow or of a box sunk
into a fill.

Two inks are worked out where they are drawn, as Material 3 does. A
switch's knob is `accent.on` while on, and `sub` while off: as `sub` reads
on `surface2`, the track, it keeps the 3:1 WCAG asks of a control even in a
hovered or chosen row, which tints the track again. Where it would not, as
on a see-through island, where `sub` keeps only 3:1 on the bare track
(below), the knob is `text` while off. An app's icon
(`app_icon`) draws its glyph in black or white, whichever has the more
contrast on the app's colour.

A hue's `fill` is what paints a surface, a bar, a ring or a border; `on` is
the text on that fill; `text` is the hue as text or an icon on the island,
`surface` and `surface2`, at 4.5:1 on all three (3:1 on a see-through
island, below).
Unless the theme or the config sets one,
it is the fill moved in lightness only, in Oklab, with its hue and chroma
kept (as far as sRGB holds them), just as far as it must to read: a fill
that already reads is its own text, and a pale one turns deeper, not grey.

`text` is body text and `sub` secondary text (captions, placeholders, small
labels): both reach 4.5:1 on the island and on `surface` and `surface2`,
and `text` 7:1 on the island besides (WCAG's AAA), so that it reads at a
glance and leaves `sub` room to be a second, lighter level. `dim` is for
icons, dividers and large text, never small text, and reaches 3:1. A preset
takes these from the theme's own colours for text, not from its borders or
overlays, and a darker text tone the theme declares where its own only just
reads: Tokyo Night Day's text is Tokyo Night Light's foreground, and Day's
blue its `sub`; Kanagawa Lotus's is its darker ink, `lotusInk2`. Where none
reads well enough, `Scheme::readable` works one out, and does the same for a
theme from a seed: `text` moved in lightness, in Oklab, keeping its hue as a
hue's text does, `sub` and `dim` mixed toward `text`, each as little as
gets it there (Day's blue is darkened a little so). On a background where
not even black or white reaches 7:1, `text` goes all the way to the one it
moves toward. Colours set in `[appearance.dark]` and `[appearance.light]` are
used as given, and the text they leave to the source is made to read again
on a `background` set there; a hue's text left to the source follows its
fill.

On a see-through island the text is adjusted again: `Ui::colors` holds it
as dark or as light as it must be to read with the island's opposite showing
through, black behind a light island or white behind a dark one, to the
4.5:1 of every ground there, not to the 7:1 it has on a solid one. `sub` is
held there to 3:1 with that worst behind it, the floor `dim` has (WCAG's for
icons and large text), not 4.5:1: the island turns grey, and at 4.5:1 `sub`
is pushed as far as `text`, to the same colour, and the two levels of text
are one. On a solid island it keeps 4.5:1. Each hue's `text` is moved the
same way, in lightness only, to 3:1 too: with white behind dark glass, a
hue that reads at 4.5:1 is so light it is all but white, as light as the
text, and a warning no longer looks like one. Where not even black or white
would read, the island is drawn denser. A colour set below its floor keeps
the contrast it was set with. Paint text with the `Ui`'s colours
(`look().colors()`), not with a `Scheme`'s or a theme's own colours, or it
won't follow.

The preset themes, in `presets::THEMES`, each with dark and light flavours
and its own accents: Tokyo Night, Catppuccin, Nord, Gruvbox, Dracula, Rosé
Pine, Everforest, Kanagawa, one file each in `src/theme/presets/`.
`material::schemes(seed, variant, contrast)` makes both sides from one
colour with Material Color Utilities.

## Appearance config

With the `serde` feature, `UiConfig` reads this table and `ui()`
resolves it. Names match in any case; a wrong one is logged and left out.

```toml
[appearance]
# One source of colours: a theme...
theme = "catppuccin"
dark_flavor = "mocha"
light_flavor = "latte"
accent = "mauve"         # on each side whose flavour has it
light_accent = "peach"   # a side's own (dark_accent, light_accent) wins over it
# ...or a seed colour...
# seed = "#6750a4"
# ...or a wallpaper (it wins over a seed, which wins over a theme).
# wallpaper = "~/Pictures/wallpaper.jpg"
# wallpaper_color = 1    # which of the colours it yields, best first; 0, the best, by default
variant = "tonal-spot"   # for a seed or a wallpaper: vibrant, expressive, content, ...
contrast = "standard"    # medium, high

mode = "auto"            # light, dark, or as the desktop prefers
density = "default"      # compact, comfortable
shape = "soft"           # square, round
material = "translucent" # solid, glass
motion = "full"          # reduced, none

[appearance.fonts]
sans = "Inter"
mono = "JetBrains Mono"

# Any colour of either side, by its Scheme::named() name, set over the source.
# A hue's are its name, on_ before it and _text after it: danger, on_danger,
# danger_text.
[appearance.dark]
accent = "#ff79c6"
on_accent = "#1a1b26"
accent_text = "#ff92d0" # the accent as text; worked out from accent if unset

[appearance.light]
background = "#fdf6e3"
```

`UiConfig` is also `Serialize`, so an app that lets the user change these can
write the choice back with its own format crate (`toml::to_string(&config)`).
It writes only what differs from the defaults, with its keys at the top level
so the app can put them under any table:

```toml
theme = "catppuccin"
dark_flavor = "macchiato"
accent = "peach"
density = "compact"
material = "glass"

[dark]
accent = "#ff79c6"

[fonts]
sans = "Inter"
```

## Motion

`motion::spring()` is the island's spring for every fold and growth,
`tactile()` the quicker one of a press, `hover()` and `color()` eased
changes, `easing(ms)` and `springing(config)` custom ones. All follow the
`Motion` of the `Ui`. `toggling(rest, hovered)` moves a fill that turns on
and off, as a toggling button's or a tile's: a hover at `hover()`, a change
of state at `color()`, told apart by the fill it leaves. `fading(enter, leave)` gives a value one transition
for a view coming in and another for it going out. `arriving` cross-fades a
view in, `entering` opens a panel, `shake()` plays a refusal and `armed()`
ignores presses just after a view appears.

`primitives::text::marquee(content, set, replay)` sets a line (`set`
types and colours it) that doesn't fit cut with an ellipsis and, a moment
after it shows (`MARQUEE_PAUSE_MS`, 1200), slides it to its end and back
at `MARQUEE_SPEED` (30 pixels a second), `MARQUEE_LAPS` (3) times, as
Android's labels do; `replay` counting up while it rests plays it again,
as a tile's does when the pointer comes over it. Under reduced motion it
stays cut, and a tooltip shows it whole.

`primitives::text::whole_on_cut(line, content)` gives a text that can be
cut short, by its `max_lines` or at its box with an ellipsis, a tooltip
that shows it whole while it is cut (Guido's `Text::cut`); one that fits
shows none. A list row's title and subtitle, a page header's, an empty
state's detail, a notification's title and body, a group's header and a
bar pill's label all take it. Of tooltips one inside another, as an app's
tooltip on a pill whose label is cut, only the innermost with something to
say opens; when the pointer leaves it, the one around it opens.

A tooltip shows once the pointer rests on its anchor for
`TOOLTIP_DELAY_MS` (500), and at once where another closed in the last
`TOOLTIP_SKIP_MS` (300), so a pointer run along a bar reads each icon.

A stepper's arrow steps when pressed and, once held for `HOLD_DELAY_MS` (400),
again each `HOLD_STEP_MS` (60), until it is let go, the pointer leaves it or
the number is at its end.

A slider moved by the wheel and a stepper show each step at once, before
their owner answers it. Where no answer comes, as when the owner refuses a
step, they go back to its value after `ANSWER_MS` (1000), a slider also as
soon as the pointer leaves.

What spins while something runs, a `spinning` icon or a busy button's arc,
turns once each `SPIN_MS` (900); the arc covers `SPIN_SWEEP` (0.25) of a
turn.

A press (`pressable`) shrinks what it presses to one of three steps: a
button or a small tile to `PRESS_SCALE` (0.95); a wide surface, as a wide
tile, to `PRESS_SCALE_WIDE` (0.97), less, as a little already moves its ends
a long way; a small target, as the icon box in a wide tile, to
`PRESS_SCALE_INNER` (0.9), more, so its press shows. Its ripple plays only
where the press is taken: the `on_click` goes on the container `pressable`
returns, not on something inside it.

## The island

`island::island` is one shape springing around whatever view it shows. Its
look comes in pieces, for every shape that should match it: `paint` fills
and blurs it as the material asks, `border` rims it, `shadow(glow)` is what
it casts, and `edge` is the border and the shadow together. With a solid
material `paint` still declares the shape to the compositor, so a
compositor rule that blurs a surface with no blur of its own (niri's
`layer-rule` `blur`) leaves the space around it alone. Merging an island
with what comes out of it, the holder takes the edge,
`edge(holder.merge_children(reach))`, what comes out takes the paint, and
the island leaves its shadow to the holder with `.shadow(Shadows::none())`.
A `satellite` is such a shape: it splits off the end of its host and merges
back. It is a strip, its corners `radius::strip`'s, as its host's at rest
should be.

## The card

`primitives::card::card()` is the plain card, a surface that sets a part of
a panel apart: a container padded by `S3`, its corners `MEDIUM`, in the
`surface` fill, eased into a new palette. The app gives it its size, its
layout and its children, and may set any of it again, as the fill of a
card that takes a state's colour, or add to it, as a ring:

```rust
card().width(fill()).layout(Flex::column().spacing(size::S2.px())).child(heading("Laps"))
```

## Icons

[Lucide](https://lucide.dev) icons, the unmodified SVG files of
`lucide-static` 1.85.0 in [`icons/`](icons), under Lucide's licence. To add
one, copy its file there and add a line to the `icons!` table in
`src/foundations/icons.rs`, with the optical factor `tools/optical.sh`
gives it, if any.

The SVG is read as it is, with three exceptions:

- `WifiZero`, `WifiLow` and `WifiHigh`, which leave `wifi`'s outer arcs
  out, are drawn with those arcs at `opacity::UNREACHED` of their ink, so a
  weak signal fills the same box as a full one wherever it is drawn.
  `WifiLockZero`, `WifiLockLow` and `WifiLockHigh`, a secured network's,
  are `wifi-lock` with the same arcs faint (an arc known by where it
  starts, the same in both files), the lock whole.
- A device's charge, `KeyboardBattery`, `MouseBattery`, `HeadphonesBattery`,
  `HeadsetBattery` and `GamepadBattery` with `Low`, `Medium` and `Full`
  after them, is the device's own file with a bar on the right as tall as
  the device, in the same 24 grid: 2 px wide in a 20 px box, a little
  heavier than the stroke beside it, at `opacity::UNREACHED` and filled from
  the foot to a third, two thirds or the whole, a battery's steps. A device
  wider than the room left of the bar (a keyboard, a gamepad, headphones)
  moves to the grid's left edge and is cut short on the right, 2 units from
  the bar; a narrower one (a mouse) moves right to stand as far from it. A
  device charging has no icon of its own: its level's ink says it
  (`Level::Good`).
- A glyph 20 wide or more and low reads a size smaller than the rest in a
  row, as a battery (22 by 14 of the 24 grid) beside a microphone (16 by
  22). It is drawn larger than its box about its centre, its stroke thinned
  to match: by 1.25 (`@ WIDEST`) at 15 high or lower, as the batteries, a
  camera or a gamepad, by 1.125 (`@ WIDE`) up to 18, as Wi-Fi, the
  volume icons, an eye or a keyboard. Icons that take each other's place
  keep one factor, whatever a narrower one measures: a level's, the eye and
  the eye shut, a device with its charge and without; the clouds stay as
  the taller weather icons are. Its box
  is wider by as much, so the gaps in a row stay even, and keeps its
  height, so a row keeps its own.

The module also draws spinners, initials, pictures and artwork; the island
and its satellites are in `primitives`.

## Components

The modules of `components`:

| Module | What |
|---|---|
| `button` | buttons, with a label, an icon or both, an action or a toggle as a tile is; `busy`, an arc spins in place of the content, the button keeping its size, still under the pointer and taking no press; the bar's pills, inert with nothing to do; `pressable` |
| `toggle`, `slider`, `input` | a switch, a slider and a slider row (to 100%, or past it to a max; a wheel notch, or a touchpad swipe as long, moves it by a step, 5% unless set; the row's chevron to more can come and go with the app's state), text and password fields |
| `stepper` | an exact number, as an hour or a count, large between an arrow up and one down: a press, a held arrow or the wheel moves it by a step, stopping at its ends or going round |
| `list` | rows (a checked one marks the choice in use; one in a tag's `Tone`, as warning or danger, has its title, icon, hover and press in that hue; a title or subtitle cut short shows whole in a tooltip), sections, empty states (an icon, a line and a detail under it that wraps, as why it is empty, up to `detail_lines` if given, the last cut with an ellipsis and the whole detail in a tooltip), page headers with a subtitle, pages that slide and a page indicator for where a flow of them stands, a list that scrolls past a height with the theme's scrollbar |
| `tile` | quick-settings tiles, wide and small; a wide one keeps one height, a title or subtitle that doesn't fit cut and sliding to show its end (a `marquee`), and tiles side by side in a `Flex::row()` are as tall as the tallest |
| `tooltip` | a short text that shows what its anchor says in full when the pointer rests on it, in an inverted bubble on a popup of its own (below its anchor, above at the screen's foot) that wraps a long text past `max_width`, by default `S60` grown or shrunk with the density; it goes when the pointer leaves or presses any button, the press still reaching the anchor |
| `tag` | read-only pills for a state, tinted by a `Tone` (neutral, accent, success, warning, danger), glowing if asked |
| `badge` | dots, icon tiles |
| `level` | `Level`, how a value stands, and its ink; the level indicator: the icon a value picks from a set, or a ring filled to it, its percentage beside it if asked |
| `card` | level figures and stat cards coloured by their `Level` |
| `progress`, `sparkline`, `roll` | bars, rings, recent samples, rolling digits |
| `notification` | notifications, alone and grouped; a title or body cut short shows whole in a tooltip |
| `settings` | the pieces of a settings panel: a titled group of settings, a setting with its name and a note over what sets it |
| `choices` | one of several values to choose: a row of buttons that wraps, or a window's tabs on one line |
| `appearance` | controls that edit a `UiConfig` (with the `serde` feature): the theme, the mode, a side's colours, the fonts, the layout, and a panel of them |

A button is one component, with a label, an icon before it, or the icon
alone in a circle (`button().icon(icon)` with no label).
Its `Variant` (`Neutral`, `Accent`, `Danger`) sets its colour and its `Fill`
how it rests: `Solid` in the variant's fill (`surface` for a neutral one)
with the ink on it, `Ghost` clear until hovered, its ink the hue as text.
An action takes `on_click`. A toggle takes `active` and `on_toggle`: while
`active` it is on, as a tile: filled with the accent, its ink `accent.on`,
whatever its variant and fill; a toggle is a neutral or ghost button (a
solid accent one is filled with the accent already, and looks the same on
and off). Given both, a press calls `on_click`, then `on_toggle`. Hovered,
a neutral fill steps to the next surface and a hue brightens; disabled, on
or off, it fades and takes no press.

Whatever turns on and off (a toggling button, a tile, a small tile, the
switch) is controlled, as GTK's toggle button: the app passes `active`, a
press calls `on_toggle` with the opposite, and the app stores what it
keeps, or not. `ui::active_fill(active, off)` and `active_ink(active, off)`
are its fill and its ink: the accent and `accent.on` while on, `off` while
not. A bar's `pill` is not a toggle: its `active` marks the one chosen (a
workspace shown) and a press calls `on_click`, as a list row's `selected`.
It draws its own `icon` and `label` (`bold` if asked, with tabular figures,
ellipsized when too narrow), quiet at rest, lit up with the pill under the
pointer and in `accent.on` while `active`; anything else it holds follows
them as children, and keeps its own colours (a workspace's app pictures).
With no `on_click` it is inert, a pill that only shows (a zone that opens
nothing): it keeps its shape, `active` and `ring`, but nothing lights up or
ripples.

```rust
use styletto::Icon;
use styletto::components::button::pill;

pill().active(shown).label("1").bold(true).on_click(move || focus(1));
pill().icon(Icon::Calendar).label("Tuesday 20 October"); // shows, takes no press
```

A `stepper` sets one whole number, an `i32`, controlled as a slider is:
`on_change` asks for a number and the app sets `value` to what it keeps. It
goes from `min` (0) to `max` (99) by `step` (1) and stops there, the arrow
that leads nowhere faded. With `wrap` it goes round, 59 to 0, and a step past
an end carries on from the other: in steps of 5, 57 goes to 2. `digits` is
the fewest figures it is written in, 05 with 2. It is always as wide as the
wider of its two ends, so what is beside it stays still as it changes. A
value out of the range is drawn at the nearest end, and a `max` under `min`
counts as `min`. A time is a row of them:

```rust
use styletto::components::stepper::stepper;
use styletto::foundations::typography::DISPLAY_SMALL;

let (hour, minute) = (create_signal(7), create_signal(42));
container()
    .layout(centered_row(size::S1.px()))
    .child(stepper(hour).max(23).wrap(true).digits(2).on_change(move |h| hour.set(h)))
    .child(
        typed(":", DISPLAY_SMALL.em())
            .text_box(TextEdge::Cap, TextEdge::Alphabetic)
            .color(t.eased(|c| c.sub)),
    )
    .child(stepper(minute).max(59).wrap(true).digits(2).on_change(move |m| minute.set(m)));
```

A tag shows and takes no press. Its `Tone` tints it at `tint::STRONG`
(`surface` while neutral), and `Tone::ink()` is the colour for what it
holds: `text` while neutral, else the hue as text. Both read the palette as
it is now: in a property's closure, they follow a new one. `Tone::hue()` is its
`Hue`, none while neutral; a list row takes the same `Tone`. With `glow` a toned tag
lights around it, as the island's privacy tag does.

```rust
use styletto::components::button::{Fill, Variant, button};
use styletto::components::tag::{Tone, tag};

button().label("Auto").active(auto).on_toggle(move |on| auto.set(on));
button().label("Forget").variant(Variant::Danger);
button().icon(Icon::X).fill(Fill::Ghost).size(Size::Sm);
tag().tone(Tone::Warning).glow(true).child(icon(Icon::Mic, size, Tone::Warning.ink()));
```

A text field, `input::field`, is a pill on the surface holding the app's
`text_input` and a trailing button if given. Its ring is the accent at
`opacity::RING`, `danger` while `refused` (the last answer was refused and
nothing new is typed); a ring of the app's own, `.ring(color)`, takes the
place of both, and a closure giving `None` hands it back to that rule. The
`text_input` is the app's; `text::PaletteColors` gives it (or a
`password_input`) the palette's colours, `text`, `sub` for the placeholder,
`accent.text` for the cursor and `selection`, easing into a new palette:
`text_input(typed).palette_colors()`. `password_field` is a field whose
end button submits, busy (spinning) while `busy`; `held`, it fades.

```rust
use styletto::components::input::field;

field().refused(refused).child(text_input(typed));
// Clear while it sits in a grid, the rule's ring otherwise.
field().refused(refused).ring(move || in_grid.get().then_some(Color::TRANSPARENT));
```

The app decides a level, with its own thresholds, and styletto draws it:
`Level::of(value, warn, alert)` when high is bad, `Level::below(value, warn,
alert)` when low is, and `Level::Good` for better than normal, a battery
charging. `Level::hue()` is its `Hue`: success, warning or danger, none
while normal. `level_ink` is `text` while normal, else that hue's `text`
(in a property's closure, it follows a new palette); a card's tint and glow
take its `fill`, the glow fading out over `S2`, the gap a row of cards
leaves, so it ends where the next card starts.

The indicator's sets of icons are data, each icon from the value it starts
at: `Levels::BATTERY` rounds its bars up, a bar staying while there is
charge in its third: empty below 15%, one bar from 15%, two past a third,
three past two thirds, so one bar and the empty one fall where a battery is
a warning and an alert; `Levels::WIFI` takes the nearest number of arcs,
none below 17%, then one, two and three from 17, 50 and 83% (each icon
draws the arcs it lacks faint, see Icons), and `Levels::WIFI_LOCK` the
same for a secured network, a lock in the corner; `Levels::VOLUME` has no
waves below 1%, one from 1% and two from 50%; `Levels::KEYBOARD_BATTERY`,
`MOUSE_BATTERY`, `HEADPHONES_BATTERY`, `HEADSET_BATTERY` and
`GAMEPAD_BATTERY` are a device's charge in a battery's steps, the device
with its bar (see Icons). With `glyph(Glyph::Ring)` a ring filled to the
value, full from 100%, stands in the icon's place, in its box and ink,
beside the same figure. A state off the scale takes its own icon in place
of the set's, or of the ring:

```rust
use styletto::Icon;
use styletto::components::level::{Glyph, Level, Levels, level_indicator};

level_indicator(Levels::BATTERY, 12.0).level(Level::below(12.0, 30.0, 15.0)).percent(true);
level_indicator(Levels::BATTERY, 12.0).glyph(Glyph::Ring).percent(true);
level_indicator(Levels::BATTERY, 50.0).icon(Icon::BatteryCharging).level(Level::Good);
level_indicator(Levels::VOLUME, 0.0).icon(Icon::VolumeOff);
level_indicator(Levels::WIFI, 70.0);
level_indicator(Levels::WIFI_LOCK, 70.0);
level_indicator(Levels::MOUSE_BATTERY, 55.0).level(Level::below(55.0, 30.0, 15.0));
```

A settings panel is made of three pieces, which the appearance controls
are built from too, so an app's own settings sit beside styletto's spaced
the same. `setting_group(title)` is a section's title with its settings
under it, set in from the edge; `setting(name)` is a name, a `note` at the
other end of the line if given (wrapped onto more lines, never cut short,
where it is longer than the room beside the name, as a translation may
be), and what sets it underneath; `choices(options,
chosen)` is a row of buttons that wraps, one per option, the one whose value
is `chosen` `active`. It is generic over the value, any `Copy + PartialEq`
type, and controlled as a toggle is: a press calls `on_choose` with the
option's value, and the app sets `chosen`. Options given as a closure or a
signal are followed: new labels, as in a new language, or new values change
the buttons in place, and only a new number of options builds them again. With `enabled` false, its
options fade and take no press, as a disabled button does.

```rust
use styletto::components::appearance::layout_picker; // with the `serde` feature
use styletto::components::choices::choices;
use styletto::components::settings::{setting, setting_group};

#[derive(Clone, Copy, PartialEq)]
enum Edge { Top, Bottom }

let edge = create_signal(Edge::Top);
setting_group("Bar").child(
    setting("Edge").note("Moves at once").child(
        choices(vec![("Top".into(), Edge::Top), ("Bottom".into(), Edge::Bottom)], edge)
            .on_choose(move |chosen| edge.set(chosen)),
    ),
);
// Beside one of styletto's, editing the app's config.
let config = create_signal(UiConfig::default());
setting_group("Layout").child(layout_picker(config));
```

`tabs(options, chosen)` is the same choice as a window's tabs: ghost
buttons on one line, the current one `active`, as tall as a header's
buttons, to sit between its title and its close button; it takes the same
values, `enabled` and `on_choose`. Where a flow of pages stands, as a
first start's steps, is a `page_indicator(count, current)`: a dot for each
page in `dim`, the current one stretched into a short pill in the accent
as text, which reads on the island on every material (the fill may not).
It takes no press: the flow's own buttons move it, Back and Next at the
footer's ends.

```rust
use styletto::components::choices::tabs;
use styletto::components::list::page_indicator;

let tab = create_signal(Tab::Look);
tabs(vec![("Bar".into(), Tab::Bar), ("Look".into(), Tab::Look)], tab)
    .on_choose(move |chosen| tab.set(chosen));
page_indicator(4, step); // step: the page showing, from 0
```

## Appearance controls

With the `serde` feature, `components::appearance` lets the user choose
what the `[appearance]` table holds. Each control edits an
`RwSignal<UiConfig>` the app holds, and each change is written to it at
once; the app turns it into its `Ui` (and saves it) as it changes.

| Component | Edits |
|---|---|
| `theme_picker` | where the colours come from (`Source`): a preset with, on a card for each side, its flavour and accent; a seed or a wallpaper, with its variant and contrast; or every colour by hand, in a `color_editor` for each side |
| `mode_picker` | light, dark or as the desktop prefers, and which side of which theme that shows |
| `color_editor` | one side's colours, by name, as hexes; one left empty is worked out |
| `font_picker` | the sans and the mono family, among those installed, or the system's |
| `layout_picker` | the density, the shape, the material and the motion |
| `appearance` | all of them, in sections (theme and mode, layout, fonts) |

What the desktop prefers, dark or light, comes from Guido's
`appearance()`, read from the desktop portal: `UiConfig::ui` and the
pickers follow it in `Mode::Auto`, and turn when the desktop does. Only a
running `App` asks the desktop: a headless one, or a program with none,
reads no preference, which `Auto` shows dark; a test says otherwise with
`Headless::set_appearance`. An app whose first frame must already be on the
desktop's side, as a lock screen, asks Guido's `App` to wait for it with
`appearance_timeout`. Switching the desktop between dark and light is the
app's: it writes the desktop's own setting, and every surface in `Auto`
follows. Opening a file chooser stays the app's too: a callback opens one
for a wallpaper and sets the path chosen. The font families
installed (`Family`: a name, whether it is monospaced, whether it draws the
semibold weight) are handed in as `families` too, or left out: the font
picker then reads them itself with `installed_families()`, from Guido's
`font_families()`, the fonts it draws with: the system's and those the app
gave to `load_font`. Guido reads them once, on a thread of its own, and
every picker shares what it found; a family is offered if it writes Latin
(a face of it draws `a` and one draws `A`), is monospaced if every face of
it is, and is semibold if a face draws the weight of the emphasised type,
within a step (a variable face, anywhere along its `wght` axis).

A wallpaper is read by styletto, once per path, on a thread of its own, and
kept for the whole process until it is read again: `wallpaper::picture(path)` is how far it is
read (`Reading`, `Read` with the colours it yields best first, as
`material::seeds` gives them, or `Failed` with why: the system's words, or
styletto's own, "No colour found" or "Can't be read", in the English of
`words::KEYS`, which the theme picker shows translated). `UiConfig::ui` never
reads it on the thread that calls it: until it is read, the theme shows, and
the closure that called it runs again once it is, as every surface that
asked shares the one read. The theme picker reads the same store: it notes
"Reading…" or why the picture can't be read, and shows the colours found to
choose the one the sides are made of (`wallpaper_color`). Call them on the
`App`'s thread. An app whose first frame must already be in the wallpaper's
colours, as a lock screen or a greeter, or a program with no running `App`,
as a one-off render, calls `config.ui_blocking()` once, before it
draws and not in a reactive closure: it reads a picture not read yet on the
calling thread, which waits for it, and puts it in the same store, so the
surfaces after it take it at once and nothing reads it again. A picture that
can't be read is logged and the theme shows, as with `ui`; without the
`wallpaper` feature it is `ui`. An app whose `Ui` is a memo over the config
calls `config.read_wallpaper_blocking()` instead, at the same moment (once,
before it draws, outside the memo): the same read, building no `Ui`, so the
memo's first run is already in the wallpaper's colours. The `Ui` of
`ui_blocking` is fixed, and in `mode = "auto"` it is the side the desktop
has when it is called (dark before the `App` runs, as no desktop is asked
yet): a lock screen in `auto` keeps the memo, which follows the desktop,
and sets Guido's `appearance_timeout` for a first frame on its side.
A picture changed at the same path is read again with
`config.update(UiConfig::reread_wallpaper)`, from the app's own file
watcher (styletto watches no file) on the `App`'s thread, or on Enter over
the same path in the picker's field: it starts again from the best colour,
the old picture's until the new one lands. `wallpaper::reread(path)` reads
again and keeps the colour chosen.
`UiConfig::wallpaper_path()` is the path read (`~/` expanded);
`set_wallpaper(path)` sets a new one, starting from its best colour, as the
app's chooser does, and what the chooser says, as that there is none, is the
app's `chooser_note`. Chosen as the source, a
wallpaper is an empty path until one is set, which `UiConfig` takes as none
chosen yet: the theme shows meanwhile. A seed is offered with the `material` feature, a
wallpaper with `wallpaper`. The panel fills the width it is given, wrapping
its options, as in a quick-settings panel; the app scrolls it.

```rust
use styletto::components::appearance::{appearance, mode_picker, theme_picker};

let config = create_signal(UiConfig::default()); // or as the app loaded it
appearance(config)
    .families(families)            // or left out: installed_families()
    .on_pick_wallpaper(move || chooser.send(()))
    .chooser_note(note);           // what the app's chooser said, if anything

// A first-start step: only the theme and its mode.
container()
    .child(mode_picker(config))
    .child(theme_picker(config));
```

A preset's card sets its side's accent with `UiConfig::set_accent(light,
name)`, which writes as little as keeps both sides as they show: no key
while each shows its flavour's own, `accent` while both show the same one,
and `dark_accent` or `light_accent` for a side whose accent differs;
`set_theme(name)` picks a theme in its own flavours and accents. A field to type in (a colour, the seed) follows a
change made to the config elsewhere, but not while it has the focus, so the
text never moves under the cursor; it catches up once it is left, over an
edit not finished.

`Source::of(&config)` tells where a config's colours come from and
`source.apply(&mut config, &wallpaper_colors)` switches it, leaving out
what the source before had set but the theme chosen, to go back to; it
starts from what shows, a wallpaper as the colours read from it (the theme
picker hands it those of `wallpaper::picture`). `MODES`, `DENSITIES`, `SHAPES`, `MATERIALS`, `MOTIONS`,
`VARIANTS`, `CONTRASTS` and `SOURCES` list each choice by the English name
a control shows; it shows it in the app's language, by its key in
`words::KEYS` (`styletto-mode-light`, `styletto-density-compact`).

## Translations

Every word a component shows (the appearance controls' names, choices,
notes, placeholders and sentences) is asked for by a key of `words::KEYS`,
which lists each with its English: `("styletto-mode-light", "Light")`.
Components write no English of their own. `provide_translations(translate)`
gives the components built from there on the app's words, as `provide_ui`
gives them a `Ui`, as a context of its own: `translate(key, args)` gives the
words of `key` in the app's language, with its arguments filled in, or
`None`, and `None`, or no translator at all, shows the English of `KEYS`.

Each word is asked for where it is drawn, inside the closure of its text,
so a translator that reads a signal, the app's language, puts a new
language in place: nothing is built again, and whatever is open, typed or
scrolled stays so, as with a new palette.

A key is `styletto-` and what it names (`styletto-setting-density`,
`styletto-note-system-wallpaper-dark`). A sentence is whole, one key per
case, never built of pieces: the mode's note is a key for each of who
tells the side (the system, no one, the mode), what shows it and which
side, "System: the wallpaper's dark colours" one and "Showing the seed's
light colours" another, so a language with cases, or a backend that can't
select, still reads. An argument is a name only, written as Fluent writes
it, `{ $name }`: a theme's and a flavour's
(`System: { $theme } { $flavour }`,
`{ $theme } has no light flavour: the dark one shows instead.`). Names are
never translated: themes, flavours, accents, font families, the
colours of the config file, and what is typed.

Each line of `KEYS` is a Fluent message as it stands, so an app on Fluent
passes the key through and its arguments as `FluentArgs`:

```rust
use fluent::{FluentArgs, FluentBundle};
use styletto::provide_translations;

// Each bundle is built with `bundle.set_use_isolating(false)`: else Fluent
// wraps every argument in U+2068 and U+2069, which a font may draw as boxes,
// and a word no longer matches its English.
provide_translations(move |key, args| {
    let bundle = &bundles[language.get()]; // the app's own, by language
    let message = bundle.get_message(key)?;
    let mut fluent = FluentArgs::new();
    for (name, value) in args {
        fluent.set(*name, *value);
    }
    let mut errors = Vec::new();
    Some(bundle.format_pattern(message.value()?, Some(&fluent), &mut errors).into_owned())
});
```

gettext, or a map, fits the same way: the key is the message id, and
`words::fill(text, args)` fills in each `{ $name }` the translation has
(`{$name}` too), as styletto does its English, in one pass, leaving a
placeholder it has no value for as it is:
`provide_translations(move |key, args| Some(words::fill(map.get(key)?, args)))`. A test of the
app's own checks its catalogs against `KEYS`, the way its own words are
checked, and the English of `KEYS` writes the catalog to start from:

```rust
#[test]
fn every_catalog_has_styletto_s_words() {
    for (language, bundle) in &bundles {
        for (key, _) in styletto::words::KEYS {
            assert!(bundle.has_message(key), "{language} lacks {key}");
        }
    }
}

// en.ftl, as styletto writes it.
for (key, english) in styletto::words::KEYS {
    println!("{key} = {english}");
}
```

The public API only grows: a key is never taken away, nor are its arguments
changed, and a new one shows in English until the app's catalog has it.

## Licence

MIT, see [LICENSE](LICENSE). The icons in [`icons/`](icons) are Lucide's,
under its own licence: see [`icons/LICENSE`](icons/LICENSE).
