//! The running menu: a thread of its own reads the keys and the pads,
//! moves the menu and paints it when it changes; a present asks what there
//! is to do ([`knobs::work`], one atomic load, all a present pays while the
//! menu is closed) and takes the newest picture when it is open
//! ([`frame`]). Closed, the thread looks at F4 and the pads sixty times a
//! second. `VICTORY_TRAINER_OPEN=1` starts it open, for a test with no
//! keyboard.
//!
//! Modified 2026-11-30 for leonida-trainer: the Lua mods' pages, the
//! previews and the "keyboard elsewhere" hook were removed and the switches
//! renamed. Original: ProjectLeonida/mandy 17d47959,
//! d3d12/crates/leonida-menu/src/app.rs (GPL-3.0-or-later).

// The thread that uses most of this runs on Windows only.
#![cfg_attr(not(windows), allow(dead_code, unused_imports))]

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

use crate::actions::Player;
use crate::font::FontSource;
use crate::hotkeys::{Action, VK_F1, YieldToVictory};
use crate::input::{Held, Keys, Withheld};
use crate::knobs;
use crate::model::{Input, Menu, View};
use crate::paint::{Anim, Fonts, Layers};
use crate::tree::{Leonida, pages};

/// Rows shown at once.
pub const VISIBLE: usize = 12;

/// Whether the menu is on: unless `VICTORY_TRAINER=0`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_TRAINER").is_none_or(|v| v != "0"))
}

/// Whether the menu starts open on its first page: `VICTORY_TRAINER_OPEN=1`
/// (a test that cannot press F4 sees it, and what it keeps from the title,
/// from the first present).
fn opens_at_start(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| v == "1")
}

/// Keys (bits of `input::KEYS`) and pad buttons (XInput's) kept from the title.
static WITHHELD_KEYS: AtomicU32 = AtomicU32::new(0);
static WITHHELD_PAD: AtomicU16 = AtomicU16::new(0);
static NATIVE14_INPUT: AtomicBool = AtomicBool::new(false);

/// Compatible loaders read this flag through ghst14_menu_open. Publish the
/// input state before painting so the first open frame is covered too.
pub fn native14_holds_input() -> bool {
    NATIVE14_INPUT.load(Ordering::Acquire)
}

fn native14_input_step(
    previous: bool,
    menu: bool,
    closing: bool,
    key_mask: u32,
    f5_down: bool,
    pad: u16,
) -> bool {
    menu || closing || key_mask != 0 || (previous && (f5_down || pad & crate::input::PAD_MENU != 0))
}
/// The height of the picture presented, for the menu's scale.
static HEIGHT: AtomicU32 = AtomicU32::new(1080);

/// The newest picture of the menu and its number.
static PAINTED: Mutex<(u64, Option<Arc<Layers>>)> = Mutex::new((0, None));

/// Whether the menu is open.
pub fn is_open() -> bool {
    knobs::work() & knobs::DRAW != 0
}

// Clicks are posted exclusively by GHST's own inactive overlay.
static CLICK: AtomicU16 = AtomicU16::new(0);
static CLICK_EVENT: Mutex<Option<(i32, i32)>> = Mutex::new(None);
static HOVER_EVENT: Mutex<Option<(i32, i32)>> = Mutex::new(None);
pub fn panel_hover(x: i32, y: i32) {
    if click_open() {
        *HOVER_EVENT.lock().unwrap_or_else(|e| e.into_inner()) = Some((x, y));
    }
}
static GUARD: AtomicU16 = AtomicU16::new(0);
pub fn click_open() -> bool {
    is_open() && CLICK.load(Ordering::Relaxed) != 0
}
pub fn panel_click(x: i32, y: i32) {
    if click_open() {
        *CLICK_EVENT.lock().unwrap_or_else(|e| e.into_inner()) = Some((x, y));
    }
}

static SEARCHING: AtomicU16 = AtomicU16::new(0);

pub fn keyboard_captured() -> bool {
    SEARCHING.load(Ordering::Relaxed) != 0 || GUARD.load(Ordering::Relaxed) == 256
}

/// Whether the title must not see virtual key `vk` now.
pub fn withheld_key(vk: u8) -> bool {
    let gate = GUARD.load(Ordering::Relaxed);
    if (gate == 256 && vk >= 8)
        || (gate != 0 && gate == u16::from(vk))
        || (click_open() && matches!(vk, 1 | 2 | 4))
    {
        return true;
    }
    let mask = WITHHELD_KEYS.load(Ordering::Relaxed);
    if mask != 0 && crate::input::withheld(mask, vk) {
        return true;
    }
    SEARCHING.load(Ordering::Relaxed) != 0 && vk >= 8
}

/// The XInput buttons the title must not see now.
pub fn withheld_pad() -> u16 {
    WITHHELD_PAD.load(Ordering::Relaxed)
}

#[cfg(windows)]
/// Newly pressed typable keys, as [`Input::Type`]. Held keys do not repeat (Backspace already repeats as Back).
#[cfg(windows)]
#[derive(Default)]
struct Typable {
    down: u64,
}

#[cfg(windows)]
fn typable_pressed(state: &mut Typable, _now: Instant) -> Vec<Input> {
    let mut out = Vec::new();
    let mut now = 0u64;
    // Space, 0-9, A-Z, minus: a compact scan, not a hook of other mods' keys.
    const KEYS_TO_READ: &[u8] = &[
        crate::input::VK_SPACE,
        crate::input::VK_OEM_MINUS,
        0x30,
        0x31,
        0x32,
        0x33,
        0x34,
        0x35,
        0x36,
        0x37,
        0x38,
        0x39,
        0x41,
        0x42,
        0x43,
        0x44,
        0x45,
        0x46,
        0x47,
        0x48,
        0x49,
        0x4A,
        0x4B,
        0x4C,
        0x4D,
        0x4E,
        0x4F,
        0x50,
        0x51,
        0x52,
        0x53,
        0x54,
        0x55,
        0x56,
        0x57,
        0x58,
        0x59,
        0x5A,
    ];
    for (i, &vk) in KEYS_TO_READ.iter().enumerate() {
        let bit = 1u64 << i;
        if crate::poll::down(vk) {
            now |= bit;
            if state.down & bit == 0
                && let Some(c) = crate::input::typable(vk)
            {
                out.push(Input::Type(c));
            }
        }
    }
    state.down = now;
    out
}

/// What a present draws.
pub struct Frame {
    /// Changes whenever the picture does.
    pub version: u64,
    pub layers: Arc<Layers>,
}

/// The height of the picture presented: the menu is painted for it. Told
/// when the presenter is made or its size changes, and by [`frame`].
pub fn set_height(height: u32) {
    if HEIGHT.load(Ordering::Relaxed) != height {
        HEIGHT.store(height, Ordering::Relaxed);
    }
}

/// The menu's picture while it is open, for a present of a picture
/// `height` lines high. A present asks [`knobs::work`] first and comes here
/// only when that says [`knobs::DRAW`].
pub fn frame(height: u32) -> Option<Frame> {
    set_height(height);
    if !is_open() {
        return None;
    }
    let painted = PAINTED.lock().unwrap_or_else(|e| e.into_inner());
    let layers = painted.1.clone()?;
    Some(Frame {
        version: painted.0,
        layers,
    })
}

/// The scale for a picture `height` lines high.
pub fn scale_for(height: u32) -> f32 {
    (height.max(1) as f32 / 1080.0 * knobs::MENU_SCALE.get()).max(0.6)
}

/// Starts the menu's thread (once; nothing when disabled or off Windows).
/// The presenter calls it when it is made.
pub fn start() {
    static STARTED: Once = Once::new();
    if !enabled() {
        return;
    }
    STARTED.call_once(|| {
        #[cfg(windows)]
        {
            let _ = std::thread::Builder::new()
                .name("ghst-trainer-menu".into())
                .spawn(run);
        }
    });
}

/// The menu, its backend and the fonts at the scale painted last.
pub struct App {
    weapons_added: bool,
    pub menu: Menu,
    pub backend: Leonida,
    live: crate::live::Live,
    fonts: Option<Fonts>,
    source: Box<dyn FontSource + Send>,
    last: Option<(View, f32)>,
    marquee_since: Instant,
    marquee_over: i32,
    marquee_px: i32,
    painted_at: Option<Instant>,
    highlight_at: Option<(usize, Instant, usize, usize)>,
    typed_at: Option<Instant>,
    last_device_pad: bool,
    opened_at: Option<Instant>,
    closing_since: Option<Instant>,
    weights: Vec<f32>,
}

impl App {
    pub fn new(source: Box<dyn FontSource + Send>) -> App {
        let pages = pages();
        let live = crate::live::Live::new(
            &pages,
            crate::hotkeys::bindings(),
            crate::config::live_path(),
        );
        let pages = crate::desk::arrange(pages, &live);
        App {
            weapons_added: false,
            menu: Menu::new(pages, VISIBLE),
            live,
            backend: Leonida::new(Box::new(Player::default())),
            fonts: None,
            source,
            last: None,
            marquee_since: Instant::now(),
            marquee_over: 0,
            marquee_px: 0,
            painted_at: None,
            highlight_at: None,
            typed_at: None,
            last_device_pad: false,
            opened_at: None,
            closing_since: None,
            weights: Vec::new(),
        }
    }

    /// Applies `input`; whether something changed.

    fn outcome(&mut self, result: Result<String, String>) {
        match result {
            Ok(msg) => self.menu.show(msg, false),
            Err(msg) => self.menu.show(msg, true),
        }
    }
    // Move focus only. No backend calls or action dispatch on pointer motion.
    fn hover_at(&mut self, x: i32, y: i32) -> bool {
        use crate::paint::panel::{Hit, hit};
        if !self.menu.is_open()
            || !self.live.click()
            || self.live.capturing()
            || !crate::spawn_zh::on_page(self.menu.page().title)
        {
            return false;
        }
        let Some(Hit::Row(i, _)) = hit(x, y) else {
            return false;
        };
        if self.last.as_ref().is_some_and(|(v, _)| v.highlight == i) {
            return false;
        }
        self.menu.pick_visible(i)
    }
    fn click_at(&mut self, x: i32, y: i32) -> bool {
        use crate::paint::panel::{Hit, hit};
        if !self.menu.is_open() || !self.live.click() || self.live.capturing() {
            return false;
        }
        match hit(x, y) {
            Some(Hit::Nav(n)) => self.menu.jump_to(n),
            Some(Hit::Destination(floor)) => self.menu.weapon_results()
                && self.handle(if floor { Input::Right } else { Input::Left }),
            Some(Hit::Back) if self.menu.weapon_results() => self.handle(Input::Escape),
            Some(Hit::Back) => self.handle(Input::Back),
            Some(Hit::Close) => self.handle(Input::Toggle),
            Some(Hit::Up) => self.menu.scroll_page(false),
            Some(Hit::Down) => self.menu.scroll_page(true),
            Some(Hit::Keys) => self.menu.jump_to(20),
            Some(Hit::Row(i, delta)) => {
                if !self.menu.pick_visible(i) {
                    return false;
                }
                if self.menu.sorting() {
                    // A click can focus any row, or navigate into a folder.
                    if self.menu.selected().is_some_and(|it| matches!(it.kind, crate::model::Kind::Submenu(_))) {
                        self.handle(Input::Select);
                    }
                    return true;
                }
                let adjustable = self.menu.page().title != crate::desk::KEYS
                    && self.menu.selected().is_some_and(|it| {
                        it.id == "go.menu_mode"
                            || matches!(
                                it.kind,
                                crate::model::Kind::Number { .. } | crate::model::Kind::Choice(_)
                            )
                    });
                if adjustable
                    && delta == 0
                    && self
                        .menu
                        .selected()
                        .is_some_and(|it| it.id == "go.menu_mode")
                {
                    self.handle(Input::Select);
                } else if adjustable && delta != 0 {
                    self.handle(if delta < 0 { Input::Left } else { Input::Right });
                } else if !adjustable {
                    self.handle(Input::Select);
                }
                true
            }
            None => false,
        }
    }
    pub fn handle(&mut self, input: Input) -> bool {
        if self.menu.sorting() {
            if matches!(input, Input::Left | Input::Right) {
                let live = &mut self.live;
                return self.menu.move_row(input == Input::Right, |page| {
                    live.path.as_deref().is_some_and(|file| live.order.save_page(file, page).is_ok())
                });
            }
            if matches!(input, Input::Select | Input::Sort | Input::Search | Input::Type(_)) {
                return self.menu.handle(input, &mut self.backend);
            }
        }
        if self.menu.searching() && input != Input::Toggle {
            if matches!(input, Input::Type(_)) { self.typed_at = Some(Instant::now()); }
            return self.menu.handle(input, &mut self.backend);
        }
        if self.menu.is_open()
            && matches!(input, Input::Select | Input::Left | Input::Right)
            && self.menu.selected().is_some_and(|i| i.id == "go.menu_mode")
        {
            let r = self.live.cycle_menu(input == Input::Left);
            self.outcome(r);
            self.last = None;
            return true;
        }
        if self.menu.is_open()
            && input == Input::Select
            && let Some(i) = self.menu.selected().cloned()
        {
            if self.menu.page().title == crate::desk::KEYS {
                self.live.start_capture(i.id);
                return true;
            }
            if matches!(i.id, "go.style" | "go.load06" | "go.save06") {
                let r = if i.id == "go.style" {
                    self.live.style()
                } else {
                    self.live.profile(i.id == "go.load06")
                };
                self.outcome(r);
                self.last = None;
                return true;
            }
            if matches!(i.kind, crate::model::Kind::Toggle) && self.live.can_toggle(i.id) {
                let r = self.live.run(&mut self.backend, i.id, true);
                match r {
                    Ok(Some(line)) => self.menu.show(line, false),
                    Ok(None) => {}
                    Err(e) => self.menu.show(e, true),
                }
                return true;
            }
        }

        if matches!(input, Input::Type(_)) {
            self.typed_at = Some(Instant::now());
        }
        let was_open = self.menu.is_open();
        let scaling = was_open
            && matches!(input, Input::Left | Input::Right | Input::Select)
            && self
                .menu
                .selected()
                .is_some_and(|i| i.id.starts_with("menu.") || i.id == "settings.previews");
        let changed = self.menu.handle(input, &mut self.backend);
        if scaling
            && changed
            && let Err(msg) = self.live.scale()
        {
            self.menu.show(msg, true);
        }
        if !was_open && self.menu.is_open() {
            self.last = None;
            if let Some(warning) = self.live.warning.take() {
                self.menu.show(warning, true);
            }
            if self.live.click()
                && self.menu.depth() == 0
                && self.menu.page().title == crate::desk::LOCAL
            {
                self.menu.jump_to(2);
            }
            self.opened_at = Some(Instant::now());
            self.closing_since = None;
        }
        if was_open && !self.menu.is_open() {
            self.closing_since = Some(Instant::now());
        }
        changed
    }

    pub fn note_pad(&mut self, pad: bool) {
        if pad {
            self.last_device_pad = true;
        }
    }

    pub fn note_key(&mut self) {
        self.last_device_pad = false;
    }

    #[cfg(test)]
    fn settle(&mut self) {
        crate::knobs::set_game_ready(true);
        self.opened_at = Some(Instant::now() - Duration::from_secs(2));
        self.typed_at = None;
        self.weights.clear();
        self.last = None;
    }

    /// Does a hotkey's action, as its row on the menu would (a toggle flips); what happened, for the log.
    pub fn hotkey(&mut self, action: Action) -> String {
        let item = action.item;
        let done = self.live.run(&mut self.backend, item, action.toggle);
        match done {
            Ok(line) => format!(
                "hotkey {}: {}",
                action.name,
                line.unwrap_or_else(|| "done".into())
            ),
            Err(why) => format!("hotkey {}: not done: {why}", action.name),
        }
    }

    /// A new picture if the view, the scale, or an animation clock changed since the last.
    pub fn repaint(&mut self, scale: f32) -> Option<Layers> {
        if !self.weapons_added && let Some(rows) = crate::weapons07::extra() {
            self.menu.extend_weapons(rows, &self.live.order);
            self.weapons_added = true;
        }
        if let Some((line, warns)) = crate::knobs::take_notice() {
            self.menu.show(line, warns);
        }
        let now = Instant::now();
        self.menu.expire(now);
        let mut view = self.menu.view(&self.backend);
        // Keep the bottom controls visible when the menu scale is set above 100%.
        let h = HEIGHT.load(Ordering::Relaxed) as f32;
        let fit_height = if self.live.click() {
            602.0
        } else {
            crate::paint::panel::list_height(&view) as f32
        };
        let scale = scale.min(
            ((h - 30.0) / (fit_height + if view.preview.is_some() { 184.0 } else { 0.0 }))
                .max(0.45),
        );
        self.live.decorate(&mut view, &self.menu);
        if !self.last.as_ref().is_some_and(|(prev, old_scale)| {
            *old_scale == scale
                && prev.page == view.page
                && prev.highlight + prev.scroll == view.highlight + view.scroll
                && prev.rows.get(prev.highlight).map(|r| &r.label)
                    == view.rows.get(view.highlight).map(|r| &r.label)
        }) {
            self.marquee_since = now;
            self.marquee_over = 0;
            self.marquee_px = 0;
        }
        let ms = now
            .saturating_duration_since(self.marquee_since)
            .as_millis() as u64;
        let moving =
            crate::paint::panel::marquee_offset(self.marquee_over, ms, scale) != self.marquee_px;
        let motion = knobs::motion();
        let _ = self.tick_anim(&view, now, motion);
        let animating = !motion.skip()
            && self
                .opened_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(175));
        if self
            .last
            .as_ref()
            .is_some_and(|(v, s)| *v == view && *s == scale)
            && !moving
            && !animating
        {
            return None;
        }
        if self.fonts.as_ref().is_none_or(|f| f.scale != scale) {
            self.fonts = Some(Fonts::new(&*self.source, scale));
        }
        let _anim = self.anim_now(&view, Instant::now(), motion);
        let started = Instant::now();
        let (mut layers, overflow) =
            crate::paint::panel::render_at(&view, self.fonts.as_ref()?, self.live.click(), ms);
        self.marquee_over = overflow;
        self.marquee_px = crate::paint::panel::marquee_offset(overflow, ms, scale);
        layers.alpha = ((u16::from(layers.alpha) * u16::from(_anim.alpha)) / 255) as u8;
        if !self.live.click() {
            layers.slide = _anim.slide;
        }
        if started.elapsed() >= Duration::from_millis(6) {
            knobs::PAINT_SLOW.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.last = Some((view, scale));
        self.painted_at = Some(now);
        Some(layers)
    }

    fn tick_anim(&mut self, view: &View, now: Instant, motion: crate::theme::Motion) -> bool {
        let rows = view.rows.len();
        let hl = view.highlight;
        let page = view.page;
        let scroll = view.scroll;
        let jump = self
            .highlight_at
            .is_none_or(|(_, _, p, s)| p != page || s != scroll);
        match &self.highlight_at {
            Some((old, at, p, s)) if *old != hl && *p == page && *s == scroll && !motion.skip() => {
                // Echo the old row; snap the new one.
                if self.weights.len() != rows {
                    self.weights = vec![0.0; rows];
                }
                if *old < self.weights.len() {
                    self.weights[*old] = 0.30;
                }
                let _ = at;
            }
            _ => {}
        }
        if self.weights.len() != rows {
            self.weights = vec![0.0; rows];
        }
        if jump {
            self.weights.fill(0.0);
        }
        if hl < self.weights.len() {
            self.weights[hl] = 1.0;
        }
        self.highlight_at = Some((hl, now, page, scroll));
        let footer = view.footer_progress.is_some();
        let typed = self
            .typed_at
            .is_some_and(|t| now.duration_since(t) < Duration::from_millis(800));
        let echo = self.weights.iter().any(|w| *w > 0.0 && *w < 1.0);
        let start = !view.ready;
        let open = self
            .opened_at
            .is_some_and(|t| now.duration_since(t) < Duration::from_millis(220));
        footer || typed || echo || start || open || view.search.is_some()
    }

    fn anim_now(&mut self, view: &View, now: Instant, motion: crate::theme::Motion) -> Anim {
        // Decay echoes.
        if !motion.skip() {
            for (i, w) in self.weights.iter_mut().enumerate() {
                if i == view.highlight {
                    *w = 1.0;
                } else if *w > 0.0 {
                    *w = (*w - 1.0 / 16.0).max(0.0); // ~260 ms at 60 Hz
                }
            }
        } else {
            self.weights = Anim::still(view.highlight, view.rows.len()).weights;
        }
        let typed_ago = self
            .typed_at
            .map(|t| now.duration_since(t).as_secs_f32() * 1000.0)
            .unwrap_or(10_000.0);
        let caret_on = if typed_ago <= 600.0 {
            true
        } else {
            let ms = now
                .duration_since(self.opened_at.unwrap_or(now))
                .as_millis();
            (ms / 530).is_multiple_of(2)
        };
        let pulse = {
            let t = now
                .duration_since(self.opened_at.unwrap_or(now))
                .as_secs_f32();
            0.45 + 0.55 * (t * std::f32::consts::TAU / 1.2).sin().abs()
        };
        let (alpha, slide, slice) = if motion.skip() {
            (255, 0, 3.0)
        } else if let Some(at) = self.opened_at {
            let ms = now.duration_since(at).as_secs_f32() * 1000.0;
            let t = (ms / 140.0).clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - t).powi(3);
            let st = (ms / 220.0).clamp(0.0, 1.0);
            let se = 1.0 - (1.0 - st).powi(3);
            (
                (e * 255.0) as u8,
                ((1.0 - e) * 16.0 * view_scale(view)) as i32,
                10.0 + (3.0 - 10.0) * se,
            )
        } else {
            (255, 0, 3.0)
        };
        Anim {
            weights: self.weights.clone(),
            press: 0.0,
            typed_ago_ms: typed_ago,
            caret_on,
            starting_pulse: pulse,
            opacity: knobs::MENU_OPACITY.get().clamp(0.80, 1.0),
            hint_pad: self.last_device_pad,
            motion,
            wordmark_slice: slice,
            alpha,
            slide,
        }
    }
}

fn view_scale(view: &View) -> f32 {
    let _ = view;
    1.0
}

/// The system's fonts where there are, else the dot font.
pub fn system_fonts() -> Box<dyn FontSource + Send> {
    #[cfg(windows)]
    return Box::new(crate::gdi::Gdi);
    #[cfg(not(windows))]
    Box::new(crate::font::Dots)
}

/// The thread: samples, moves, paints.
#[cfg(windows)]
fn run() {
    let mut app = App::new(system_fonts());
    if opens_at_start(std::env::var_os("VICTORY_TRAINER_OPEN").as_deref()) {
        app.handle(Input::Toggle);
    }
    let mut keys = Keys::default();
    let mut typed = Typable::default();
    let mut withheld = Withheld::default();
    let mut pads = crate::poll::Pads::default();
    let mut navigation = crate::poll::Navigation::default();
    knobs::log(&format!(
        "GHST 06 | Atlas layout | menu {} | ride=v1 | input=v3 | vehicle-groups=v1 weapon-groups=v1 fleet08=20 | sort=Home | squad=v1 | flight=v3 | squad-menu=v2 | ammo=v2 | Num4=Back Num5/6=Enter arrows=tabs | noclip {} | waypoint {} | click {}",
        app.live.key("go.menu_key"),
        app.live.key("more.noclip"),
        app.live.key("world.waypoint"),
        app.live.click()
    ));
    let mut yielder = YieldToVictory::default();

    let mut pointer = None;
    let mut version = 0u64;
    let mut settings_blocked = false;
    loop {
        let now = Instant::now();
        // The keyboard is read with one of this process's windows in front.
        let foreground = crate::poll::focused();
        let pad = pads.buttons();
        settings_blocked = crate::poll::settings_holds_input(
            foreground && crate::poll::vodka_settings_claims_input(),
            settings_blocked,
            pad != 0 || [crate::input::VK_F4, crate::input::VK_F5].into_iter().any(crate::poll::down),
        );
        let focused = foreground && !settings_blocked;
        if !focused {
            app.marquee_since = now;
        }
        let pad = if settings_blocked {
            keys = Keys::default();
            typed = Typable::default();
            0
        } else {
            pad
        };
        navigation.sync(focused && app.menu.is_open() && app.live.guard() == 0);
        let physical = navigation.take();
        let held = if focused {
            Held::of_keys(crate::poll::held_keys(&navigation).filter_map(|k| app.live.menu_key(k)))
        } else {
            Held::default()
        };
        if pad != 0 {
            app.note_pad(true);
        } else if focused {
            // Keyboard activity is noted when a menu key is down.
            if physical.is_some() || crate::input::KEYS
                .iter()
                .any(|(vk, _)| crate::poll::down(*vk))
            {
                app.note_key();
            }
        }
        let was_editing = app.menu.searching();
        let was_sorting = app.menu.sorting();
        let held = held.union(Held::of_pad(pad));
        let mut changed = false;
        let decision = app.live.poll(focused, &app.menu, crate::poll::down);
        if let Some((s, warn)) = decision.notice {
            app.menu.show(s, warn);
            changed = true;
        }
        let click = CLICK_EVENT.lock().unwrap_or_else(|e| e.into_inner()).take();
        let hover = HOVER_EVENT.lock().unwrap_or_else(|e| e.into_inner()).take();
        if !focused || !click_open() {
            pointer = None;
        }
        if !decision.eat {
            if focused
                && click.is_none()
                && hover != pointer
                && let Some((x, y)) = hover
                && let Some((_, s)) = &app.last
            {
                pointer = hover;
                let z = *s;
                changed |=
                    app.hover_at((x as f32 / z).round() as i32, (y as f32 / z).round() as i32);
            }
            if focused
                && let Some((x, y)) = click
                && let Some((_, s)) = &app.last
            {
                let z = *s;
                changed |=
                    app.click_at((x as f32 / z).round() as i32, (y as f32 / z).round() as i32);
            }
            let mut presses = keys.step(held, now);
            let sort_edge = physical == Some(Input::Sort) || presses.contains(&Input::Sort);
            // The final letter and Enter (or a physical arrow and Enter) can arrive
            // in one poll. Apply the query and destination before activating a row.
            let weapon_typing = was_editing && app.menu.searching() && app.menu.weapon_page();
            if weapon_typing && focused && !sort_edge {
                for input in typable_pressed(&mut typed, now) {
                    changed |= app.handle(input);
                }
            }
            let mut physical = physical;
            if app.menu.weapon_results() && !sort_edge && !presses.contains(&Input::Toggle) {
                if let Some(key @ (Input::TabPrev | Input::TabNext)) = physical {
                    presses.push(key);
                    physical = None;
                }
                if presses.contains(&Input::Select) || physical == Some(Input::Select) {
                    presses.retain(|k| *k != Input::Select);
                    if physical == Some(Input::Select) { physical = None; }
                    if !presses.contains(&Input::Escape) && !presses.contains(&Input::Back)
                        && physical != Some(Input::Back) && click.is_none() {
                        presses.push(Input::Select);
                    }
                }
            }
            for input in presses {
                if app.live.capturing() {
                    break;
                }
                if sort_edge && !matches!(input, Input::Sort | Input::Toggle) {
                    continue;
                }
                changed |= app.handle(input);
            }
            if let Some(input) = physical
                && app.menu.is_open()
                && !app.live.capturing()
            {
                changed |= app.handle(input);
            }
            if let Some(input) = keys.release_rb(pad) {
                changed |= app.handle(input);
            }
            if focused && app.menu.searching() && !weapon_typing {
                for input in typable_pressed(&mut typed, now) {
                    if was_editing { changed |= app.handle(input); }
                }
            }
            // F1 is VIctory's menu, which reads the same arrows: ours closes and lets the keys go.
            if yielder.step(app.menu.is_open(), focused && crate::poll::down(VK_F1)) {
                changed |= app.handle(Input::Toggle);
                knobs::log("F1: GHST's menu closed for VIctory's F1 menu");
            }
            for action in decision.actions {
                if app.live.capturing() {
                    break;
                }
                if action.item == "go.menu_key" {
                    changed |= app.handle(Input::Toggle);
                    continue;
                }
                if was_sorting || app.menu.sorting() || sort_edge {
                    continue;
                }
                let line = app.hotkey(action);
                knobs::log(&line);
                changed = true;
            }
        }
        if app.menu.sorting() != was_sorting {
            keys.stop_adjust_repeat();
        }
        GUARD.store(app.live.guard(), Ordering::Relaxed);
        CLICK.store(
            u16::from(!settings_blocked && app.live.click() && app.menu.is_open()),
            Ordering::Relaxed,
        );
        if focused && !app.menu.sorting() {
            app.live.restore(&mut app.backend);
        }
        let open = app.menu.is_open();
        navigation.sync(focused && open && app.live.guard() == 0);
        SEARCHING.store(u16::from(app.menu.searching()), Ordering::Relaxed);
        // Closed: presents stop drawing at once. Opened: once its picture
        // is painted (below), so no present shows the one from last time.
        let closing = app
            .closing_since
            .is_some_and(|t| t.elapsed() < Duration::from_millis(100));
        if !open && is_open() && !closing {
            knobs::set_work(knobs::DRAW, false);
        }
        if closing {
            // Keep the last picture up so the overlay can fade it out.
            changed = true;
        }
        let mask = withheld.update(open, |vk| focused && crate::poll::down(vk));
        NATIVE14_INPUT.store(
            native14_input_step(
                native14_holds_input(),
                open,
                closing,
                mask,
                focused && crate::poll::down(crate::input::VK_F5),
                pad,
            ),
            Ordering::Release,
        );
        WITHHELD_KEYS.store(mask, Ordering::Relaxed);
        WITHHELD_PAD.store(
            if open { crate::input::PAD_MENU } else { 0 },
            Ordering::Relaxed,
        );
        if open || closing {
            // Things change behind the menu too (the title's answers):
            // looked at twice a second. Animations need ~60 Hz.
            let stale = app
                .painted_at
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(16));
            if changed
                || stale
                || app
                    .last
                    .as_ref()
                    .is_some_and(|(_, s)| *s != scale_for(HEIGHT.load(Ordering::Relaxed)))
            {
                if let Some(layers) = app.repaint(scale_for(HEIGHT.load(Ordering::Relaxed))) {
                    version += 1;
                    *PAINTED.lock().unwrap_or_else(|e| e.into_inner()) =
                        (version, Some(Arc::new(layers)));
                } else {
                    app.painted_at = Some(Instant::now());
                }
            }
            if !is_open() && !closing {
                knobs::set_work(knobs::DRAW, true);
            }
            if open && !is_open() {
                knobs::set_work(knobs::DRAW, true);
            }
        }
        std::thread::sleep(Duration::from_millis(if open { 8 } else { 16 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native14_input_includes_fade_and_held_keys_until_release() {
        use crate::input::{PAD_A, PAD_B, VK_RETURN};
        let mut withheld = Withheld::default();
        let mut state = false;
        let mut step = |open, closing, enter, f5, pad| {
            let mask = withheld.update(open, |k| enter && k == VK_RETURN);
            state = native14_input_step(state, open, closing, mask, f5, pad);
            state
        };
        assert!(!step(false, false, false, true, PAD_B));
        assert!(step(true, false, false, false, 0));
        assert!(step(false, true, true, false, 0));
        assert!(step(false, false, true, false, 0));
        assert!(!step(false, false, false, false, 0));
        for (f5, pad) in [(true, 0), (false, PAD_A)] {
            assert!(step(true, false, false, f5, pad));
            assert!(step(false, false, false, f5, pad));
            assert!(!step(false, false, false, false, 0));
        }
    }

    #[cfg(windows)]
    #[test]
    fn weapons07_app_dispatches_one_keyboard_or_click_action() {
        use crate::input::{VK_RETURN, VK_SLASH, typable};
        use crate::model::{Id, Value};
        #[derive(Clone, Default)]
        struct Sink(Arc<Mutex<Vec<(Id, Value)>>>);
        impl crate::actions::GameActions for Sink {
            fn value(&self, _: Id) -> Value { Value::None }
            fn available(&self, _: Id) -> Result<(), String> { Ok(()) }
            fn apply(&mut self, id: Id, v: Value) -> Result<Option<String>, String> {
                self.0.lock().unwrap().push((id, v));
                Ok(Some("已送出".into()))
            }
        }
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new(Box::new(crate::font::Dots));
        let sink = Sink::default();
        app.backend = Leonida::new(Box::new(sink.clone()));
        app.menu.extend_weapons(&crate::weapons07::rows(&[crate::weapons07::SHOCKER]), &app.live.order);
        let mut keys = Keys::default();
        let mut press = |app: &mut App, vk| {
            let now = Instant::now();
            let held = Held::of_keys(app.live.menu_key(vk));
            for k in keys.step(held, now) { app.handle(k); }
            if app.menu.searching() && let Some(c) = typable(vk) { app.handle(Input::Type(c)); }
            assert!(keys.step(held, now + Duration::from_secs(1)).is_empty());
            keys.step(Held::default(), now);
        };
        press(&mut app, crate::input::VK_F4);
        assert!(app.menu.jump_to(4));
        let dir = std::env::temp_dir().join(format!("ghst-ui07-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        app.live.path = Some(dir.join("keys.ini"));
        for click in [false, true] {
            if app.live.click() != click { app.live.style().unwrap(); }
            for vk in [VK_SLASH, b'S', b'T', b'U', b'N'] { press(&mut app, vk); }
            assert_eq!(app.menu.selected().unwrap().id, "weapon.f591e1d5");
            assert!(sink.0.lock().unwrap().is_empty());
            if click {
                assert!(app.click_at(638, 515));
                assert_eq!(sink.0.lock().unwrap().pop(), Some(("weapons.pickup", Value::Bool(true))));
                assert!(app.click_at(265, 137));
            } else {
                press(&mut app, VK_RETURN);
            }
            assert_eq!(*sink.0.lock().unwrap(), [("weapon.f591e1d5", Value::None)]);
            assert_eq!(app.menu.view(&app.backend).footer, "已送出");
            sink.0.lock().unwrap().clear();
            press(&mut app, 0x1B);
        }
        std::fs::remove_file(dir.join("keys.ini")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn f5_physical_keypad_opens_and_returns_in_both_layouts() {
        use crate::input::{VK_CLEAR, VK_F5, VK_LEFT, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_RIGHT};
        use crate::poll::navigation_press;
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("ghst-nav-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::new(Box::new(crate::font::Dots));
        app.live.path = Some(dir.join("keys.ini"));
        let toggle = Held::of_keys(app.live.menu_key(VK_F5));
        assert!(toggle.has(Input::Toggle));
        app.handle(Input::Toggle);
        for click in [false, true] {
            if app.live.click() != click {
                app.live.style().unwrap();
            }
            for (vk, scan, back) in [
                (VK_NUMPAD5, 0x4c, VK_NUMPAD4),
                (VK_NUMPAD6, 0x4d, VK_NUMPAD4),
                (VK_CLEAR, 0x4c, VK_LEFT),
                (VK_RIGHT, 0x4d, VK_LEFT),
            ] {
                assert_eq!(app.menu.page().title, "本機");
                app.handle(navigation_press(vk, scan << 16).unwrap());
                assert_eq!(app.menu.depth(), 1);
                app.handle(navigation_press(back, 0x004b0001).unwrap());
                assert_eq!(app.menu.depth(), 0);
                assert_eq!(app.menu.page().title, "本機");
            }
            app.handle(navigation_press(VK_RIGHT, 0x014d0001).unwrap());
            assert_eq!(app.menu.page().title, "生成器");
            app.handle(navigation_press(VK_LEFT, 0x014b0001).unwrap());
            assert_eq!(app.menu.page().title, "本機");
        }
        app.handle(navigation_press(VK_LEFT, 0x004b0001).unwrap());
        assert!(!app.menu.is_open());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore]
    fn writes_an_afterimage_preview() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        app.settle();
        let l = app.repaint(1.0).expect("preview paint");
        let rgb = l.over([12, 16, 20, 255]);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../design/ui-v0.4.0-preview.png");
        crate::paint::write_png(&path, l.width, l.height, &rgb).expect("write preview png");
    }

    #[test]
    fn a_preview_is_painted_and_repaints_only_on_change() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        app.settle();
        assert!(app.repaint(1.0).is_some());
        assert!(app.repaint(1.0).is_none());
        app.handle(Input::Down);
        let l = app.repaint(1.0).unwrap();
        assert_eq!(l.highlight, 1);
        assert!(l.rows >= 2, "player tab shows several rows, got {}", l.rows);
        assert!(app.repaint(1.5).is_some(), "a new scale paints again");
    }

    #[test]
    fn only_one_asks_for_the_menu_open_at_start() {
        use std::ffi::OsStr;
        assert!(opens_at_start(Some(OsStr::new("1"))));
        assert!(!opens_at_start(Some(OsStr::new("0"))));
        assert!(!opens_at_start(Some(OsStr::new(""))));
        assert!(!opens_at_start(None));
        // What the thread does then: the first page, open, painted.
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        app.settle();
        assert!(app.menu.is_open() && app.menu.depth() == 0);
        assert_eq!(app.repaint(1.0).map(|l| l.page), Some(0));
    }

    #[test]
    fn scale_follows_the_picture() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        assert_eq!(scale_for(2160), 2.0);
        assert_eq!(scale_for(1080), 1.0);
    }

    #[test]
    fn num7_toggle_edge_and_hover_follows_mouse_without_activating() {
        use crate::input::{Held, Keys, VK_F4, VK_F5};
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new(system_fonts());
        let mut keys = Keys::default();
        let now = Instant::now();
        for (ms, down, want) in [
            (0, vec![VK_F5], true),
            (300, vec![VK_F5], true),
            (500, vec![], true),
            (700, vec![VK_F4], false),
            (800, vec![], false),
            (1300, vec![VK_F5, VK_F4], true),
        ] {
            let held = Held::of_keys(down.into_iter().filter_map(|k| app.live.menu_key(k)));
            for input in keys.step(held, now + Duration::from_millis(ms)) {
                app.handle(input);
            }
            assert_eq!(app.menu.is_open(), want);
        }
        let dir = std::env::temp_dir().join(format!("ghst-hover-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        app.live.path = Some(dir.join("keys.ini"));
        app.menu.jump_to(11);
        app.handle(Input::Select);
        assert!(app.live.click());
        assert!(app.menu.jump_to(1));
        assert!(app.click_at(250, 140));
        assert_eq!(app.menu.page().title, "汽車");
        assert_eq!(app.menu.selected().unwrap().id, "hdr.cars.exotic");
        assert!(app.hover_at(250, 263));
        assert_eq!(app.menu.selected().unwrap().id, "hdr.cars.suvs");
        assert!(app.click_at(250, 263));
        assert_eq!(app.menu.page().title, "休旅車與皮卡");
        assert!(app.menu.selected().unwrap().id.starts_with("model."));
        assert!(app.click_at(790, 32));
        assert_eq!(app.menu.selected().unwrap().id, "hdr.cars.suvs");
        app.menu.jump_to(11);
        assert!(!app.hover_at(265, 195));
        assert!(app.click_at(205, 253));
        assert_eq!(app.live.key("go.menu_key"), "F5");
        assert!(app.click_at(525, 253));
        assert_eq!(app.live.key("go.menu_key"), "F4 / F5");
        app.menu.jump_to(1);
        assert!(app.hover_at(250, 380));
        assert_eq!(app.menu.selected().unwrap().id, "go.peds");
        assert_eq!(app.menu.depth(), 0);
        assert!(app.click_at(250, 380));
        app.handle(Input::Search);
        for c in "bobcat".chars() {
            app.handle(Input::Type(c));
        }
        app.settle();
        app.repaint(1.).unwrap();
        assert!(app.marquee_over > 0);
        app.marquee_since = Instant::now() - Duration::from_millis(1800);
        app.repaint(1.).unwrap();
        assert!(app.marquee_px > 0);
        assert!(app.hover_at(320, 195));
        app.repaint(1.).unwrap();
        assert_eq!(app.marquee_px, 0);
        assert_eq!(app.menu.depth(), 1);
        assert_eq!(app.last.as_ref().unwrap().0.highlight, 1);
        std::fs::remove_file(dir.join("keys.ini")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn sort_mode_cannot_activate_adjust_bind_or_spawn() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e|e.into_inner());
        let mut app = App::new(Box::new(crate::font::Dots));
        let dir = std::env::temp_dir().join(format!("ghst-cars-sort-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        app.live.path = Some(dir.join("keys.ini"));
        app.handle(Input::Toggle);
        app.handle(Input::Sort);
        app.menu.jump_to(11);
        app.handle(Input::Select);
        assert!(!app.live.click());
        app.menu.jump_to(20);
        app.handle(Input::Select);
        assert!(!app.live.capturing());
        app.menu.jump_to(1);
        app.handle(Input::Select);
        let id = app.menu.selected().unwrap().id;
        assert_eq!(id, "hdr.cars.exotic");
        app.handle(Input::Right);
        assert_eq!(app.menu.page().items[1].id, id);
        assert_eq!(app.menu.selected().unwrap().id, id);
        app.handle(Input::Select);
        let vehicle = app.menu.selected().unwrap().id;
        assert!(vehicle.starts_with("model."));
        app.handle(Input::Select);
        assert!(app.menu.view(&app.backend).footer.contains("排序中"));
        app.handle(Input::Right);
        assert_eq!(app.menu.page().items[1].id, vehicle);
        app.handle(Input::Back);
        assert_eq!(app.menu.selected().unwrap().id, id);
        app.handle(Input::Left);
        assert_eq!(app.menu.page().items[0].id, id);
        app.handle(Input::Sort);
        assert!(!app.menu.sorting());
        app.menu.jump_to(11);
        app.handle(Input::Select);
        assert!(app.live.click());
        let bindings = std::fs::read(dir.join("keys.ini")).unwrap();
        app.handle(Input::Sort);
        app.click_at(250,140);
        assert!(app.live.click());
        app.handle(Input::Right);
        assert_eq!(std::fs::read(dir.join("keys.ini")).unwrap(), bindings);
        app.handle(Input::Toggle);
        assert!(!app.menu.sorting());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn atlas_click_switch_and_capture_never_executes_row() {
        let mut app = App::new(Box::new(crate::font::Dots));
        let dir = std::env::temp_dir().join(format!("ghst-06-click-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        app.live.path = Some(dir.join("keys.ini"));
        app.handle(Input::Toggle);
        assert!(!app.live.click());
        assert!(app.menu.jump_to(11));
        app.handle(Input::Select);
        assert!(app.live.click());
        assert!(app.click_at(73, 255));
        assert_eq!(app.menu.page().title, "傳送");
        assert!(app.click_at(687, 35));
        assert_eq!(app.menu.page().title, "快捷鍵");
        assert!(app.click_at(900, 511));
        assert!(app.menu.view(&app.backend).scroll > 0);
        assert!(app.click_at(773, 511));
        assert_eq!(app.menu.view(&app.backend).scroll, 0);
        assert!(app.click_at(321, 195));
        assert!(app.live.capturing());
        assert!(!app.click_at(73, 255));
        std::fs::remove_file(dir.join("keys.ini")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
