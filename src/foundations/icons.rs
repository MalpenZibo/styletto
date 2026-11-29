//! Lucide line icons, from the SVG files in `icons/`, drawn white and tinted.

use std::cell::RefCell;
use std::collections::HashMap;

use guido::prelude::*;

use crate::foundations::motion;
use crate::foundations::tokens::{self, IconSize, TileSize, tile};
use crate::foundations::typography::Typeset;

/// Declares [`Icon`] from its variants, the Lucide file each draws and,
/// for a glyph as wide as the grid and low, the optical factor it is drawn
/// larger by (`@ WIDE` or `@ WIDEST`; `tools/optical.sh` measures a file
/// and says which).
macro_rules! icons {
    (@factor) => { 1.0 };
    (@factor $factor:ident) => { $factor };
    ($($name:ident => $file:literal $(@ $factor:ident)?,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($name,)*
        }

        impl Icon {
            pub const ALL: &[Icon] = &[$(Icon::$name,)*];

            fn svg(self) -> &'static str {
                match self {
                    $(Icon::$name => include_str!(concat!("../../icons/", $file, ".svg")),)*
                }
            }

            /// How much larger than its box it is drawn: an optical
            /// correction for the glyphs as wide as Lucide's live area and
            /// low, which read a size smaller than the rest in a row. A
            /// battery is 22 by 14 of the 24 grid, Wi-Fi 22 by 17, a
            /// microphone 16 by 22. A family keeps one factor, so a level's
            /// icons don't change size as it changes.
            fn optical(self) -> f32 {
                match self {
                    $(Icon::$name => icons!(@factor $($factor)?),)*
                }
            }
        }
    };
}

icons! {
    ArrowDown => "arrow-down",
    ArrowRight => "arrow-right",
    ArrowUp => "arrow-up",
    Battery => "battery" @ WIDEST,
    BatteryCharging => "battery-charging" @ WIDEST,
    BatteryFull => "battery-full" @ WIDEST,
    BatteryLow => "battery-low" @ WIDEST,
    BatteryMedium => "battery-medium" @ WIDEST,
    BatteryWarning => "battery-warning" @ WIDEST,
    Bell => "bell",
    BellOff => "bell-off",
    Bluetooth => "bluetooth",
    BluetoothConnected => "bluetooth-connected",
    BluetoothOff => "bluetooth-off",
    BluetoothSearching => "bluetooth-searching",
    Cable => "cable",
    Calculator => "calculator",
    Calendar => "calendar",
    Camera => "video" @ WIDEST,
    CapsLock => "arrow-big-up-dash",
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    Clipboard => "clipboard",
    Cloud => "cloud" @ WIDE,
    CloudDrizzle => "cloud-drizzle",
    CloudFog => "cloud-fog",
    CloudLightning => "cloud-lightning",
    CloudMoon => "cloud-moon",
    CloudRain => "cloud-rain",
    CloudSnow => "cloud-snow",
    CloudSun => "cloud-sun",
    Coffee => "coffee",
    Cpu => "cpu",
    Download => "download",
    Droplet => "droplet",
    EthernetPort => "ethernet-port" @ WIDE,
    Eye => "eye" @ WIDE,
    EyeOff => "eye-off",
    File => "file",
    Fingerprint => "fingerprint",
    Folder => "folder",
    Gamepad => "gamepad" @ WIDEST,
    Gauge => "gauge" @ WIDE,
    Globe => "globe",
    Grid => "layout-grid",
    HardDrive => "hard-drive" @ WIDE,
    Headphones => "headphones",
    Headset => "headset",
    Image => "image",
    Keyboard => "keyboard" @ WIDE,
    Leaf => "leaf",
    Lock => "lock",
    LogOut => "log-out",
    MemoryStick => "memory-stick" @ WIDEST,
    Mic => "mic",
    MicOff => "mic-off",
    Minus => "minus",
    Monitor => "monitor",
    Moon => "moon",
    Mouse => "mouse",
    Music => "music",
    Package => "package",
    Pause => "pause",
    Plane => "plane",
    Play => "play",
    Plus => "plus",
    Power => "power",
    Refresh => "rotate-cw",
    Search => "search",
    Settings => "settings-2",
    Shield => "shield",
    SkipBack => "skip-back" @ WIDE,
    SkipForward => "skip-forward" @ WIDE,
    Snowflake => "snowflake",
    Speaker => "speaker",
    Sun => "sun",
    Thermometer => "thermometer",
    Tv => "tv",
    Usb => "usb",
    User => "user-round",
    Volume => "volume-2" @ WIDE,
    VolumeLow => "volume-1" @ WIDE,
    VolumeOff => "volume-x" @ WIDE,
    VolumeZero => "volume" @ WIDE,
    Vpn => "shield-lock",
    Wifi => "wifi" @ WIDE,
    WifiHigh => "wifi-high" @ WIDE,
    WifiLow => "wifi-low" @ WIDE,
    WifiOff => "wifi-off" @ WIDE,
    WifiZero => "wifi-zero" @ WIDE,
    Wind => "wind" @ WIDE,
    X => "x",
    Zap => "zap",
}

/// How much larger than its box a glyph as wide as the grid and 16 to 18
/// high is drawn, as Wi-Fi ([`Icon`]'s optical correction). The factors are
/// an eighth and a quarter: Guido rasterises an SVG at its scale rounded to
/// a quarter, and a box of an even size moves by whole pixels.
const WIDE: f32 = 1.125;
/// How much larger one 15 high or lower is drawn, as a battery.
const WIDEST: f32 = 1.25;

impl Icon {
    /// Its SVG, and for an icon that shows a level by leaving parts of its
    /// shape out, the parts it leaves out at [`opacity::UNREACHED`]: a
    /// Wi-Fi signal's lower levels drop the outer arcs of `wifi`, in
    /// Lucide's same frame, so every level fills the same box. A battery's
    /// or a volume's keep their outline and need none.
    ///
    /// [`opacity::UNREACHED`]: tokens::opacity::UNREACHED
    fn drawn(self) -> String {
        let own = self.svg();
        let whole = match self {
            Icon::WifiZero | Icon::WifiLow | Icon::WifiHigh => Icon::Wifi.svg(),
            _ => return own.to_string(),
        };
        // Lucide writes a path a line: the whole glyph's that this one lacks.
        let faint = format!(r#"<path stroke-opacity="{}" "#, tokens::opacity::UNREACHED);
        let lacked: String = whole
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("<path ") && !own.contains(line))
            .map(|line| line.replacen("<path ", &faint, 1) + "\n")
            .collect();
        own.replacen("</svg>", &(lacked + "</svg>"), 1)
    }

    /// The SVG handed to Guido: [`drawn`](Self::drawn), white so a tint
    /// gives it any colour, its stroke thinned by its [`optical`]
    /// factor so it weighs as much as its neighbours' once scaled up.
    ///
    /// [`optical`]: Self::optical
    fn prepared(self) -> String {
        // Lucide strokes every icon 2 wide; an unscaled one keeps "2".
        let stroke = format!(r#"stroke-width="{}""#, 2.0 / self.optical());
        self.drawn()
            .replace("currentColor", "white")
            .replace(r#"stroke-width="2""#, &stroke)
    }

    /// One source per icon, so every use shares one texture.
    fn source(self) -> ImageSource {
        thread_local! {
            static SOURCES: RefCell<HashMap<Icon, ImageSource>> = RefCell::default();
        }
        SOURCES.with_borrow_mut(|sources| {
            sources
                .entry(self)
                .or_insert_with(|| ImageSource::SvgBytes(self.prepared().into_bytes().into()))
                .clone()
        })
    }
}

/// `kind` drawn `size` square in `color`: a value, a signal or a closure,
/// easing into a new one at [`motion::color`], as text does.
///
/// A wide glyph, as a battery or Wi-Fi, is drawn a little larger than its
/// box, about its centre, so in a row it looks as big as the others; the
/// box, and so the layout and what takes the pointer, stay `size`. It runs
/// past the box sideways, into the gap beside it.
pub fn icon<M1, M2>(
    kind: impl IntoSignal<Icon, M1>,
    size: f32,
    color: impl IntoSignal<Color, M2>,
) -> Container {
    let kind = kind.into_signal();
    // The correction is the drawing's, inside: the box given back takes a
    // caller's own scale or pointer handler as any box does.
    container().width(size).height(size).child(
        container()
            .width(fill())
            .height(fill())
            .scale(move || Scale::uniform(kind.get().optical()))
            .child(image(move || kind.get().source()).tint(motion::eased_color(color))),
    )
}

/// An icon that turns while something runs.
#[component]
pub fn spinning(
    #[prop(required)] icon: Icon,
    #[prop(default = tokens::icon::SMALL)] size: IconSize,
    color: Color,
) -> impl Widget {
    turning().child(self::icon(icon, size.get_untracked().px(), color))
}

/// A container turning about its centre, a turn each [`motion::SPIN_MS`],
/// for as long as it shows.
pub(crate) fn turning() -> Container {
    let turn = Keyframes::new(motion::SPIN_MS)
        .at(0.0, 0.0)
        .at(1.0, 360.0)
        .repeat(Repeat::Forever);
    container().pivot(Pivot::CENTER).rotate(0.0.timeline(turn))
}

/// A name's first letter on a tile, for what has no icon.
#[component]
pub fn initial(
    #[prop(required)] name: String,
    #[prop(default = tile::MEDIUM)] size: TileSize,
) -> impl Widget {
    let t = crate::look();
    let tile = size.get_untracked();
    let size = tile.px();
    let letter = move || {
        name.get()
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string()
    };
    container()
        .width(size)
        .height(size)
        .corners(tile.radius().corners())
        .background(t.eased(|c| c.surface2))
        .layout(Flex::column().center())
        .child(
            text(letter)
                .typeset(tile.letter())
                .color(t.eased(|c| c.sub))
                .nowrap(),
        )
}

/// An image in a square.
#[component]
pub fn picture(
    source: Option<ImageSource>,
    #[prop(default = tile::MEDIUM)] size: TileSize,
    /// What shows while there is no source.
    #[prop(slot)]
    fallback: (),
) -> impl Widget {
    let size = size.get_untracked().px();
    match source.get_untracked() {
        Some(source) => container()
            .width(size)
            .height(size)
            .child(image(source).content_fit(ContentFit::Contain)),
        None => container().children(fallback),
    }
}

/// An image covering a squircle: a cover, a notification's picture.
#[component]
pub fn artwork(
    source: Option<ImageSource>,
    #[prop(default = tile::MEDIUM)] size: TileSize,
    /// What shows while there is no source.
    #[prop(slot)]
    fallback: (),
) -> impl Widget {
    let tile = size.get_untracked();
    let size = tile.px();
    match source.get_untracked() {
        Some(source) => container()
            .width(size)
            .height(size)
            .corners(tile.radius().corners())
            .overflow(Overflow::Hidden)
            .child(image(source).content_fit(ContentFit::Cover)),
        None => container().children(fallback),
    }
}

#[cfg(test)]
mod tests {
    use super::Icon;

    #[test]
    fn every_icon_is_a_lucide_line_icon() {
        for icon in Icon::ALL {
            let svg = icon.svg();
            assert!(svg.contains(r#"viewBox="0 0 24 24""#), "{icon:?}");
            assert!(svg.contains(r#"stroke="currentColor""#), "{icon:?}");
        }
    }

    #[test]
    fn a_partial_signal_is_drawn_with_the_arcs_it_lacks_faint() {
        let faint = |icon: Icon| icon.drawn().matches("stroke-opacity").count();
        // Of `wifi`'s three arcs and its dot, each lacks what it leaves out.
        assert_eq!(faint(Icon::WifiZero), 3);
        assert_eq!(faint(Icon::WifiLow), 2);
        assert_eq!(faint(Icon::WifiHigh), 1);
        for icon in [Icon::WifiLow, Icon::WifiHigh, Icon::WifiZero] {
            // Every path of the whole glyph, once.
            assert_eq!(icon.drawn().matches("<path").count(), 4, "{icon:?}");
        }
        for icon in [Icon::Wifi, Icon::WifiOff, Icon::BatteryLow, Icon::VolumeLow] {
            assert_eq!(icon.drawn(), icon.svg(), "{icon:?}");
        }
    }

    #[test]
    fn a_wide_icon_is_drawn_larger_with_a_stroke_as_heavy() {
        // A family keeps one factor, so a level's icons stay one size.
        let families = [
            &[
                Icon::Wifi,
                Icon::WifiHigh,
                Icon::WifiLow,
                Icon::WifiZero,
                Icon::WifiOff,
            ][..],
            &[
                Icon::Volume,
                Icon::VolumeLow,
                Icon::VolumeZero,
                Icon::VolumeOff,
            ],
            &[
                Icon::Battery,
                Icon::BatteryLow,
                Icon::BatteryMedium,
                Icon::BatteryFull,
                Icon::BatteryCharging,
                Icon::BatteryWarning,
            ],
        ];
        for family in families {
            assert!(family[0].optical() > 1.0, "{family:?}");
            assert!(
                family
                    .iter()
                    .all(|icon| icon.optical() == family[0].optical())
            );
        }
        assert!(Icon::BatteryFull.optical() > Icon::Wifi.optical());
        assert_eq!(Icon::Mic.optical(), 1.0);

        // Scaled up, its stroke is thinned to weigh as Lucide's 2 does; an
        // icon drawn at its box keeps it.
        for &icon in Icon::ALL {
            let svg = icon.prepared();
            let stroke = format!(r#"stroke-width="{}""#, 2.0 / icon.optical());
            assert!(svg.contains(&stroke), "{icon:?}");
        }
        assert!(!Icon::BatteryFull.prepared().contains(r#"stroke-width="2""#));
    }
}
