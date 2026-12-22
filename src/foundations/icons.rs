//! Lucide line icons, from the SVG files in `icons/`, drawn white and tinted.

use std::cell::RefCell;
use std::collections::HashMap;

use guido::prelude::*;

use crate::foundations::motion;
use crate::foundations::tokens::{self, IconSize, TileSize, tile};
use crate::foundations::typography::Typeset;

/// Declares [`Icon`] from its variants, the Lucide file each draws and its
/// optical factor, if any (`@ WIDE` or `@ WIDEST`, as `tools/optical.sh`
/// measures it; one for a family).
macro_rules! icons {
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
            /// correction for a glyph as wide as Lucide's grid and low,
            /// which reads a size smaller than the rest in a row (the rule
            /// is `tools/optical.sh`'s).
            pub(crate) fn optical(self) -> f32 {
                match self {
                    $(Icon::$name => 1.0 $(* $factor)?,)*
                }
            }
        }
    };
}

icons! {
    AlarmClock => "alarm-clock",
    AppWindow => "app-window" @ WIDE,
    ArrowDown => "arrow-down",
    ArrowRight => "arrow-right",
    ArrowUp => "arrow-up",
    AudioLines => "audio-lines",
    // A family keeps one factor, so a level's icon doesn't change size as
    // it changes, whatever a narrower member measures: the batteries',
    // the volume icons', the Wi-Fi ones', the eye and the eye shut; a
    // device's charge its device's.
    Battery => "battery" @ WIDEST,
    BatteryCharging => "battery-charging" @ WIDEST,
    BatteryFull => "battery-full" @ WIDEST,
    BatteryLow => "battery-low" @ WIDEST,
    BatteryMedium => "battery-medium" @ WIDEST,
    BatteryPlus => "battery-plus" @ WIDEST,
    BatteryWarning => "battery-warning" @ WIDEST,
    Bell => "bell",
    BellDot => "bell-dot",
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
    Car => "car" @ WIDEST,
    Cast => "cast" @ WIDE,
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    CircleAlert => "circle-alert",
    Clipboard => "clipboard",
    Clock => "clock",
    // Unlike the other weather icons, which stand taller: one size for all.
    Cloud => "cloud",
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
    Ear => "ear",
    EthernetPort => "ethernet-port" @ WIDE,
    Eye => "eye" @ WIDE,
    EyeOff => "eye-off" @ WIDE,
    File => "file",
    Fingerprint => "fingerprint",
    Folder => "folder",
    Gamepad => "gamepad" @ WIDEST,
    GamepadBattery => "gamepad" @ WIDEST,
    GamepadBatteryFull => "gamepad" @ WIDEST,
    GamepadBatteryLow => "gamepad" @ WIDEST,
    GamepadBatteryMedium => "gamepad" @ WIDEST,
    Gauge => "gauge" @ WIDE,
    Globe => "globe",
    Grid => "layout-grid",
    HardDrive => "hard-drive" @ WIDE,
    Headphones => "headphones",
    HeadphonesBattery => "headphones",
    HeadphonesBatteryFull => "headphones",
    HeadphonesBatteryLow => "headphones",
    HeadphonesBatteryMedium => "headphones",
    Headset => "headset",
    HeadsetBattery => "headset",
    HeadsetBatteryFull => "headset",
    HeadsetBatteryLow => "headset",
    HeadsetBatteryMedium => "headset",
    HeartPulse => "heart-pulse",
    Hourglass => "hourglass",
    Image => "image",
    Keyboard => "keyboard" @ WIDE,
    KeyboardBattery => "keyboard" @ WIDE,
    KeyboardBatteryFull => "keyboard" @ WIDE,
    KeyboardBatteryLow => "keyboard" @ WIDE,
    KeyboardBatteryMedium => "keyboard" @ WIDE,
    Leaf => "leaf",
    Lightbulb => "lightbulb",
    LightbulbOff => "lightbulb-off",
    Lock => "lock",
    LogOut => "log-out",
    MemoryStick => "memory-stick" @ WIDEST,
    Mic => "mic",
    MicOff => "mic-off",
    Minus => "minus",
    Monitor => "monitor",
    Moon => "moon",
    Mouse => "mouse",
    MouseBattery => "mouse",
    MouseBatteryFull => "mouse",
    MouseBatteryLow => "mouse",
    MouseBatteryMedium => "mouse",
    Music => "music",
    Network => "network",
    NumLock => "numbers",
    Package => "package",
    PackageCheck => "package-check",
    PackagePlus => "package-plus",
    PackageX => "package-x",
    Pause => "pause",
    Phone => "phone",
    Plane => "plane",
    PlaneOff => "plane-off",
    Play => "play",
    Plus => "plus",
    Power => "power",
    QrCode => "qr-code",
    Radio => "radio" @ WIDE,
    Refresh => "rotate-cw",
    Repeat => "repeat",
    ScreenShare => "screen-share",
    ScrollLock => "arrow-down-to-line",
    Search => "search",
    Settings => "settings-2",
    Shield => "shield",
    SkipBack => "skip-back" @ WIDE,
    SkipForward => "skip-forward" @ WIDE,
    Snowflake => "snowflake",
    Speaker => "speaker",
    // Lucide's `timer` draws a stopwatch: a countdown is `Hourglass`.
    Stopwatch => "timer",
    Sun => "sun",
    Thermometer => "thermometer",
    Trash => "trash",
    Tv => "tv",
    Usb => "usb",
    User => "user-round",
    Volume => "volume-2" @ WIDE,
    VolumeLow => "volume-1" @ WIDE,
    VolumeOff => "volume-x" @ WIDE,
    VolumeZero => "volume" @ WIDE,
    Vpn => "shield-lock",
    Webcam => "webcam",
    Wifi => "wifi" @ WIDE,
    WifiHigh => "wifi-high" @ WIDE,
    WifiLock => "wifi-lock" @ WIDE,
    WifiLockHigh => "wifi-lock" @ WIDE,
    WifiLockLow => "wifi-lock" @ WIDE,
    WifiLockZero => "wifi-lock" @ WIDE,
    WifiLow => "wifi-low" @ WIDE,
    WifiOff => "wifi-off" @ WIDE,
    WifiZero => "wifi-zero" @ WIDE,
    Wind => "wind" @ WIDE,
    X => "x",
    Zap => "zap",
}

/// How much larger than its box a wide glyph a little low is drawn, as
/// Wi-Fi ([`Icon`]'s optical correction, by `tools/optical.sh`'s rule). The
/// factors are an eighth and a quarter, as Guido rasterises an SVG at its
/// scale rounded to a quarter: at 1.3 a battery came out a little soft.
const WIDE: f32 = 1.125;
/// How much larger a wide glyph lower still is drawn, as a battery.
const WIDEST: f32 = 1.25;

/// Where a path of Lucide's starts (it writes one a line): its first point,
/// how an arc is known in `wifi` and in `wifi-lock`, which cuts it short
/// for the lock.
fn start(line: &str) -> Option<&str> {
    let d = line.split_once(r#"<path d=""#)?.1;
    let end = 1 + d.get(1..)?.find(|c: char| c.is_ascii_alphabetic())?;
    Some(&d[..end])
}

/// The width of a device's charge bar on Lucide's 24 grid: 2 px in a 20 px
/// box, a little heavier than the stroke beside it so it reads as a level.
const BAR: f32 = 2.4;
/// Between a device, cut short on the right, and its bar.
const BAR_GAP: f32 = 2.0;
/// Where Lucide's ink ends on the right of its grid.
const INK_END: f32 = 23.0;

/// The devices with a charge: each with its ink on Lucide's grid, its
/// stroke included, as `tools/optical.sh` prints it (width, height, and
/// from where on the left and the top), and its icons empty, a third full,
/// two thirds and full, a battery's steps.
const CHARGED: [(Icon, [f32; 4], [Icon; 4]); 5] = [
    (
        Icon::Gamepad,
        [22.0, 14.0, 1.0, 5.0],
        [
            Icon::GamepadBattery,
            Icon::GamepadBatteryLow,
            Icon::GamepadBatteryMedium,
            Icon::GamepadBatteryFull,
        ],
    ),
    (
        Icon::Headphones,
        [20.0, 20.0, 2.0, 2.0],
        [
            Icon::HeadphonesBattery,
            Icon::HeadphonesBatteryLow,
            Icon::HeadphonesBatteryMedium,
            Icon::HeadphonesBatteryFull,
        ],
    ),
    (
        Icon::Headset,
        [20.0, 22.0, 2.0, 1.0],
        [
            Icon::HeadsetBattery,
            Icon::HeadsetBatteryLow,
            Icon::HeadsetBatteryMedium,
            Icon::HeadsetBatteryFull,
        ],
    ),
    (
        Icon::Keyboard,
        [22.0, 18.0, 1.0, 3.0],
        [
            Icon::KeyboardBattery,
            Icon::KeyboardBatteryLow,
            Icon::KeyboardBatteryMedium,
            Icon::KeyboardBatteryFull,
        ],
    ),
    (
        Icon::Mouse,
        [16.0, 22.0, 4.0, 1.0],
        [
            Icon::MouseBattery,
            Icon::MouseBatteryLow,
            Icon::MouseBatteryMedium,
            Icon::MouseBatteryFull,
        ],
    ),
];

impl Icon {
    /// Its SVG, and for an icon that shows a level by leaving parts of its
    /// shape out, the parts it leaves out at [`opacity::UNREACHED`]: a
    /// Wi-Fi signal's lower levels are drawn on `wifi`, a secured one's on
    /// `wifi-lock`, with the outer arcs the level lacks faint, so every
    /// level fills the same box. A battery's or a volume's keep their
    /// outline and need none. A device's charge is drawn by
    /// [`charged`](Self::charged).
    ///
    /// [`opacity::UNREACHED`]: tokens::opacity::UNREACHED
    fn drawn(self) -> String {
        if let Some((ink, charge)) = self.charge() {
            return self.charged(ink, charge);
        }
        // The whole glyph a level is drawn on, and the Wi-Fi level it shows.
        let (whole, level) = match self {
            Icon::WifiZero | Icon::WifiLow | Icon::WifiHigh => (Icon::Wifi, self),
            Icon::WifiLockZero => (Icon::WifiLock, Icon::WifiZero),
            Icon::WifiLockLow => (Icon::WifiLock, Icon::WifiLow),
            Icon::WifiLockHigh => (Icon::WifiLock, Icon::WifiHigh),
            _ => return self.svg().to_string(),
        };
        let starts = |icon: Icon| icon.svg().lines().filter_map(start).collect::<Vec<_>>();
        let shown = starts(level);
        let lacked: Vec<&str> = starts(Icon::Wifi)
            .into_iter()
            .filter(|arc| !shown.contains(arc))
            .collect();
        let faint = format!(r#"<path stroke-opacity="{}" "#, tokens::opacity::UNREACHED);
        whole
            .svg()
            .lines()
            .map(|line| match start(line) {
                Some(arc) if lacked.contains(&arc) => line.replacen("<path ", &faint, 1),
                _ => line.to_string(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// For a device's charge, the device's ink (as in [`CHARGED`]) and how
    /// full its bar is, from 0 to 1.
    fn charge(self) -> Option<([f32; 4], f32)> {
        CHARGED.iter().find_map(|&(_, ink, steps)| {
            let step = steps.iter().position(|&icon| icon == self)?;
            Some((ink, step as f32 / 3.0))
        })
    }

    /// A device with its charge, in the same 24 grid as every icon: its
    /// file's device, and on the right a bar as tall as it, faint as a
    /// Wi-Fi's missing arcs and filled from the foot to `charge`. A device
    /// narrow enough moves right, to stand `BAR_GAP` from the bar; a wider
    /// one moves to the grid's left edge and is cut short `BAR_GAP` from
    /// it. The bar's width is kept whatever the
    /// [`optical`](Self::optical) factor, which draws it larger.
    fn charged(self, [wide, height, left, top]: [f32; 4], charge: f32) -> String {
        let svg = self.svg();
        let open = svg
            .find("<svg")
            .and_then(|at| svg[at..].find('>').map(|end| at + end + 1));
        let (Some(open), Some(close)) = (open, svg.rfind("</svg>")) else {
            return svg.to_string();
        };
        let width = BAR / self.optical();
        let bar = INK_END - width;
        let cut = bar - BAR_GAP;
        let shift = if wide <= cut - 1.0 {
            cut - (left + wide)
        } else {
            1.0 - left
        };
        let foot = top + height;
        let filled = height * charge;
        let round = width / 2.0;
        let faint = tokens::opacity::UNREACHED;
        let mut drawn = format!(
            r#"{head}<defs><clipPath id="cut"><rect width="{cut}" height="24"/></clipPath></defs><g clip-path="url(#cut)"><g transform="translate({shift} 0)">{body}</g></g><rect x="{bar}" y="{top}" width="{width}" height="{height}" rx="{round}" fill="currentColor" fill-opacity="{faint}" stroke="none"/>"#,
            head = &svg[..open],
            body = &svg[open..close],
        );
        if filled > 0.0 {
            drawn += &format!(
                r#"<rect x="{bar}" y="{y}" width="{width}" height="{filled}" rx="{round}" fill="currentColor" stroke="none"/>"#,
                y = foot - filled,
            );
        }
        drawn + "</svg>"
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
/// A wide glyph, as a battery or Wi-Fi, is drawn a little larger, so in a
/// row it looks as big as the others: its box is wider by as much, so the
/// gaps beside it stay even, and as tall as `size`, so a row keeps its
/// height; the drawing runs a little past it above and below.
pub fn icon<M1, M2>(
    kind: impl IntoSignal<Icon, M1>,
    size: f32,
    color: impl IntoSignal<Color, M2>,
) -> Container {
    let kind = kind.into_signal();
    // The scale is the drawing's, inside: the box given back takes a
    // caller's own scale or pointer handler as any box does.
    container()
        .width(move || size * kind.get().optical())
        .height(size)
        .child(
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
    use super::{BAR, CHARGED, Icon};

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
        // Of `wifi`'s three arcs and its dot, each lacks what it leaves out;
        // the same arcs of `wifi-lock`, whose lock stays whole.
        for (open, locked, lacked) in [
            (Icon::WifiZero, Icon::WifiLockZero, 3),
            (Icon::WifiLow, Icon::WifiLockLow, 2),
            (Icon::WifiHigh, Icon::WifiLockHigh, 1),
        ] {
            assert_eq!(faint(open), lacked, "{open:?}");
            assert_eq!(faint(locked), lacked, "{locked:?}");
            // Every path of the whole glyph, once.
            assert_eq!(open.drawn().matches("<path").count(), 4, "{open:?}");
            assert_eq!(
                locked.drawn().matches("<path").count(),
                Icon::WifiLock.svg().matches("<path").count(),
                "{locked:?}"
            );
        }
        for icon in [
            Icon::Wifi,
            Icon::WifiLock,
            Icon::WifiOff,
            Icon::BatteryLow,
            Icon::VolumeLow,
        ] {
            assert_eq!(icon.drawn(), icon.svg(), "{icon:?}");
        }
    }

    #[test]
    fn a_devices_charge_is_the_device_cut_short_and_a_bar() {
        for (device, _, steps) in CHARGED {
            for (step, icon) in steps.into_iter().enumerate() {
                let drawn = icon.drawn();
                // Its device's drawing, every shape of it, under the cut.
                assert!(drawn.contains(r#"clip-path="url(#cut)""#), "{icon:?}");
                let shapes = device.svg().lines().map(str::trim);
                for shape in shapes.filter(|line| line.ends_with("/>")) {
                    assert!(drawn.contains(shape), "{icon:?}: {shape}");
                }
                // The track, and the fill once there is charge.
                let bars = drawn.matches(r#"stroke="none""#).count();
                assert_eq!(bars, if step == 0 { 1 } else { 2 }, "{icon:?}");
                // In its device's family; drawn larger, its bar narrower on
                // the grid, as wide once drawn.
                assert_eq!(icon.optical(), device.optical(), "{icon:?}");
                let width = format!(r#"width="{}""#, BAR / device.optical());
                assert!(drawn.contains(&width), "{icon:?}");
            }
        }
    }

    #[test]
    fn a_wide_icon_is_drawn_larger_with_a_stroke_as_heavy() {
        assert_eq!(Icon::BatteryFull.optical(), 1.25);
        assert_eq!(Icon::Wifi.optical(), 1.125);
        assert_eq!(Icon::Mic.optical(), 1.0);
        // A pair that swaps for each other keeps one size.
        assert_eq!(Icon::Eye.optical(), Icon::EyeOff.optical());
        assert_eq!(Icon::Cloud.optical(), Icon::CloudRain.optical());

        // Scaled up, its stroke is thinned to weigh as Lucide's 2 does; an
        // icon drawn at its box keeps it.
        assert!(
            Icon::BatteryFull
                .prepared()
                .contains(r#"stroke-width="1.6""#)
        );
        assert!(
            Icon::Wifi
                .prepared()
                .contains(r#"stroke-width="1.7777778""#)
        );
        assert!(Icon::Mic.prepared().contains(r#"stroke-width="2""#));
        // Every icon drawn larger has the stroke there is to thin.
        for &icon in Icon::ALL {
            if icon.optical() != 1.0 {
                assert!(icon.drawn().contains(r#"stroke-width="2""#), "{icon:?}");
            }
        }
    }
}
