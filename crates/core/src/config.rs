//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::{Color, Palette};
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// The small buttons of quick settings.
    Tile { Quiet, Dark, Screenshot, Picker, NightLight, Focus, Cast, Accessibility, Clipboard, ShowDesktop, Lock, Sleep }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(
    /// The room between the islands, and from them to the edge of the screen.
    Spacing { Normal, Tight, Wide }
);
impl Spacing {
    pub fn gap(self) -> f32 {
        match self {
            Spacing::Tight => 3.0,
            Spacing::Normal => 8.0,
            Spacing::Wide => 14.0,
        }
    }
}
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
    Settings,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
        Island::Settings,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
    /// The round buttons stay round.
    pub fn stretches(self) -> bool {
        !matches!(self, Island::Settings | Island::ShowDesktop)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub quick: QuickCfg,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.1 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    /// `#rrggbb`; empty follows the accent and the theme.
    pub background: String,
    pub text: String,
    /// The box one searches in.
    pub search: String,
    pub search_text: String,
    /// The blinking line in fields; empty follows the accent.
    pub caret: String,
    /// The colours that made way for others, as `Colours`; an older file has fewer.
    pub mine: Vec<String>,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
    /// Colours kept under a name.
    pub profiles: Vec<Profile>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    /// As `Colours`; an older file has fewer.
    pub colours: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub spacing: Spacing,
    pub order: Vec<Island>,
    /// Where islands were put by hand: the middle of each, as a part of the width of the screen. Empty: one row in the middle.
    pub places: BTreeMap<Island, f32>,
    /// Islands made longer than what is in them, as a part of the width of the screen.
    pub widths: BTreeMap<Island, f32>,
    /// The button for the settings was put on the bar of an older file, once. Whoever takes it off keeps it off.
    #[serde(default)]
    pub settings_offered: bool,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickCfg {
    /// In the order they are shown.
    pub tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            background: String::new(),
            text: String::new(),
            search: String::new(),
            search_text: String::new(),
            caret: String::new(),
            mine: vec![],
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
            profiles: vec![],
        }
    }
}
/// Accent, background, text, search box, the text in it and the caret, the way `Look` keeps them.
pub type Colours = [String; 6];
/// Colour schemes many know from their editors. Names of their own, so nothing to translate. The caret takes the accent.
pub const SCHEMES: [(&str, [&str; 6]); 6] = [
    ("Nord", ["#88c0d0", "#2e3440", "#eceff4", "#434c5e", "#eceff4", ""]),
    ("Dracula", ["#bd93f9", "#282a36", "#f8f8f2", "#44475a", "#f8f8f2", ""]),
    ("Gruvbox", ["#fe8019", "#282828", "#ebdbb2", "#3c3836", "#fbf1c7", ""]),
    ("Catppuccin", ["#cba6f7", "#1e1e2e", "#cdd6f4", "#313244", "#cdd6f4", ""]),
    ("Rosé Pine", ["#ebbcba", "#191724", "#e0def4", "#26233a", "#e0def4", ""]),
    ("Solarized", ["#268bd2", "#fdf6e3", "#073642", "#eee8d5", "#073642", ""]),
];
/// Whether these are colours, filled up with those that came with a later version.
fn repair_colours(v: &mut Vec<String>) -> bool {
    let good = !v.is_empty() && v.iter().enumerate().all(|(i, c)| c.is_empty() || Color::parse(c).is_some() || i == 0 && c == "windows");
    v.resize(Colours::default().len(), String::new());
    good
}
impl Look {
    pub const TINT_MIN: f32 = 0.1;
    pub const TINT_MAX: f32 = 0.95;
    pub fn colours(&self) -> Colours {
        [&self.accent, &self.background, &self.text, &self.search, &self.search_text, &self.caret].map(String::clone)
    }
    /// The set somebody put together: the one that made way, or else the one in use.
    pub fn own_colours(&self) -> Option<Colours> {
        self.mine.clone().try_into().ok().or_else(|| Some(self.colours()).filter(|c| self.is_own(c)))
    }
    /// Whether somebody put them together and they are not kept under a name yet.
    fn is_own(&self, c: &Colours) -> bool {
        c.iter().any(|c| !c.is_empty()) && !SCHEMES.iter().any(|s| *c == s.1) && !self.profiles.iter().any(|p| p.colours == *c)
    }
    pub fn unsaved(&self) -> bool {
        self.is_own(&self.colours())
    }
    /// What the next profile is called, unless somebody writes a name.
    pub fn free_name(&self, word: &str) -> String {
        (1..).map(|n| format!("{word} {n}")).find(|n| !self.profiles.iter().any(|p| p.name == *n)).unwrap_or_default()
    }
    /// Keep the colours in use under a name. One that has it already gets these.
    pub fn save_as(&mut self, name: &str) {
        let colours = self.colours().to_vec();
        if self.mine == colours {
            self.mine.clear();
        }
        match self.profiles.iter_mut().find(|p| p.name == name) {
            Some(p) => p.colours = colours,
            None => self.profiles.push(Profile { name: name.into(), colours }),
        }
    }
    /// Change all colours at once. Ones that somebody put together are kept for the way back.
    pub fn wear(&mut self, new: Colours) {
        let now = self.colours();
        if now != new && self.is_own(&now) {
            self.mine = now.to_vec();
        }
        [self.accent, self.background, self.text, self.search, self.search_text, self.caret] = new;
    }
    /// These colours, with those that are lost in `p` made just clear enough.
    pub fn readable(&self, p: &Palette) -> Colours {
        let mut c = self.colours();
        let mut clear = |i: usize, now: Color, back: Color, least: f32| {
            let fits = now.contrast(back) >= least;
            let new = if fits { now } else { now.clear_on(back, least) };
            if !fits {
                c[i] = new.hex();
            }
            new
        };
        let accent = clear(0, p.accent, p.solid, 3.0);
        let text = clear(2, p.text, p.solid, 4.5);
        // What the search box takes over from them has changed too.
        let p = p.own(Some(accent), None, Some(text));
        clear(4, p.searching().text, p.search_box(), 4.5);
        clear(5, p.searching().caret(), p.search_box(), 2.0);
        c
    }
    /// A background of one's own decides: white cards would be lost on a white one.
    pub fn dark(&self, system: bool) -> bool {
        if let Some(c) = Color::parse(&self.background) {
            return c.ink() == Color::WHITE;
        }
        match self.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::Auto => system,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            spacing: Spacing::Normal,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai, Settings],
            places: Default::default(),
            widths: Default::default(),
            settings_offered: true,
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: false, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for QuickCfg {
    fn default() -> Self {
        Self { tiles: vec![Tile::Quiet, Tile::Dark, Tile::Screenshot, Tile::Picker, Tile::NightLight] }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            quick: section(&t, "quick"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        if !std::mem::replace(&mut self.bar.settings_offered, true) {
            // The button for the desktop has the corner to itself.
            let at = self.bar.order.len() - usize::from(self.bar.order.last() == Some(&Island::ShowDesktop));
            self.bar.order.insert(at, Island::Settings);
        }
        self.bar.places.retain(|_, at| (0.0..=1.0).contains(at));
        self.bar.widths.retain(|i, w| i.stretches() && (0.0..=1.0).contains(w));
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(Look::TINT_MIN, Look::TINT_MAX) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        if !repair_colours(&mut self.look.mine) {
            self.look.mine.clear();
        }
        self.look.profiles.retain_mut(|p| repair_colours(&mut p.colours) && !p.name.trim().is_empty());
        for c in [&mut self.look.background, &mut self.look.text, &mut self.look.search, &mut self.look.search_text, &mut self.look.caret] {
            if Color::parse(c).is_none() {
                c.clear();
            }
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        let mut seen = vec![];
        self.quick.tiles.retain(|t| {
            !seen.contains(t) && {
                seen.push(*t);
                true
            }
        });
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        c.bar.places = [(Island::Pill, 0.5), (Island::ShowDesktop, 0.975)].into();
        c.bar.widths = [(Island::Apps, 0.25)].into();
        assert!(Config::parse("[bar.widths]\npill = -1.0\napps = inf\nsettings = 0.5").bar.widths.is_empty());
        assert!(Config::parse("[bar.places]\npill = 7.0\napps = nan").bar.places.is_empty());
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn the_buttons_of_quick_settings_stay_as_arranged() {
        let mut c = Config::parse("[quick]\ntiles = [\"cast\", \"quiet\", \"cast\"]");
        assert_eq!(c.quick.tiles, [Tile::Cast, Tile::Quiet]);
        c.quick.tiles.clear();
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn own_colours_survive_and_wrong_ones_do_not() {
        let c = Config::parse("[look]\naccent = \"#010203\"\nbackground = \"#ffffff\"\ntext = \"red\"");
        assert_eq!((c.look.accent.as_str(), c.look.background.as_str(), c.look.text.as_str()), ("#010203", "#ffffff", ""));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn ready_made_colours_do_not_lose_ones_own() {
        let set = |i: usize| SCHEMES[i].1.map(String::from);
        let mut l = Look::default();
        l.wear(set(0));
        assert_eq!((l.colours(), l.mine.clone()), (set(0), vec![]), "nothing of one's own to keep");
        l.accent = "#010203".into();
        let own = l.colours();
        assert_eq!(l.own_colours(), Some(own.clone()));
        l.wear(set(1));
        l.wear(set(2));
        l.wear(Default::default());
        assert_eq!(l.mine, own);
        let c = Config { look: l.clone(), ..Config::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        l.wear(own.clone());
        assert_eq!(l.colours(), own);
        assert_eq!(Config::parse("[look]\nmine = [\"red\", \"\", \"\", \"\", \"\"]").look.mine, [""; 0]);
        // Kept by a version that had no colour for the caret.
        let old = Config::parse("[look]\nmine = [\"#ab0b0e\", \"#000000\", \"#dbf2f6\", \"\", \"\"]").look;
        assert_eq!(old.own_colours(), Some(["#ab0b0e", "#000000", "#dbf2f6", "", "", ""].map(String::from)));
    }
    #[test]
    fn an_older_bar_gets_the_button_for_the_settings_once() {
        let c = Config::parse("[bar]\norder = [\"apps\", \"pill\", \"status\", \"show-desktop\"]");
        assert_eq!(c.bar.order, [Island::Apps, Island::Pill, Island::Status, Island::Settings, Island::ShowDesktop]);
        let mut c = c;
        c.bar.order.retain(|i| *i != Island::Settings);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn colours_can_be_kept_under_names() {
        let mut l = Look { accent: "#010203".into(), ..Look::default() };
        let first = l.colours();
        assert!(l.unsaved());
        l.save_as(&l.free_name("Colours"));
        assert!(!l.unsaved() && l.own_colours().is_none());
        // Saved ones need no other place on the way to the next.
        l.wear(SCHEMES[0].1.map(String::from));
        assert!(l.mine.is_empty() && !l.unsaved());
        l.accent = "#040506".into();
        assert_eq!(l.free_name("Colours"), "Colours 2");
        l.wear(first.clone());
        let second = l.mine.clone();
        l.wear(second.clone().try_into().unwrap());
        l.save_as("Night");
        assert!(l.mine.is_empty());
        assert_eq!(l.profiles.iter().map(|p| (p.name.as_str(), &p.colours)).collect::<Vec<_>>(), [("Colours 1", &first.to_vec()), ("Night", &second)]);
        l.caret = "#ffffff".into();
        l.save_as("Night");
        assert_eq!((l.profiles.len(), &l.profiles[1].colours), (2, &l.colours().to_vec()));
        let c = Config { look: l, ..Config::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let c = Config::parse("[bar]\nspacing = \"tight\"\n[[look.profiles]]\nname = \"a\"\ncolours = [\"#010203\"]\n[[look.profiles]]\nname = \" \"\ncolours = [\"#010203\"]\n[[look.profiles]]\nname = \"b\"\ncolours = [\"red\"]");
        assert_eq!((c.look.profiles.len(), c.look.profiles[0].colours.len(), c.bar.spacing), (1, 6, Spacing::Tight));
    }
    #[test]
    fn ready_made_colours_can_be_read() {
        for (name, set) in SCHEMES {
            let [a, b, t, s, st] = [0, 1, 2, 3, 4].map(|i| Color::parse(set[i]).unwrap());
            let mut p = Palette::new(b.ink() == Color::WHITE, a, 0.7).own(Some(a), Some(b), Some(t));
            (p.search, p.search_text) = (Some(s), Some(st));
            assert!(!p.hard_to_read() && !p.search_hard_to_read(), "{name}");
        }
    }
    #[test]
    fn any_colours_can_be_made_readable() {
        let show = |l: &Look| {
            let c = |s: &str| Color::parse(s);
            let mut p = Palette::new(l.dark(true), c("#fb923c").unwrap(), 0.7).own(c(&l.accent), c(&l.background), c(&l.text));
            (p.search, p.search_text, p.caret) = (c(&l.search), c(&l.search_text), c(&l.caret));
            p
        };
        let some = ["", "#000000", "#ffffff", "#787878", "#ab0b0e", "#0d0d0d", "#ffff00"];
        for n in 0..some.len().pow(5) {
            let at = |i: u32| some[n / some.len().pow(i) % some.len()].to_string();
            let mut l = Look { accent: at(0), background: at(1), text: at(2), search: at(3), search_text: at(4), caret: at(0), ..Look::default() };
            let (p, was) = (show(&l), l.colours());
            let new = l.readable(&p);
            assert_eq!((&new[1], &new[3]), (&was[1], &was[3]), "what lies behind stays");
            assert!(p.hard_to_read() || p.search_hard_to_read() || new == was, "{was:?}");
            l.wear(new.clone());
            assert!(!show(&l).hard_to_read() && !show(&l).search_hard_to_read(), "{was:?} {new:?}");
        }
    }
    #[test]
    fn light_or_dark_follows_an_own_background() {
        let on = |b: &str, theme| Look { background: b.into(), theme, ..Look::default() }.dark(true);
        assert!(!on("#ffffff", Theme::Dark));
        assert!(on("#101014", Theme::Light));
        assert!(on("", Theme::Auto) && on("", Theme::Dark) && !on("", Theme::Light));
    }
}
