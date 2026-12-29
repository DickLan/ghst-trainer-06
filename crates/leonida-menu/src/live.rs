//! Local 06 launcher. Use the existing GHST menu thread, title actions and renderer.
//! The separate text file contains only known row names, chords and persistent switches.
use crate::desk::KEYS;
use crate::hotkeys::{self, Action, Bindings, Chord};
use crate::model::{Backend, Badge, FooterKind, Id, Item, Kind, Menu, Page, Right, Value, View};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) const NAVIGATION_HELP: &str =
    "上下選擇    左右切分類    Enter 確認    Esc 返回    Home 排序";
pub(crate) const SORT_HELP: &str = "− 上移    + 下移    5 / 6 進入    Esc 返回    Home 完成";

const CORE: [Id; 4] = [
    "world.waypoint",
    "player.never_wanted",
    "player.god",
    "player.ammo",
];

const ESC: u8 = 0x1b;
const DEL: u8 = 0x2e;
use crate::input::{VK_F4 as F4, VK_F5 as F5};
const MENU: Id = "go.menu_key";
const NUM3: Chord = Chord::key(0x63);
const NOCLIP: Id = "more.noclip";
const ORDER:Id="world.squad_attack";
const NUM1:Chord=Chord::key(0x61);
const NUM7: Chord = Chord::key(crate::input::VK_NUMPAD7);

#[derive(Clone, Default, PartialEq, Eq, Debug)]
struct Layout {
    keys: BTreeMap<Id, Chord>,
    click: bool,
    menu_mode: u8,
    states: BTreeMap<Id, bool>,
    scale: Option<u16>,
    appearance: Option<(u8, u8, u8, bool)>,
}
impl Layout {
    fn capture_ui(&mut self) {
        use crate::knobs::*;
        use std::sync::atomic::Ordering::Relaxed;
        self.appearance = Some((
            MENU_SIDE.load(Relaxed),
            (MENU_OPACITY.get() * 100.).round() as u8,
            MENU_MOTION.load(Relaxed),
            PREVIEWS.load(Relaxed),
        ));
        self.scale = Some((MENU_SCALE.get() * 100.).round() as u16);
    }
    fn apply_ui(&self) {
        use crate::knobs::*;
        use std::sync::atomic::Ordering::Relaxed;
        if let Some(scale) = self.scale {
            MENU_SCALE.set(f32::from(scale) / 100.0);
        }
        if let Some((side, opacity, motion, preview)) = self.appearance {
            MENU_SIDE.store(side, Relaxed);
            MENU_OPACITY.set(f32::from(opacity) / 100.);
            MENU_MOTION.store(motion, Relaxed);
            PREVIEWS.store(preview, Relaxed);
        }
    }
    fn add_default_noclip(&mut self) {
        if !self.keys.contains_key(NOCLIP) && !self.keys.values().any(|&c| c == NUM7) {
            self.keys.insert(NOCLIP, NUM7);
        }
    }
    fn default_order(&mut self){
        if !self.keys.contains_key(ORDER) && !self.keys.values().any(|&c|c==NUM1){
            self.keys.insert(ORDER,NUM1);
        }
    }
    fn text(&self) -> String {
        let mut s = String::from("[local06]\n");
        // An explicit clear survives the next load. Pre-Num7 profiles had no entry.
        if !self.keys.contains_key(NOCLIP) {
            s.push_str("key.more.noclip = off\n");
        }
        if !self.keys.contains_key(ORDER){s.push_str("key.world.squad_attack = off\n");}
        for (id, key) in &self.keys {
            s.push_str(&format!("key.{id} = {}\n", key.name()));
        }
        s.push_str(&format!("menu_mode = {}\n", self.menu_mode));
        s.push_str(&format!("click = {}\n", self.click));
        if let Some(n) = self.scale {
            s.push_str(&format!("scale = {n}\n"));
        }
        if let Some((side, op, m, p)) = self.appearance {
            s.push_str(&format!("ui = {side} {op} {m} {p}\n"));
        }
        for (id, state) in &self.states {
            s.push_str(&format!("on.{id} = {state}\n"));
        }
        s
    }
    fn parse(s: &str, items: &BTreeMap<Id, Item>, base: &Layout) -> Option<Self> {
        let mut out = Self::default();
        let mut noclip_seen = false;
        let mut order_seen=false;
        let mut lines = s.lines();
        if lines.next() != Some("[local06]") {
            return None;
        }
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let (kind, val) = line.split_once(" = ")?;
            if kind == "menu_mode" {
                out.menu_mode = val.parse::<u8>().ok().filter(|n| *n <= 2)?;
            } else if kind == "click" {
                out.click = val.parse().ok()?;
            } else if kind == "ui" {
                let mut p = val.split_whitespace();
                out.appearance = Some((
                    p.next()?.parse::<u8>().ok()?.min(1),
                    p.next()?.parse::<u8>().ok()?.clamp(80, 100),
                    p.next()?.parse::<u8>().ok()?.min(2),
                    p.next()?.parse().ok()?,
                ));
                if p.next().is_some() {
                    return None;
                }
            } else if kind == "scale" {
                out.scale = Some(val.parse::<u16>().ok()?.clamp(60, 160));
            } else if let Some(k) = kind.strip_prefix("on.") {
                let row = items.get(k)?;
                if !remember(row) {
                    return None;
                }
                out.states.insert(row.id, val.parse().ok()?);
            } else {
                let name = kind.strip_prefix("key.")?;
                let id = items
                    .get(name)
                    .map(|i| i.id)
                    .or_else(|| base.keys.get_key_value(name).map(|(&id, _)| id))?;
                if id==ORDER{if order_seen{return None}order_seen=true;if val=="off"{continue}}
                if id == NOCLIP {
                    if noclip_seen {
                        return None;
                    }
                    noclip_seen = true;
                    if val == "off" {
                        continue;
                    }
                }
                let chord = hotkeys::parse_chord(val).ok()?;
                if (!allowed(chord) && base.keys.get(id) != Some(&chord))
                    || out.keys.values().any(|&other| other == chord)
                    || out.keys.insert(id, chord).is_some()
                {
                    return None;
                }
            }
        }
        if !order_seen && items.contains_key(ORDER){out.default_order();}
        if !noclip_seen {
            out.add_default_noclip();
        }
        Some(out)
    }
    fn save(&self, path: &Path) -> std::io::Result<()> {
        write_settings(path, &self.text())
    }
}

pub(crate) fn write_settings(path: &Path, text: &str) -> std::io::Result<()> {
        use std::io::Write;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let result = (|| {
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(tmp);
        }
        result
}

fn allowed(c: Chord) -> bool {
    // Num7/9 are shared with aircraft yaw by explicit choice.
    !c.alt
        && c.vk != b'M'
        && hotkeys::refused(c).is_none()
        && matches!(c.vk,0x2d | b'0'..=b'9' | b'A'..=b'Z' | 0x61 | 0x63 | crate::input::VK_NUMPAD7 | crate::input::VK_NUMPAD9 | 0x7a..=0x87)
}
fn eligible(i: &Item) -> bool {
    let id = i.id;
    matches!(i.kind, Kind::Action | Kind::Toggle)
        && !i.header
        && !i.badge.has(Badge::BROKEN)
        && !i.badge.has(Badge::PENDING)
        && [
            "player.",
            "world.",
            "time.",
            "teleport.",
            "vehicle.",
            "more.",
            "weather.",
            "info.",
            "weapons.loadout",
            "swap.",
        ]
        .iter()
        .any(|p| id.starts_with(p))
        && !id.starts_with("world.skip")
        && !id.contains("mission_patches")
        && !id.contains("money")
        && !matches!(
            id,
            "more.veh_explode"
                | "world.clear_area"
                | "more.veh_register"
                | "more.veh_remove_tracker"
        )
}
fn remember(i: &Item) -> bool {
    matches!(i.kind, Kind::Toggle)
        && !matches!(
            i.id,
            "more.freeze"
                | "more.noclip"
                | "vehicle.engine"
                | "more.peds_flee"
                | "more.no_npcs"
                | "time.system"
        )
}
#[derive(Default)]
pub(crate) struct Response {
    pub eat: bool,
    pub actions: Vec<Action>,
    pub notice: Option<(String, bool)>,
}
pub(crate) struct Live {
    pub path: Option<PathBuf>,
    pub order: crate::ordering::Order,
    base: Layout,
    pending: BTreeMap<Id, bool>,
    retry: Option<std::time::Instant>,
    items: BTreeMap<Id, Item>,
    layout: Layout,
    capture: Option<Id>,
    prev: [bool; 256],
    wait: Option<u8>,
    focused: bool,
    pub warning: Option<String>,
}

impl Live {
    pub fn new(pages: &[Page], base: &Bindings, path: Option<PathBuf>) -> Live {
        let mut items = BTreeMap::new();
        for item in pages.iter().flat_map(|p| &p.items).filter(|i| eligible(i)) {
            items.entry(item.id).or_insert_with(|| item.clone());
        }
        items.insert(MENU, Item::new(MENU, "選單開關", "", Kind::Action));
        let mut layout = Layout::default();
        for (action, key) in hotkeys::ACTIONS.iter().zip(base.0) {
            if let Some(k) = key {
                layout.keys.insert(action.item, k);
            }
        }
        if !layout.keys.values().any(|&c| c == NUM3) {
            layout.keys.insert(CORE[0], NUM3);
        }
        layout.add_default_noclip();
        if items.contains_key(ORDER){layout.default_order();}
        let base = layout.clone();
        let mut warning = None;
        if let Some(file) = &path {
            match std::fs::read_to_string(file) {
                Ok(s) => match Layout::parse(&s, &items, &layout) {
                    Some(saved) => layout = saved,
                    None => warning = Some("Invalid ghst-hotkeys.ini. Using defaults.".into()),
                },
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    warning = Some("Cannot read ghst-hotkeys.ini. Using defaults.".into())
                }
                _ => {}
            }
        }
        let order = path.as_deref().map(crate::ordering::Order::read).transpose()
            .unwrap_or_else(|_| {
                warning = Some("選單排序讀取失敗，已使用預設順序".into());
                None
            }).unwrap_or_default();
        layout.apply_ui();
        Self {
            path,
            order,
            items,
            base,
            pending: layout.states.clone(),
            retry: None,
            layout,
            capture: None,
            prev: [false; 256],
            wait: None,
            focused: false,
            warning,
        }
    }

    pub fn ids(&self) -> Vec<Id> {
        CORE.iter()
            .copied()
            .chain(std::iter::once(NOCLIP))
            .filter(|id| self.items.contains_key(id))
            .chain(
                self.items
                    .keys()
                    .copied()
                    .filter(|id| !CORE.contains(id) && *id != MENU && *id != NOCLIP),
            )
            .collect()
    }
    pub fn can_toggle(&self, id: Id) -> bool {
        self.items.get(id).is_some_and(remember)
    }
    pub fn click(&self) -> bool {
        self.layout.click
    }
    pub fn capturing(&self) -> bool {
        self.capture.is_some()
    }
    pub fn start_capture(&mut self, id: Id) {
        if self.items.contains_key(id) {
            self.capture = Some(id);
            self.prev[0x0d] = true;
            self.prev[0x65] = true;
            self.prev[crate::input::VK_NUMPAD6 as usize] = true;
            self.prev[crate::input::VK_CLEAR as usize] = true;
            self.prev[crate::input::VK_RIGHT as usize] = true;
        }
    }
    // Map both physical keys to one edge before repeat handling. The stock
    // library keeps its own defaults; 06 disables its vehicle and heat keys.
    pub fn menu_key(&self, vk: u8) -> Option<u8> {
        match (self.layout.menu_mode, vk) {
            (1, F5) | (2, F4) => None,
            (_, F5) => Some(F4),
            _ => Some(vk),
        }
    }
    fn menu_label(&self) -> &'static str {
        match self.layout.menu_mode {
            1 => "F4",
            2 => "F5",
            _ => "F4 / F5",
        }
    }
    pub fn cycle_menu(&mut self, backwards: bool) -> Result<String, String> {
        let mut next = self.layout.clone();
        next.menu_mode = (next.menu_mode + if backwards { 2 } else { 1 }) % 3;
        self.commit(next)?;
        Ok(format!("選單按鍵已儲存  {}", self.menu_label()))
    }
    pub fn key(&self, id: Id) -> String {
        let key = self.layout.keys.get(id).map(|c| c.name());
        if id == MENU {
            let main = self.menu_label();
            key.map_or_else(|| main.into(), |k| format!("{main} / {k}"))
        } else {
            key.unwrap_or_else(|| "未設定".into())
        }
    }
    pub fn decorate(&self, v: &mut View, menu: &Menu) {
        let keys = v.caption == KEYS;
        if let Some(first) = menu.page().items.first()
            && let Some(search) = &v.search
        {
            let unit = if crate::desk::vehicle_group(first.id) {
                Some("類")
            } else if first.id.starts_with("work.") {
                Some("項")
            } else if first.id.starts_with("model.") {
                Some("款")
            } else {
                None
            };
            if let Some(unit) = unit {
                v.counter = if search.query.is_empty() {
                    format!("共 {} {unit}", search.total)
                } else {
                    format!("{} / {} {unit}", search.shown, search.total)
                };
            }
        }
        if menu.weapon_page()
            && let Some(search) = &v.search
        {
            v.counter = if search.query.is_empty() {
                format!("共 {} 項", search.total)
            } else {
                format!("{} / {} 項", search.shown, search.total)
            };
        }
        if keys || v.search.is_none() || v.search.as_ref().is_some_and(|s| s.query.is_empty()) {
            for (row, item) in v
                .rows
                .iter_mut()
                .zip(menu.page().items.iter().skip(v.scroll))
            {
                if keys {
                    row.enabled = true;
                    row.right = Right::Nothing;
                    row.chip = Some(self.key(item.id));
                } else if item.id == "go.menu_mode" {
                    row.right = Right::Value(self.menu_label().into());
                } else if item.id == "go.style" {
                    row.right = Right::Toggle(self.click());
                } else if self.layout.keys.contains_key(item.id) {
                    row.chip = Some(self.key(item.id));
                }
            }
        }
        if menu.sorting() {
            if matches!(v.footer_kind, FooterKind::Help | FooterKind::Warn) {
                v.footer = SORT_HELP.into();
                v.footer_warns = false;
                v.footer_kind = FooterKind::Help;
            }
            return;
        }
        if self.capturing() {
            v.footer = "請按新快捷鍵    Del 清除    Esc 取消".into();
            v.footer_kind = FooterKind::Working;
            v.footer_warns = false;
            v.footer_progress = None;
            v.footer_fade = 1.0;
        } else if let Some(q) = v.search.as_ref()
            && let Some(floor) = q.weapon_floor
        {
            if v.footer_kind == FooterKind::Help {
                v.footer = if q.shown == 0 {
                    "找不到項目   退格刪字   Esc 清除"
                } else if floor {
                    "↑↓ 選擇   Enter 放地面   Esc 清除"
                } else {
                    "↑↓ 選擇   Enter 給角色   Esc 清除"
                }.into();
            }
        } else if menu.searching() && menu.weapon_page() {
            v.footer = "輸入名稱   ↑↓ 選擇   Enter 執行   Esc 取消".into();
            v.footer_kind = FooterKind::Help;
            v.footer_warns = false;
            v.footer_fade = 1.;
        } else if menu.searching() {
            v.footer = "輸入英文    Enter 保留結果    Esc 清除    Backspace 刪字".into();
            v.footer_kind = FooterKind::Help;
            v.footer_warns = false;
            v.footer_fade = 1.;
        } else if keys && matches!(v.footer_kind, FooterKind::Help | FooterKind::Warn) {
            v.footer = "Enter 改鍵    Del 清除    修改後自動儲存".into();
            v.footer_kind = FooterKind::Help;
            v.footer_warns = false;
        } else if v.footer_kind == FooterKind::Help
            && let Some(i) = menu.selected()
        {
            v.footer = match i.id {
                "world.waypoint" => "M 設導航點    乘車時連人帶車傳送",
                NOCLIP => "WASD 隨鏡頭平移    空白升 / Ctrl 降    Shift 加速",
                "go.style" => "切換直式清單與雙欄介面，兩者共用設定",
                "go.menu_mode" => "Enter 或小鍵盤 6 切換，立即儲存",
                "world.companion" => "按 Enter 或小鍵盤 6 生成一名同伴，成功後顯示隊員編號",
                "world.squad_select" => "選擇已加入的隊員；新增請用本頁第一列「生成同伴」",
                "more.explosive" => "一般槍械命中地面、牆面或人物時爆炸",
                "world.prop" => "生成物件    Enter 確認",
                _ if v.caption == "角色" && i.id.starts_with("ped.") => {
                    "Enter 切換角色    按 / 搜尋    PgUp / PgDn 翻頁"
                }
                "variant.digger_claw" => "5 / 6 生成新車，等候夾爪確認後再上車",
                "go.fleet" => "依用途挑車    工程、拖吊、救援與勤務",
                id if id.starts_with("hdr.fleet.") => "5 / 6 查看車款    / 搜尋英文車名",
                id if id.starts_with("work.") => crate::fleet::find(id).map_or("功能車", |r|r.help()),
                _ if crate::desk::weapon_group(i.id) => {
                    "Enter 查看分類    Esc 返回    / 搜尋全部"
                }
                _ if crate::desk::vehicle_group(i.id) => {
                    "5 / 6 進入車種    Esc 返回    / 搜尋車名"
                }
                _ if crate::spawn_zh::on_page(&v.caption) && i.id.starts_with("model.") => {
                    "5 / 6 生成載具    Esc 返回    / 搜尋    PgUp / PgDn 翻頁"
                }
                "weapons.pickup" => "按 Enter 切換隨身或地面，滿欄會掉落舊裝備",
                _ if menu.weapon_page() && (i.id.starts_with("weapon.") || i.id == "weapons.loadout" || i.id.starts_with("more.weapons_")) => {
                    if crate::config::weapon_pickups() {
                        "地面　已有同款會嘗試補回　Esc 返回"
                    } else {
                        "隨身　滿欄會掉落舊裝備　/ 搜尋　Esc 返回"
                    }
                }
                "go.keys" => "在遊戲中設定快捷鍵，立即生效",
                "go.save06" => "另存一份目前設定，之後可手動載入",
                "go.load06" => "將上次手動儲存的配置設為目前預設",
                "go.settings" => "切換介面、設定快捷鍵或儲存配置",
                _ if self.items.contains_key(i.id) => "Enter 執行或切換    設定 > 快捷鍵 可改鍵",
                _ if matches!(i.kind, Kind::Number { .. } | Kind::Choice(_)) => {
                    "小鍵盤 − / + 調值    左右鍵切分類"
                }
                _ if matches!(i.kind, Kind::Submenu(_)) => NAVIGATION_HELP,
                _ => return,
            }
            .into();
        }
    }
    fn commit(&mut self, layout: Layout) -> Result<(), String> {
        let path = self.path.as_ref().ok_or("找不到設定目錄")?;
        layout
            .save(path)
            .map_err(|_| "寫入失敗，已保留原設定".to_string())?;
        self.layout = layout;
        Ok(())
    }
    pub fn style(&mut self) -> Result<String, String> {
        let mut next = self.layout.clone();
        next.click = !next.click;
        self.commit(next)?;
        Ok(if self.click() {
            "雙欄介面已儲存"
        } else {
            "直式清單已儲存"
        }
        .into())
    }
    pub fn profile(&mut self, load: bool) -> Result<String, String> {
        let file = self
            .path
            .as_ref()
            .ok_or("找不到設定目錄")?
            .with_file_name("ghst-profile.ini");
        if load {
            let s = std::fs::read_to_string(file).map_err(|_| "請先儲存一份配置")?;
            let mut next = Layout::parse(&s, &self.items, &self.base).ok_or("配置格式錯誤")?;
            for &id in self.layout.states.keys() {
                next.states.entry(id).or_insert(false);
            }
            self.commit(next)?;
            self.pending = self.layout.states.clone();
            self.retry = None;
            self.layout.apply_ui();
            Ok("已載入配置並設為預設".into())
        } else {
            let mut snapshot = self.layout.clone();
            snapshot.capture_ui();
            snapshot.save(&file).map_err(|_| "無法儲存配置")?;
            Ok("已另存目前配置".into())
        }
    }
    pub fn scale(&mut self) -> Result<(), String> {
        let mut next = self.layout.clone();
        next.capture_ui();
        self.commit(next)
    }
    pub fn run(
        &mut self,
        backend: &mut impl Backend,
        id: Id,
        toggle: bool,
    ) -> Result<Option<String>, String> {
        backend.available(id)?;
        let on = !matches!(backend.value(id), Value::Bool(true));
        let msg = backend.set(id, if toggle { Value::Bool(on) } else { Value::None })?;
        if toggle && self.items.get(id).is_some_and(remember) {
            self.pending.remove(id);
            let mut next = self.layout.clone();
            next.states.insert(id, on);
            self.commit(next)
                .map_err(|_| "本次已切換，但無法寫入預設值".to_string())?;
        }
        Ok(msg)
    }
    pub fn restore(&mut self, backend: &mut impl Backend) {
        if self.pending.is_empty() || self.retry.is_some_and(|at| at.elapsed().as_millis() < 850) {
            return;
        }
        self.retry = Some(std::time::Instant::now());
        self.pending.retain(|&id, want| {
            if backend.available(id).is_err() {
                return true;
            }
            if backend.value(id) == Value::Bool(*want) {
                return false;
            }
            backend.set(id, Value::Bool(*want)).is_err()
        });
    }
    fn bind(&mut self, id: Id, chord: Option<Chord>) -> Result<String, String> {
        let mut next = self.layout.clone();
        let msg = if let Some(c) = chord {
            if !allowed(c) {
                return Err("保留按鍵，請換鍵或使用 Ctrl 組合鍵".into());
            }
            if let Some((&other, _)) = next.keys.iter().find(|&(&k, &v)| k != id && v == c) {
                return Err(format!(
                    "{} 已用於 {}，請先清除",
                    c.name(),
                    self.items
                        .get(other)
                        .map_or(other, |i| crate::desk::label(i.id, i.label))
                ));
            }
            next.keys.insert(id, c);
            format!("已儲存 {}", c.name())
        } else {
            next.keys.remove(id);
            "已清除快捷鍵".to_owned()
        };
        self.commit(next)?;
        Ok(msg)
    }
    pub fn guard(&self) -> u16 {
        if self.capture.is_some() {
            256
        } else {
            u16::from(self.wait.unwrap_or(0))
        }
    }
    fn action(&self, id: Id, chord: Chord) -> Option<Action> {
        if let Some(a) = hotkeys::ACTIONS.iter().find(|a| a.item == id) {
            return Some(*a);
        }
        let row = self.items.get(id)?;
        Some(Action {
            name: id,
            default: chord,
            viper: "",
            item: id,
            toggle: matches!(row.kind, Kind::Toggle),
        })
    }

    // Read assigned keys during play. Expand the set only during explicit key capture.
    pub fn poll(&mut self, focused: bool, menu: &Menu, down: impl Fn(u8) -> bool) -> Response {
        let mut r = Response::default();
        if !focused {
            self.focused = false;
            self.wait = None;
            self.capture = None;
            self.prev.fill(false);
            return r;
        }
        let mut now = [false; 256];
        let open = menu.is_open();
        let first = !self.focused;
        self.focused = true;
        if !open {
            self.capture = None;
        }
        for c in self.layout.keys.values() {
            now[c.vk as usize] = down(c.vk);
        }
        if open {
            now[DEL as usize] = down(DEL);
        }
        if let Some(k) = self.wait {
            now[k as usize] = down(k);
            if !now[k as usize] {
                self.wait = None;
            }
            r.eat = true;
        } else if let Some(id) = self.capture {
            r.eat = true;
            let mut pressed = None;
            for k in (0x08u8..=0x87).filter(|&k| !matches!(k,0x10..=0x12|0x14|0x5b..=0x5d)) {
                now[k as usize] = down(k);
                if !first && now[k as usize] && !self.prev[k as usize] && pressed.is_none() {
                    pressed = Some(k);
                }
            }
            if let Some(k) = pressed {
                self.capture = None;
                self.wait = Some(k);
                let result = match k {
                    ESC | F4 | F5 => Ok("已取消".to_owned()),
                    DEL => self.bind(id, None),
                    _ => self.bind(
                        id,
                        Some(Chord {
                            vk: k,
                            ctrl: down(0x11),
                            shift: down(0x10),
                            alt: down(0x12),
                        }),
                    ),
                };

                r.notice = Some(match result {
                    Ok(s) => (s, false),
                    Err(s) => (s, true),
                });
            }
        } else if !first
            && open
            && !menu.sorting()
            && menu.page().title == KEYS
            && now[DEL as usize]
            && !self.prev[DEL as usize]
        {
            r.eat = true;
            if let Some(id) = menu.selected().map(|i| i.id) {
                r.notice = Some(match self.bind(id, None) {
                    Ok(msg) => (msg, false),
                    Err(e) => (e, true),
                });
            }
        } else if !first
            && !(open && (menu.searching() || menu.page().title == KEYS))
            && !down(F4)
            && !down(F5)
        {
            for (&id, &c) in &self.layout.keys {
                if menu.sorting() && id != MENU {
                    continue;
                }
                if now[c.vk as usize]
                    && !self.prev[c.vk as usize]
                    && c.held(&down)
                    && let Some(a) = self.action(id, c)
                {
                    r.actions.push(a);
                }
            }
        }
        self.prev = now;
        r
    }
}

#[cfg(test)]
mod atlas_tests {
    use super::*;
    use crate::model::{Backend, Input, Value};
    #[derive(Default)]
    struct Fake {
        calls: Vec<(Id, Value)>,
    }
    impl Backend for Fake {
        fn available(&self, _: Id) -> Result<(), String> {
            Ok(())
        }
        fn value(&self, id: Id) -> Value {
            self.calls
                .iter()
                .rev()
                .find(|(k, _)| *k == id)
                .map_or(Value::Bool(false), |(_, v)| *v)
        }
        fn set(&mut self, id: Id, val: Value) -> Result<Option<String>, String> {
            self.calls.push((id, val));
            Ok(None)
        }
    }
    fn base() -> Bindings {
        let mut out = Bindings([None; hotkeys::ACTIONS.len()]);
        for (i, a) in hotkeys::ACTIONS.iter().enumerate() {
            out.0[i] = match a.item {
                "player.never_wanted" => Some(Chord::key(0x7a)),
                "player.god" => Some(Chord::key(0x7b)),
                "player.ammo" => Some(Chord::key(0x2d)),
                _ => None,
            };
        }
        out
    }
    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("ghst-atlas-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        p.join("keys.ini")
    }
    fn cleanup(file: &Path) {
        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_file(file.with_file_name("ghst-profile.ini"));
        std::fs::remove_dir(file.parent().unwrap()).unwrap();
    }
    #[test]
    fn atlas_num3_edge_focus_and_map_independent() {
        let p = crate::tree::pages();
        let mut l = Live::new(&p, &base(), None);
        let m = Menu::new(crate::desk::arrange(p, &l), 12);
        if let Some(file) = std::env::var_os("GHST_06_ACTUAL_INI") {
            let (cfg, warnings) = crate::config::parse(&std::fs::read_to_string(file).unwrap());
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_eq!(cfg.keys, base());
        }
        assert_eq!(l.key(CORE[0]), "Num3");
        assert!(l.poll(true, &m, |_| false).actions.is_empty());
        assert!(l.poll(true, &m, |k| k == b'3').actions.is_empty());
        assert_eq!(l.poll(true, &m, |k| k == 0x63).actions[0].item, CORE[0]);
        assert!(l.poll(true, &m, |k| k == 0x63).actions.is_empty());
        assert!(l.poll(false, &m, |_| true).actions.is_empty());
        assert!(l.poll(true, &m, |k| k == 0x63).actions.is_empty());
        for (key, id) in [
            (0x7a, CORE[1]),
            (0x7b, CORE[2]),
            (0x2d, CORE[3]),
            (0x63, CORE[0]),
        ] {
            l.poll(true, &m, |_| false);
            let r = l.poll(true, &m, |k| k == key);
            assert_eq!(r.actions.len(), 1);
            assert_eq!(r.actions[0].item, id);
        }
    }
    #[test]
    fn atlas_hotkey_edit_cancel_collision_save_reopen_clear() {
        let f = tmp("rebind");
        let p = crate::tree::pages();
        let mut l = Live::new(&p, &base(), Some(f.clone()));
        let mut m = Menu::new(crate::desk::arrange(p.clone(), &l), 12);
        let mut b = Fake::default();
        m.handle(Input::Toggle, &mut b);
        m.jump_to(20);
        let poll = |l: &mut Live, keys: &[u8]| l.poll(true, &m, |k| keys.contains(&k));
        poll(&mut l, &[]);
        for bad in [0x7a, F4, ESC, b'M', 0x62, 0x79] {
            l.start_capture(CORE[0]);
            assert!(poll(&mut l, &[bad]).eat);
            poll(&mut l, &[]);
            assert_eq!(l.key(CORE[0]), "Num3");
        }
        l.start_capture(CORE[0]);
        assert!(poll(&mut l, &[0x0d]).eat);
        assert!(l.capturing());
        poll(&mut l, &[]);
        assert!(poll(&mut l, &[0x11, b'K']).eat);
        poll(&mut l, &[]);
        assert_eq!(l.key(CORE[0]), "Ctrl+K");
        let mut l = Live::new(&p, &base(), Some(f.clone()));
        assert_eq!(l.key(CORE[0]), "Ctrl+K");
        l.start_capture(CORE[0]);
        poll(&mut l, &[]);
        poll(&mut l, &[DEL]);
        let mut l = Live::new(&p, &base(), Some(f.clone()));
        assert_eq!(l.key(CORE[0]), "未設定");
        l.bind(CORE[0], Some(NUM3)).unwrap();
        assert_eq!(l.key(CORE[0]), "Num3");
        cleanup(&f);
    }
    #[test]
    fn atlas_latest_switches_shared_no_one_shot_replay() {
        let _one = crate::knobs::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let f = tmp("profile");
        let p = crate::tree::pages();
        let create = || Live::new(&p, &base(), Some(f.clone()));
        let mut l = create();
        let mut b = Fake::default();
        assert!(!l.click());
        l.style().unwrap();
        for id in &CORE[1..] {
            l.run(&mut b, id, true).unwrap();
        }
        l.run(&mut b, CORE[0], false).unwrap();
        l.profile(false).unwrap();
        l.run(&mut b, CORE[1], true).unwrap();
        l.run(&mut b, "player.heal", false).unwrap();
        let mut l = create();
        assert!(l.click());
        let mut b = Fake::default();
        l.restore(&mut b);
        assert_eq!(b.calls.len(), 2);
        assert_eq!(b.value(CORE[1]), Value::Bool(false));
        l.profile(true).unwrap();
        l.restore(&mut b);
        assert_eq!(b.calls.len(), 3);
        for &(id, state) in &b.calls {
            assert!(CORE[1..].contains(&id));
            assert_eq!(state, Value::Bool(true));
        }
        cleanup(&f);
    }
    #[test]
    fn atlas_no_invalid_keys_or_data_loss() {
        let p = crate::tree::pages();
        let mut live = Live::new(&p, &base(), None);
        let old = live.layout.clone();
        assert!(live.bind(CORE[0], Some(Chord::key(0x61))).is_err());
        assert_eq!(old, live.layout);
        for text in [
            "[local06]\nkey.world.waypoint = F4\n",
            "[local06]\non.world.waypoint = true",
            "[local06]\nkey.player.god = F12\nkey.player.ammo = F12",
            "[local06]\non.unknown = true",
        ] {
            assert!(Layout::parse(text, &live.items, &live.base).is_none());
        }
    }

    #[test]
    fn num7_old_settings_migrate_and_clear_stays_cleared() {
        let p = crate::tree::pages();
        let f = tmp("seven");
        let file=std::env::var_os("GHST_06_LIVE_INI").map(|file|std::fs::read_to_string(file).unwrap())
           .unwrap_or_else(||"[local06]\nkey.world.waypoint = Num3\nkey.player.god = F12\non.player.god = true\nclick = false\n".to_owned());
        std::fs::write(&f, &file).unwrap();
        let create = || Live::new(&p, &base(), Some(f.clone()));
        let mut l = create();
        assert!(l.warning.is_none());
        assert_eq!(l.key(NOCLIP), "Num7");
        assert_eq!(l.key(CORE[0]), "Num3");
        for line in file.lines().filter(|s| !s.is_empty()) {
            assert!(l.layout.text().lines().any(|saved| saved == line), "{line}");
        }
        assert!(!l.layout.keys.values().any(|key| key.vk == 0x69));
        assert!(l.bind("player.heal", Some(NUM7)).is_err());
        assert!(l.bind("player.heal", Some(Chord::key(0x69))).is_ok());
        l.bind(NOCLIP, None).unwrap();
        let mut l = create();
        assert_eq!(l.key(NOCLIP), "未設定");
        assert_eq!(l.key("player.heal"), "Num9");
        assert_eq!(l.key(ORDER),"Num1");
        assert!(l.bind(NOCLIP, Some(NUM1)).is_err());
        l.bind(ORDER,None).unwrap();
        assert_eq!(create().key(ORDER),"未設定");
        l.bind(NOCLIP, Some(Chord::key(0x61))).unwrap();
        assert_eq!(create().key(NOCLIP), "Num1");
        assert!(
            Layout::parse(
                "[local06]\nkey.more.noclip = off\nkey.more.noclip = Num7\n",
                &l.items,
                &l.base
            )
            .is_none()
        );
        cleanup(&f);
    }
    #[test]
    fn companion_order_uses_one_edge_and_respects_legacy_bindings() {
        let p=crate::tree::pages();
        let mut live=Live::new(&p,&base(),None);
        let m=Menu::new(crate::desk::arrange(p,&live),12);
        live.poll(true,&m,|_|false);
        assert!(live.poll(true,&m,|k|k==2).actions.is_empty()); // RMB alone
        let actions=live.poll(true,&m,|k|k==2||k==0x61).actions;
        assert_eq!(actions.len(),1);
        assert_eq!(actions[0].item,ORDER);
        assert!(live.poll(true,&m,|k|k==2||k==0x61).actions.is_empty());
        let old=Layout::parse("[local06]\nkey.player.heal = Num1\n",&live.items,&live.base).unwrap();
        assert!(!old.keys.contains_key(ORDER));
        assert_eq!(old.keys.get("player.heal"),Some(&NUM1));
    }
    #[test]
    fn num7_noclip_toggles_once_per_press_num9_rebind_and_focus() {
        let p = crate::tree::pages();
        let f = tmp("nine");
        let mut l = Live::new(&p, &base(), Some(f.clone()));
        let mut m = Menu::new(crate::desk::arrange(p, &l), 12);
        let mut b = Fake::default();
        l.poll(true, &m, |_| false);
        for k in [b'7', 0x69, b'9'] {
            assert!(l.poll(true, &m, |vk| vk == k).actions.is_empty());
        }
        for state in [true, false] {
            l.poll(true, &m, |_| false);
            let a = l.poll(true, &m, |k| k == 0x67).actions;
            assert_eq!(a.len(), 1);
            assert!(a[0].toggle);
            assert_eq!(a[0].item, NOCLIP);
            l.run(&mut b, a[0].item, a[0].toggle).unwrap();
            assert_eq!(b.value(NOCLIP), Value::Bool(state));
            assert!(!l.layout.states.contains_key(NOCLIP));
            assert!(l.poll(true, &m, |k| k == 0x67).actions.is_empty());
        }
        assert!(l.poll(false, &m, |_| true).actions.is_empty());
        assert!(l.poll(true, &m, |k| k == 0x67).actions.is_empty());
        m.handle(Input::Toggle, &mut b);
        m.jump_to(20);
        l.poll(true, &m, |_| false);
        l.start_capture("player.heal");
        let r = l.poll(true, &m, |k| k == 0x69);
        assert!(r.eat && r.actions.is_empty());
        assert_eq!(l.key("player.heal"), "Num9");
        l.poll(true, &m, |_| false);
        assert!(l.poll(true, &m, |k| k == 0x67).actions.is_empty());
        m.handle(Input::Toggle, &mut b);
        l.poll(true, &m, |_| false);
        assert_eq!(
            l.poll(true, &m, |k| k == 0x69).actions[0].item,
            "player.heal"
        );
        cleanup(&f);
    }
    #[test]
    fn browse_keys_keep_actions_paging_and_categories_separate() {
        use crate::input::{
            Held, Keys, VK_LEFT, VK_NUMPAD4, VK_NUMPAD6, VK_NUMPAD7, VK_NUMPAD9, VK_RIGHT,
        };
        let p = crate::tree::pages();
        let l = Live::new(&p, &base(), None);
        let mut m = Menu::new(crate::desk::arrange(p, &l), 12);
        let mut b = Fake::default();
        let fire = |vk| Keys::default().step(Held::of_keys([vk]), std::time::Instant::now());
        m.handle(Input::Toggle, &mut b);
        for (vk, title) in [(VK_RIGHT, "生成器"), (VK_LEFT, "本機")] {
            let events = fire(vk);
            assert_eq!(events.len(), 1);
            m.handle(events[0], &mut b);
            assert_eq!(m.page().title, title);
        }
        for vk in [VK_NUMPAD7, VK_NUMPAD9] {
            assert!(fire(vk).is_empty());
        }
        assert_eq!(fire(VK_NUMPAD4), [Input::Back]);
        assert_eq!(fire(crate::input::VK_NUMPAD5), [Input::Select]);
        assert_eq!(fire(crate::input::VK_CLEAR), [Input::Select]);
        assert_eq!(fire(VK_NUMPAD6), [Input::Select]);
        assert!(m.jump_to(20));
        m.handle(fire(crate::input::VK_NEXT)[0], &mut b);
        assert_eq!(m.view(&b).scroll, 12);
        m.handle(fire(crate::input::VK_PRIOR)[0], &mut b);
        assert_eq!(m.view(&b).scroll, 0);
    }

    #[test]
    fn num7_menu_alias_switch_and_persist() {
        use crate::input::Held;
        let _one = crate::knobs::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let p = crate::tree::pages();
        let f = tmp("alias");
        let create = || Live::new(&p, &base(), Some(f.clone()));
        let mut l = create();
        let opens = |l: &Live, keys: &[u8]| {
            Held::of_keys(keys.iter().copied().filter_map(|k| l.menu_key(k))).has(Input::Toggle)
        };
        assert!(opens(&l, &[F4]) && opens(&l, &[F5]) && opens(&l, &[F4, F5]));
        assert_eq!(l.key(MENU), "F4 / F5");
        let mut m = Menu::new(crate::desk::arrange(p.clone(), &l), 12);
        let mut b = Fake::default();
        m.handle(Input::Toggle, &mut b);
        l.poll(true, &m, |_| false);
        l.start_capture(NOCLIP);
        let r = l.poll(true, &m, |k| k == F5);
        assert!(r.eat && r.actions.is_empty() && l.key(NOCLIP) == "Num7");
        l.poll(true, &m, |_| false);
        for (back, four, five) in [
            (false, true, false),
            (false, false, true),
            (false, true, true),
            (true, false, true),
        ] {
            l.cycle_menu(back).unwrap();
            l = create();
            assert_eq!(opens(&l, &[F4]), four);
            assert_eq!(opens(&l, &[F5]), five);
            assert_eq!(l.key(NOCLIP), "Num7");
        }
        cleanup(&f);
    }
    #[cfg(windows)]
    #[test]
    fn companion_management_opens_with_spawn_and_renders_chinese() {
        let p = crate::tree::pages();
        let live = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &live);
        let link = layout[1].items.iter().find(|r| r.id == "go.squad").unwrap();
        let Kind::Submenu(index) = link.kind else { panic!("missing management page") };
        let squad = &layout[index];
        assert_eq!(squad.items[0].id, "world.companion");
        assert!(matches!(squad.items[0].kind, Kind::Action));
        let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
        for text in squad.items.iter().flat_map(|i| [i.label, i.help]).chain([
            "目前沒有同伴，請先按本頁第一列「生成同伴」",
            "同伴生成失敗（模型）：", "隊員已加入", "指揮同伴攻擊目標", "解散選定隊員"
        ]) {
            for c in text.chars().filter(|c| !c.is_ascii()) {
                for face in [&fonts.body, &fonts.bold, &fonts.help] {
                    let g = face.glyph(c).unwrap();
                    assert!(!g.alpha.is_empty() && g.alpha != face.glyph('?').unwrap().alpha, "{c} in {text}");
                }
            }
        }
    }
    // Exercise the full set of entries seen in one story-mode session.
    // This is a UI test fixture only. The shipping catalog still validates each candidate.
    const SESSION_07: [u32; 57] = [
        0xf591e1d5, 0xcecd88ab, 0x9c7767fe, 0xa2fb1cae, 0xb6bbbe49, 0x58a6daa2,
        0xb46f4efe, 0xedda1bf8, 0x01b42dd9, 0xcf339c0d, 0xc4e9d4ed, 0x73c0e6bd,
        0x218cbd7d, 0xf6a49c8c, 0xdd26fa33, 0x7f0243fe, 0xa13bcf8e, 0xe33bf980,
        0x1f1a340c, 0x3def9f33, 0x4969611c, 0x8a545ec9, 0x8d6185fc, 0x98e79c22,
        0xa17b7528, 0xbb98e9a9, 0xd5b28de0, 0xec26da4a, 0x027df103, 0x2ada4ba0,
        0x2edafb4b, 0x304358ed, 0x3bb4edf6, 0x44b3e022, 0x535741a4, 0x573fe73a,
        0x6531e559, 0x72e7b75c, 0x92b24a47, 0xa856495a, 0xc64cc482, 0xd39bacd9,
        0xdc972f17, 0xf59f9d17, 0xfb1f3128, 0x300aea9f, 0x48281305, 0x665a20b5,
        0x74fbf8d2, 0x7b806ace, 0x9bfbea47, 0xb77a8708, 0xc35c9bf1, 0x9b1c613c,
        0xa6023444, 0xccca787d, 0xeba4bbde,
    ];

    fn preview07(name: &str, view: &crate::model::View) {
        if let Some(dir) = std::env::var_os("W07_PREVIEW") {
            let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
            for click in [false, true] {
                let layer = crate::paint::panel::render(view, &fonts, click);
                let path = PathBuf::from(&dir).join(format!("{name}-{click}.png"));
                crate::paint::write_png(&path, layer.width, layer.height, &layer.over([8,14,22,255])).unwrap();
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn weapons07_full_live_catalog_has_no_question_marks() {
        let _one = crate::knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let pages = crate::tree::pages();
        let live = Live::new(&pages, &base(), None);
        let mut menu = Menu::new(crate::desk::arrange(pages, &live), 12);
        let mut b = Fake::default();
        menu.handle(Input::Toggle, &mut b);
        menu.extend_weapons(&crate::weapons07::rows(&SESSION_07), &live.order);
        menu.jump_to(4);
        let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
        let mut ids = std::collections::BTreeSet::new();
        for row in menu.page().items.iter().chain(menu.weapon_children().flat_map(|p| &p.items)) {
            if row.id.starts_with(crate::tree::WEAPON_PREFIX) {
                assert!(ids.insert(row.id));
            }
            let label = crate::spawn_zh::label(menu.page().title, row);
            for c in label.chars().filter(|c| !c.is_whitespace()) {
                assert!(c != '?' && c != '\u{fffd}', "{label}");
                for f in [&fonts.body, &fonts.bold, &fonts.help] {
                    let g = f.glyph(c).unwrap();
                    assert!(!g.alpha.is_empty() && g.alpha != f.glyph('?').unwrap().alpha, "{label} missing {c}");
                }
            }
        }
        assert_eq!(ids.len(), 114);
        menu.handle(Input::Up, &mut b);
        let mut v = menu.view(&b);
        live.decorate(&mut v, &menu);
        assert_eq!(v.counter, "共 114 項");
        assert!(menu.page().items.iter().all(|i| !i.id.starts_with("weapon.")));
        let child_count = menu.weapon_children().count();
        assert_eq!(child_count, 17);
        println!("Validated UI fixture: {child_count} groups");
        menu.handle(Input::Down, &mut b);
        menu.handle(Input::Down, &mut b);
        let mut root = menu.view(&b);
        live.decorate(&mut root, &menu);
        preview07("overview", &root);
        menu.handle(Input::Up, &mut b);
        menu.handle(Input::Up, &mut b);
        let expected = menu.weapon_children().map(|p| (p.title, p.items.len())).collect::<Vec<_>>();
        assert_eq!(menu.selected().unwrap().id, menu.page().items.last().unwrap().id);
        menu.handle(Input::Down, &mut b);
        for _ in 0..menu.page().items.len() {
            if crate::desk::weapon_group(menu.selected().unwrap().id) { break; }
            menu.handle(Input::Down, &mut b);
        }
        for (title, size) in expected {
            assert!(size > 0);
            let parent = menu.selected().unwrap().id;
            assert!(crate::desk::weapon_group(parent));
            assert!(menu.handle(Input::Select, &mut b));
            assert_eq!(menu.page().title, title);
            assert!(crate::spawn_zh::weapon_child(title) && crate::spawn_zh::on_page(title));
            assert_eq!(menu.view(&b).search.unwrap().total, size);
            assert!(menu.page().items.iter().all(|i| ids.contains(i.id)));
            if size > 1 {
                let mut child = menu.view(&b);
                live.decorate(&mut child, &menu);
                if title == "手槍" { preview07("category", &child); }
            }
            assert!(menu.handle(Input::Escape, &mut b));
            assert_eq!(menu.selected().unwrap().id, parent);
            menu.handle(Input::Down, &mut b);
        }
        assert!(b.calls.is_empty());
        for s in ["籃球", "網球拍", "迷你美式足球", "彩蛋", "望遠鏡", "相機", "釣竿", "手電筒"] {
            assert!(menu.weapon_children().any(|p| p.items.iter()
                .any(|row| crate::spawn_zh::label(p.title, row).starts_with(s))), "{s}");
        }
        preview07("catalog", &v);
    }

    // Drive the same key mappings as the poll loop. Never set focus by row index.
    fn weapon_key(menu: &mut Menu, b: &mut Fake, vk: u8) {
        use crate::input::{Held, Keys, typable};
        let now = std::time::Instant::now();
        let mut keys = Keys::default();
        let held = Held::of_keys([vk]);
        let mut presses = keys.step(held, now);
        if menu.searching() && let Some(c) = typable(vk) {
            presses.push(Input::Type(c));
        }
        assert_eq!(presses.len(), 1, "key {vk}");
        menu.handle(presses[0], b);
        assert!(keys.step(held, now).is_empty());
        assert!(keys.step(Held::default(), now).is_empty());
    }

    #[test]
    fn weapon_group_search_stays_local_and_back_returns_to_index() {
        use crate::input::{VK_RETURN, VK_SLASH, VK_RIGHT};
        let _one = crate::knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let raw = crate::tree::pages();
        let live = Live::new(&raw, &base(), None);
        let mut menu = Menu::new(crate::desk::arrange(raw, &live), 12);
        let mut b = Fake::default();
        menu.handle(Input::Toggle, &mut b);
        menu.jump_to(4);
        let seek = |m: &mut Menu, b: &mut Fake, id| {
            for _ in 0..m.page().items.len() {
                if m.selected().unwrap().id == id { return; }
                m.handle(Input::Down, b);
            }
            panic!("group {id} missing");
        };
        seek(&mut menu, &mut b, "hdr.weapon.pistol");
        let mut groups = menu.view(&b);
        live.decorate(&mut groups, &menu);
        preview07("groups", &groups);
        menu.handle(Input::Select, &mut b);
        menu.extend_weapons(&crate::weapons07::rows(&SESSION_07), &live.order);
        assert_eq!(menu.page().title, "手槍");
        for vk in [VK_SLASH, b'S', b'T', b'U', b'N', VK_RETURN] { weapon_key(&mut menu, &mut b, vk); }
        assert!(menu.selected().is_none() && b.calls.is_empty());
        for _ in 0..2 { weapon_key(&mut menu, &mut b, 0x1b); }
        assert_eq!(menu.selected().unwrap().id, "hdr.weapon.pistol");
        seek(&mut menu, &mut b, "hdr.weapon.special07");
        menu.handle(Input::Select, &mut b);
        assert_eq!(menu.page().title, "特殊裝備");
        for vk in [VK_SLASH, b'S', b'T', b'U', b'N', VK_RIGHT, VK_RETURN] {
            weapon_key(&mut menu, &mut b, vk);
        }
        assert_eq!(b.calls, [("weapons.pickup", Value::Index(1)), ("weapon.f591e1d5", Value::None)]);
        for _ in 0..2 { weapon_key(&mut menu, &mut b, 0x1b); }
        assert_eq!(menu.selected().unwrap().id, "hdr.weapon.special07");
    }

    #[test]
    fn weapons07_shocker_with_fleet_filter_and_dispatch() {
        use crate::input::{VK_RETURN, VK_NUMPAD5, VK_NUMPAD6, VK_SLASH};
        let _one = crate::knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let pages = crate::tree::pages();
        let live = Live::new(&pages, &base(), None);
        let layout = crate::desk::arrange(pages, &live);
        assert!(layout.iter().flat_map(|p| &p.items).any(|i| i.id == "variant.digger_claw"));
        for (q, key) in [("STUN", VK_RETURN), ("SHOCKER", VK_NUMPAD5), ("COIL", VK_NUMPAD6),
                          ("TASER", VK_RETURN), ("F591E1D5", VK_RETURN)] {
            let mut menu = Menu::new(layout.clone(), 12);
            let mut b = Fake::default();
            menu.handle(Input::Toggle, &mut b);
            menu.extend_weapons(&crate::weapons07::rows(&SESSION_07), &live.order);
            menu.jump_to(4);
            assert_eq!(menu.view(&b).search.unwrap().total, 114);
            weapon_key(&mut menu, &mut b, VK_SLASH);
            for vk in q.bytes() { weapon_key(&mut menu, &mut b, vk); }
            let mut view = menu.view(&b);
            live.decorate(&mut view, &menu);
            assert!(menu.searching());
            assert_eq!(view.counter, "1 / 114 項");
            assert_eq!(view.rows.len(), 1);
            assert_eq!(view.rows[view.highlight].label, "電擊槍(Coil Shocker)");
            assert_eq!(view.search.as_ref().unwrap().weapon_floor, Some(false));
            assert!(view.footer.contains("Enter 給角色"));
            assert!(b.calls.is_empty());
            if q == "STUN" { preview07("stun", &view); }
            weapon_key(&mut menu, &mut b, key);
            assert_eq!(b.calls, [("weapon.f591e1d5", Value::None)]);
            assert!(!menu.searching());
            menu.show("測試回報".into(), true);
            let mut report = menu.view(&b);
            live.decorate(&mut report, &menu);
            assert!(report.footer_warns && report.footer == "測試回報");
        }
    }

    #[test]
    fn weapons07_navigate_change_destination_clear_and_retry() {
        use crate::input::{VK_BACK, VK_DOWN, VK_UP, VK_LEFT, VK_RIGHT, VK_RETURN, VK_SLASH};
        let _one = crate::knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let pages = crate::tree::pages();
        let live = Live::new(&pages, &base(), None);
        let mut menu = Menu::new(crate::desk::arrange(pages, &live), 12);
        let mut b = Fake::default();
        menu.handle(Input::Toggle, &mut b);
        menu.extend_weapons(&crate::weapons07::rows(&SESSION_07), &live.order);
        menu.jump_to(4);
        for vk in [VK_SLASH, b'S', b'T', b'U', b'N', b'X', VK_RETURN, VK_RIGHT] {
            weapon_key(&mut menu, &mut b, vk);
        }
        assert!(b.calls.is_empty() && menu.selected().is_none() && menu.searching());
        let mut empty = menu.view(&b);
        live.decorate(&mut empty, &menu);
        assert!(empty.footer.contains("找不到"));
        preview07("empty", &empty);
        for vk in [VK_BACK, VK_RIGHT, VK_RIGHT] { weapon_key(&mut menu, &mut b, vk); }
        assert_eq!(b.calls, [("weapons.pickup", Value::Index(1))]);
        let mut view = menu.view(&b);
        live.decorate(&mut view, &menu);
        assert!(view.footer.contains("Enter 放地面"));
        assert_eq!(view.search.as_ref().unwrap().weapon_floor, Some(true));
        assert_eq!(menu.selected().unwrap().id, "weapon.f591e1d5");
        preview07("floor", &view);
        weapon_key(&mut menu, &mut b, VK_RETURN);
        assert_eq!(b.calls[1], ("weapon.f591e1d5", Value::None));
        for vk in [VK_SLASH, b'B', b'A', b'L', b'L'] { weapon_key(&mut menu, &mut b, vk); }
        let first = menu.selected().unwrap().id;
        weapon_key(&mut menu, &mut b, VK_DOWN);
        let second = menu.selected().unwrap().id;
        assert_ne!(first, second);
        weapon_key(&mut menu, &mut b, VK_UP);
        assert_eq!(menu.selected().unwrap().id, first);
        for vk in [VK_DOWN, VK_LEFT] { weapon_key(&mut menu, &mut b, vk); }
        let mut multi = menu.view(&b);
        live.decorate(&mut multi, &menu);
        assert_eq!(multi.highlight, 1);
        assert!(multi.rows.len() > 1 && multi.rows.iter().all(|r| r.label.to_ascii_lowercase().contains("ball")));
        preview07("multi", &multi);
        weapon_key(&mut menu, &mut b, VK_RETURN);
        assert_eq!(&b.calls[2..], &[("weapons.pickup", Value::Index(0)), (second, Value::None)]);
        weapon_key(&mut menu, &mut b, 0x1b);
        assert_eq!(menu.page().title, "武器");
        assert_eq!(menu.view(&b).search.unwrap().shown, 114);
        for vk in [VK_SLASH, VK_RETURN, VK_SLASH, b'S', 0x1b] { weapon_key(&mut menu, &mut b, vk); }
        assert_eq!(b.calls.len(), 4);
        assert!(!menu.searching() && menu.view(&b).search.unwrap().query.is_empty());
    }

    #[test]
    fn weapon_ui_bilingual_coverage_search_and_marquee() {
        use crate::paint::panel::render_at;
        let _one = crate::knobs::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let p = crate::tree::pages();
        let original: std::collections::BTreeMap<_, _> = p
            .iter()
            .flat_map(|pg| &pg.items)
            .map(|i| (i.id, i.label))
            .collect();
        let l = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &l);
        let page = &layout[4];
        assert_eq!(page.title, "武器");
        assert!(crate::spawn_zh::on_page(page.title));
        let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
        let mut names = std::collections::BTreeSet::new();
        let (mut items, mut headings, mut controls) = (0, 0, 0);
        let mut widest = ("", 0);
        let mut wide_list = 0;
        let mut wide_click = 0;
        let children = page.items.iter().filter_map(|i| match i.kind {
            Kind::Submenu(to) if crate::desk::weapon_group(i.id) => Some(&layout[to]),
            _ => None,
        });
        for i in page.items.iter().chain(children.flat_map(|p| &p.items)) {
            let en = original[i.id];
            let display = crate::spawn_zh::label(page.title, i);
            let zh = display
                .strip_suffix(&format!("({en})"))
                .unwrap_or_else(|| panic!("bad suffix {display} vs {en}"));
            assert!(
                zh.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c))
                    && !display.contains(['\n', '\r']),
                "{display}"
            );
            assert!(names.insert(display.clone()), "duplicate {display}");
            for c in zh.chars().filter(|c| !c.is_ascii()) {
                for font in [&fonts.body, &fonts.help, &fonts.bold] {
                    let glyph = font.glyph(c).unwrap();
                    assert!(
                        !glyph.alpha.is_empty() && glyph.alpha != font.glyph('?').unwrap().alpha,
                        "missing {c} in {display}"
                    );
                }
            }
            if crate::desk::weapon_group(i.id) {
                headings += 1;
            } else if i.id.starts_with(crate::tree::WEAPON_PREFIX) {
                items += 1;
                assert_eq!(i.label, en);
                assert!(Menu::matches(i, en));
                let prev = crate::model::PreviewView::of(i).unwrap();
                assert_eq!(prev.key, crate::picture::slug(en));
                assert_eq!(crate::spawn_zh::label("本機", i), en);
                if fonts.body.measure(&display) > 509 {
                    wide_list += 1;
                }
                if fonts.help.measure(&display) > 333 {
                    wide_click += 1;
                }
                if fonts.help.measure(&display) > widest.1 {
                    widest = (en, fonts.help.measure(&display));
                }
            } else {
                controls += 1;
            }
        }
        println!(
            "06 weapon UI: {items} items, {headings} headings, {controls} pinned. Overflow list {wide_list}, click {wide_click}. Widest {} px.",
            widest.1
        );
        assert_eq!((items, headings, controls), (57, 11, 9));
        assert!(wide_click > 0);
        let mut m = Menu::new(layout, 12);
        let mut backend = Fake::default();
        m.handle(Input::Toggle, &mut backend);
        m.jump_to(4);
        let mut overview = m.view(&backend);
        l.decorate(&mut overview, &m);
        assert_eq!(overview.counter, "共 57 項");
        let save = |name: &str, layer: &crate::paint::Layers| {
            if let Some(path) = std::env::var_os("GHST_06_PREVIEW") {
                crate::paint::write_png(
                    &PathBuf::from(path).join(format!("06-weapon-{name}.png")),
                    layer.width,
                    layer.height,
                    &layer.over([8, 14, 22, 255]),
                )
                .unwrap();
            }
        };
        save("overview", &render_at(&overview, &fonts, false, 0).0);
        for _ in 0..12 {
            m.handle(Input::Down, &mut backend);
        }
        let mut full = m.view(&backend);
        l.decorate(&mut full, &m);
        save("list", &render_at(&full, &fonts, false, 0).0);
        save("click", &render_at(&full, &fonts, true, 0).0);
        m.jump_to(0);
        m.jump_to(4);
        m.handle(Input::Search, &mut backend);
        for c in "moreland".chars() {
            m.handle(Input::Type(c), &mut backend);
        }
        assert!(m.selected().unwrap().label.contains("Moreland"));
        assert!(backend.calls.is_empty());
        let mut v = m.view(&backend);
        l.decorate(&mut v, &m);
        assert_eq!(v.counter, "1 / 57 項");
        assert_eq!(
            v.rows[v.highlight].label,
            "福運父子 莫蘭 850(Fortune & Son Moreland 850)"
        );
        for click in [false, true] {
            let (a, over) = render_at(&v, &fonts, click, 0);
            let (b, _) = render_at(&v, &fonts, click, 1800);
            if click {
                assert!(over > 0);
                save("focus", &a);
                save("moving", &b);
            }
            assert_eq!(a.pixels != b.pixels, over > 0);
        }
        m.handle(Input::Escape, &mut backend);
        m.handle(Input::Down, &mut backend);
        let mut short = m.view(&backend);
        l.decorate(&mut short, &m);
        assert_ne!(short.highlight, v.highlight);
        let (a, over) = render_at(&short, &fonts, false, 0);
        let (b, _) = render_at(&short, &fonts, false, 1800);
        assert_eq!(over, 0);
        assert!(a.pixels == b.pixels);
    }

    #[test]
    fn r3_weapon_order_survives_r4_index_sort_and_reload() {
        let _one = crate::knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let file = tmp("r3-weapon-order");
        let path = file.with_file_name("ghst-order.ini");
        let first_pair = |rows: &[Item]| {
            let mut ids = rows.iter().filter(|i| i.id.starts_with(crate::tree::WEAPON_PREFIX));
            (ids.next().unwrap().id, ids.next().unwrap().id)
        };
        let (a, b) = first_pair(&crate::tree::pages()[2].items);
        let extra = crate::weapons07::rows(&SESSION_07);
        let (x, y) = first_pair(&extra);
        let legacy = format!("page:武器\tweapons.pickup\tweapons.loadout\t{b}\t{a}\t{y}\t{x}");
        std::fs::write(&path, format!("[ghst-order-v1]\n{legacy}\n")).unwrap();
        for reloaded in [false, true] {
            let raw = crate::tree::pages();
            let mut live = Live::new(&raw, &base(), Some(file.clone()));
            let mut menu = Menu::new(crate::desk::arrange(raw, &live), 12);
            menu.extend_weapons(&extra, &live.order);
            menu.jump_to(4);
            let index = menu.page();
            assert_eq!(index.items[1].id, if reloaded { "hdr.weapon.revolver" } else { "hdr.weapon.pistol" });
            for (original, expected) in [(a, b), (x, y)] {
                let child = menu.weapon_children().find(|p| p.items.iter().any(|i| i.id == original)).unwrap();
                assert_eq!(first_pair(&child.items), (expected, original));
            }
            if !reloaded {
                let mut swapped = index.clone();
                swapped.items.swap(1, 2);
                live.order.save_page(&file, &swapped).unwrap();
                assert!(std::fs::read_to_string(&path).unwrap().lines().any(|line| line == legacy));
            }
        }
        std::fs::remove_file(path).unwrap();
        cleanup(&file);
    }

    #[test]
    fn sort_every_page_reload_keep_groups_and_ignore_actions() {
        let _one = crate::knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let file = tmp("save-order");
        let open = || {
            let raw = crate::tree::pages();
            let live = Live::new(&raw, &base(), Some(file.clone()));
            let pages = crate::desk::arrange(raw, &live);
            (live, pages)
        };
        let (mut live, pages) = open();
        let mut menu = Menu::new(pages.clone(), 12);
        let mut backend = Fake::default();
        menu.handle(Input::Toggle, &mut backend);
        menu.handle(Input::Sort, &mut backend);
        let mut edited = 0;
        let mut expected = pages.clone();
        for (index, page) in expected.iter_mut().enumerate() {
            assert!(menu.jump_to(index));
            let Some(pos) = page.items.windows(2).position(|w| !w[0].header && !w[1].header) else {continue};
            for _ in 0..page.items.len() {
                if menu.selected().unwrap().id == page.items[pos].id {break;}
                menu.handle(Input::Down, &mut backend);
            }
            let keep = page.items[pos].id;
            assert_eq!(menu.selected().unwrap().id, keep);
            menu.move_row(true, |p| live.order.save_page(&file, p).is_ok());
            assert_eq!(menu.selected().unwrap().id, keep);
            page.items.swap(pos, pos+1);
            assert_eq!(menu.page().items, page.items);
            edited += 1;
        }
        assert!(edited > 25);
        let (_, restored) = open();
        for (original, loaded) in expected.iter().zip(&restored) {
            assert_eq!(original.items.iter().map(|i|i.id).collect::<Vec<_>>(),
                loaded.items.iter().map(|i|i.id).collect::<Vec<_>>(), "{}", original.title);
        }
        println!("ordering: {edited} pages changed, {} verified after reload", restored.len());
        assert!(!file.exists());
        assert!(!file.with_file_name("other-profile").join("ghst-order.ini").exists());
        assert!(menu.jump_to(2));
        let before = menu.page().items.clone();
        menu.move_row(true, |_| false);
        assert_eq!(menu.page().items, before);
        assert!(menu.view(&backend).footer_warns);
        menu.handle(Input::Select, &mut backend);
        assert!(backend.calls.is_empty());
        live.poll(true, &menu, |_|false);
        let r = live.poll(true, &menu, |k| k == 0x7b);
        assert!(r.actions.is_empty());
        assert!(menu.jump_to(20));
        let r = live.poll(true, &menu, |k| k == DEL);
        assert!(r.notice.is_none() && !live.capturing());
        assert!(menu.jump_to(5));
        // Current vehicle header cannot be crossed.
        menu.move_row(false, |_|panic!("crossed section boundary"));
        menu.handle(Input::Toggle, &mut backend);
        assert!(!menu.sorting());
        menu.handle(Input::Toggle, &mut backend);
        assert!(!menu.sorting());
        std::fs::remove_file(file.with_file_name("ghst-order.ini")).unwrap();
        cleanup(&file);
    }

    #[test]
    fn fleet07_originals_shortcuts_and_search() {
        let p = crate::tree::pages();
        let live = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &live);
        assert_eq!(layout[1].items[5].id, "go.fleet");
        let Kind::Submenu(top)=layout[1].items[5].kind else{panic!("missing function list")};
        assert_eq!(layout[top].title,"功能車");
        assert_eq!(layout[top].items.len(),8);
        let mut total=0;
        let fonts=crate::paint::Fonts::new(&*crate::app::system_fonts(),1.);
        let preview=|m:&Menu,b:&Fake,name:&str|{
            if let Some(dir)=std::env::var_os("FLEET_PREVIEW"){
                let mut v=m.view(b);
                live.decorate(&mut v,m);
                for click in [true,false]{
                    let layer=crate::paint::panel::render(&v,&fonts,click);
                    let path=PathBuf::from(&dir).join(format!("{name}-{click}.png"));
                    crate::paint::write_png(&path,layer.width,layer.height,&layer.over([8,14,22,255])).unwrap();
                }
            }
        };
        let mut m=Menu::new(layout.clone(),12);
        let mut b=Fake::default();
        m.handle(Input::Toggle,&mut b);
        m.handle(Input::TabNext,&mut b);
        for _ in 0..5{m.handle(Input::Down,&mut b);}
        assert_eq!(m.selected().unwrap().id,"go.fleet");
        preview(&m,&b,"entry");
        m.handle(Input::Select,&mut b);
        assert_eq!(m.page().title,"功能車");
        preview(&m,&b,"category");
        m.handle(Input::Select,&mut b);
        m.handle(Input::Down,&mut b);
        assert_eq!(m.selected().unwrap().id,"work.tools.digger.bucket");
        preview(&m,&b,"tools");
        m.handle(Input::Back,&mut b);
        assert!(b.calls.is_empty());
        for c in &layout[top].items{
            let Kind::Submenu(dest)=c.kind else{panic!("missing list")};
            let page=&layout[dest];
            assert!(page.searchable && !page.tab && !page.items.is_empty());
            assert!(m.jump_to(dest));
            for i in &page.items{
                let entry=crate::fleet::find(i.id).unwrap();
                assert_eq!(entry.title,i.label);
                assert_eq!(m.selected().unwrap().id,i.id);
                for ch in i.label.chars().filter(|c|!c.is_ascii()){
                    assert!(fonts.body.glyph(ch).is_some_and(|g|!g.alpha.is_empty() && g.alpha != fonts.body.glyph('?').unwrap().alpha),"{ch}");
                }
                assert_eq!(i.kind,Kind::Action);
                m.handle(Input::Select,&mut b);
                assert_eq!(b.calls.pop(),Some((entry.id,Value::None)));
                assert!(b.calls.is_empty());
                total+=1;
                m.handle(Input::Down,&mut b);
            }
        }
        assert_eq!(total,232);
        for (q,expected) in [("claw","work.tools.digger.claw"),("bucket","work.tools.digger.bucket"),("taxi","work.service.minivan.taxi"),("plough","work.tools.packer.plough"),("cr5013","work.tools.crane.cranehook")] {
            let mut m=Menu::new(layout.clone(),12);
            m.handle(Input::Toggle,&mut b);
            m.jump_to(top);
            m.handle(Input::Search,&mut b);
            for c in q.chars(){m.handle(Input::Type(c),&mut b);}
            m.handle(Input::Select,&mut b);
            m.handle(Input::Select,&mut b);
            assert_eq!(m.selected().unwrap().id,expected,"{q}");
            assert!(b.calls.is_empty());
            m.handle(Input::Select,&mut b);
            assert_eq!(b.calls.pop(),Some((expected,Value::None)));
        }
    }

    #[test]
    fn b3000_claw_follows_original_and_is_a_distinct_searchable_action() {
        let p = crate::tree::pages();
        let live = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &live);
        let id = "variant.digger_claw";
        assert_eq!(layout.iter().flat_map(|p| &p.items).filter(|r| r.id==id).count(), 1);
        let pg = layout.iter().find(|p| p.items.iter().any(|r| r.id==id)).unwrap();
        assert_eq!(pg.title,"卡車及工業車");
        let original = pg.items.iter().position(|i| i.id=="model.digger").unwrap();
        assert_eq!(pg.items[original+1].id,id);
        assert!(crate::spawn_zh::label(pg.title,&pg.items[original+1]).contains("夾爪版"));
        for (q, target) in [("b3000","model.digger"),("claw",id),("digger_claw",id)] {
            let mut m = Menu::new(layout.clone(), 12);
            let mut b = Fake::default();
            m.handle(Input::Toggle,&mut b);
            m.handle(Input::TabNext,&mut b);
            m.handle(Input::Select,&mut b);
            m.handle(Input::Search,&mut b);
            for c in q.chars() { m.handle(Input::Type(c), &mut b); }
            m.handle(Input::Select,&mut b);
            m.handle(Input::Select,&mut b);
            assert!(b.calls.is_empty());
            assert_eq!(m.selected().unwrap().id,target);
            if target==id && q=="claw" {
                if let Some(path) = std::env::var_os("B3000_PREVIEW") {
                    let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(),1.);
                    let mut v = m.view(&b);
                    live.decorate(&mut v,&m);
                    for click in [false,true] {
                        let layer = crate::paint::panel::render(&v,&fonts,click);
                        crate::paint::write_png(&std::path::PathBuf::from(&path).join(format!("claw-{click}.png")),layer.width,layer.height,&layer.over([8,14,22,255])).unwrap();
                    }
                }
            }
            m.handle(Input::Select,&mut b);
            assert_eq!(b.calls, [(target, Value::None)]);
        }
    }

    #[test]
    fn garage08_input_preserves_tabs_and_can_change_both_controls() {
        let p=crate::tree::pages();
        let live=Live::new(&p,&base(),None);
        let layout=crate::desk::arrange(p,&live);
        let mut menu=Menu::new(layout,12);
        let mut b=Fake{calls:vec![("fleet08.keep",Value::Bool(true)),("fleet08.limit",Value::Number(20.0))]};
        menu.handle(Input::Toggle,&mut b);
        menu.handle(Input::TabNext,&mut b);
        assert_eq!(menu.page().title,"生成器");
        for _ in 0..menu.page().items.len() {
            if menu.selected().unwrap().id=="fleet08.keep" {break;}
            menu.handle(Input::Down,&mut b);
        }
        assert_eq!(menu.selected().unwrap().id,"fleet08.keep");
        menu.handle(Input::Select,&mut b);
        assert_eq!(b.value("fleet08.keep"),Value::Bool(false));
        menu.handle(Input::Select,&mut b);
        menu.handle(Input::Down,&mut b);
        assert_eq!(menu.selected().unwrap().id,"fleet08.limit");
        menu.handle(Input::Left,&mut b);
        assert_eq!(b.value("fleet08.limit"),Value::Number(19.));
        menu.handle(Input::Right,&mut b);
        menu.handle(Input::Right,&mut b);
        assert_eq!(b.value("fleet08.limit"),Value::Number(20.));
        if let Some(path)=std::env::var_os("FLEET08_PREVIEW") {
            let fonts=crate::paint::Fonts::new(&*crate::app::system_fonts(),1.);
            let mut v=menu.view(&b);live.decorate(&mut v,&menu);
            for click in [false,true] {
                let layer=crate::paint::panel::render(&v,&fonts,click);
                crate::paint::write_png(&PathBuf::from(&path).join(format!("fleet-{click}.png")),
                    layer.width,layer.height,&layer.over([8,14,22,255])).unwrap();
            }
        }
        menu.handle(Input::Down,&mut b);
        assert_eq!(menu.selected().unwrap().id,"fleet08.clear");
        menu.handle(Input::Select,&mut b);
        assert_eq!(b.calls.last().unwrap().0,"fleet08.clear");
    }

    #[test]
    fn vehicle_groups_keep_every_model_and_only_final_select_dispatches() {
        let p = crate::tree::pages();
        let live = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &live);
        assert_eq!(layout[19].items[0].id, "hdr.cars.exotic");
        assert_eq!(layout[19].items.len(), 13);
        assert_eq!(layout[6].items.len(), 2);
        assert_eq!(layout[1].items[0].kind, Kind::Submenu(19));
        assert!(layout[5].items.iter().any(|row| row.kind == Kind::Submenu(19)));
        let mut ids = std::collections::BTreeSet::new();
        for index in [19, 6] {
            for category in &layout[index].items {
                let Kind::Submenu(at) = category.kind else { panic!("unlinked category") };
                assert!(!category.header);
                let child = &layout[at];
                assert!(child.searchable && !child.items.is_empty() && !child.tab);
                println!("vehicle group {} {}", child.title, child.items.len());
                for model in &child.items {
                    assert_eq!(model.kind, Kind::Action);
                    if model.id == "variant.digger_claw" {
                        assert_eq!(category.id, "hdr.cars.trucks");
                        continue; // One extra action, not an additional vehicle model.
                    }
                    let code = model.id.strip_prefix("model.").unwrap();
                    assert_eq!(crate::classes::group_of(code).unwrap().id(), category.id);
                    assert!(ids.insert(code));
                }
            }
        }
        for index in [7, 8] {
            for model in &layout[index].items {
                assert!(ids.insert(model.id.strip_prefix("model.").unwrap()));
            }
        }
        assert_eq!(ids.len(), 325);
        let mut m = Menu::new(layout, 12);
        let mut b = Fake::default();
        m.handle(Input::Toggle, &mut b);
        m.handle(Input::TabNext, &mut b);
        m.handle(Input::Select, &mut b);
        let preview = |m: &Menu, b: &Fake, name: &str| {
            if let Some(path) = std::env::var_os("GHST_CARS_PREVIEW") {
                let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
                let mut v = m.view(b);
                live.decorate(&mut v, m);
                for click in [false, true] {
                    let layer = crate::paint::panel::render(&v, &fonts, click);
                    crate::paint::write_png(
                        &PathBuf::from(&path).join(format!("cars-{name}-{click}.png")),
                        layer.width, layer.height, &layer.over([8, 14, 22, 255])
                    ).unwrap();
                }
            }
        };
        preview(&m, &b, "groups");
        m.handle(Input::Sort, &mut b);
        preview(&m, &b, "sorting");
        m.handle(Input::Sort, &mut b);
        m.handle(Input::Select, &mut b);
        assert!(b.calls.is_empty());
        assert_eq!(m.page().title, "超級跑車");
        preview(&m, &b, "exotic");
        let first = m.selected().unwrap().id;
        m.handle(Input::Select, &mut b);
        assert_eq!(b.calls, [(first, Value::None)]);
        m.handle(Input::Back, &mut b);
        m.handle(Input::Up, &mut b);
        let last = m.selected().unwrap().id;
        let scroll = m.view(&b).scroll;
        assert!(scroll > 0);
        m.handle(Input::Select, &mut b);
        m.handle(Input::Back, &mut b);
        assert_eq!(m.selected().unwrap().id, last);
        assert_eq!(m.view(&b).scroll, scroll);
        m.handle(Input::Search, &mut b);
        for c in "gauntlet custom".chars() {
            m.handle(Input::Type(c), &mut b);
        }
        m.handle(Input::Select, &mut b);
        let group = m.selected().unwrap().id;
        m.handle(Input::Select, &mut b);
        assert!(m.selected().unwrap().label.to_ascii_lowercase().contains("gauntlet custom"));
        m.handle(Input::Back, &mut b);
        assert_eq!(m.view(&b).search.unwrap().query, "gauntlet custom");
        assert_eq!(m.selected().unwrap().id, group);
        assert_eq!(b.calls.len(), 1);
    }

    #[test]
    fn num7_bilingual_all_models_marquee_both_layouts() {
        use crate::paint::panel::{marquee_offset, render_at};
        let _one = crate::knobs::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let p = crate::tree::pages();
        let l = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &l);
        let (mut cars, mut actors, mut all) = (0, 0, 0);
        let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
        let mut missing = std::collections::BTreeSet::new();
        let mut indices = vec![1, 3, 6, 7, 8, 19];
        for index in [6, 19] {
            for item in &layout[index].items {
                let Kind::Submenu(to) = item.kind else { panic!("missing vehicle group") };
                indices.push(to);
            }
        }
        for idx in indices {
            let page = &layout[idx];
            assert!(crate::spawn_zh::on_page(page.title), "{}", page.title);
            for i in &page.items {
                let label = crate::spawn_zh::label(page.title, i);
                assert!(crate::spawn_zh::name(i.id).is_some(), "{} {}", i.id, label);
                let (zh, _) = label.split_once('(').unwrap();
                assert!(
                    zh.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c))
                        && label.ends_with(')')
                        && !label.contains(['\\', '\n', '\r']),
                    "{}",
                    label
                );
                for c in label.chars().filter(|c| !c.is_ascii()) {
                    if fonts.body.glyph(c).is_none_or(|g| {
                        g.alpha.is_empty() || g.alpha == fonts.body.glyph('?').unwrap().alpha
                    }) {
                        missing.insert(c);
                    }
                }
                all += 1;
                let model = i.id.starts_with("model.");
                let actor = i.id.starts_with("ped.") && i.id != "ped.yourself";
                if model || actor {
                    assert!(
                        label.ends_with(&format!("({})", i.label)),
                        "{} {:?}",
                        label,
                        i.label
                    );
                }
                cars += model as usize;
                actors += actor as usize;
            }
        }
        println!(
            "06 bilingual: {all} rows including {cars} vehicles {actors} characters. Missing: {missing:?}"
        );
        assert_eq!((cars, actors), (325, 860));
        assert!(missing.is_empty());
        assert_eq!(marquee_offset(100, 890, 1.), 0);
        assert_eq!(marquee_offset(100, 1900, 1.), 32);
        assert_eq!(marquee_offset(100, 4150, 1.), 100);
        assert_eq!(marquee_offset(0, 2000, 1.), 0);
        let mut m = Menu::new(layout, 12);
        let mut backend = Fake::default();
        m.handle(Input::Toggle, &mut backend);
        for (page, query, name) in [
            (1, "", "generator"),
            (3, "bobcat", "animal"),
            (19, "gauntlet custom", "marquee"),
        ] {
            m.jump_to(1);
            if page != 1 {
                assert!(m.pick_visible(if page == 3 { 4 } else { 0 }));
                m.handle(Input::Select, &mut backend);
                assert_eq!(m.view(&backend).page, page);
            }
            m.handle(Input::Search, &mut backend);
            for c in query.chars() {
                m.handle(Input::Type(c), &mut backend);
            }
            if page == 19 {
                m.handle(Input::Select, &mut backend); // finish typing
                assert!(crate::desk::vehicle_group(m.selected().unwrap().id));
                m.handle(Input::Select, &mut backend); // enter the matching group
                assert!(backend.calls.is_empty());
            }
            let mut v = m.view(&backend);
            l.decorate(&mut v, &m);
            assert!(!v.rows.is_empty(), "{}", name);
            let label = &v.rows[v.highlight].label;
            assert!(label.to_lowercase().contains(query), "{} {}", name, label);
            for click in [false, true] {
                let (a, over) = render_at(&v, &fonts, click, 0);
                let (b, _) = render_at(&v, &fonts, click, 1800);
                if name == "marquee" {
                    assert!(over > 0, "{} {}", label, click);
                    assert_ne!(a.pixels == b.pixels, true);
                    let stride = a.width as usize * 8;
                    let y0 = a.rows_top as usize
                        + a.row_height as usize
                            * (if click { v.highlight % 6 } else { v.highlight });
                    for (y, (r, t)) in a
                        .pixels
                        .chunks_exact(stride)
                        .zip(b.pixels.chunks_exact(stride))
                        .enumerate()
                    {
                        if y < y0 || y >= y0 + a.row_height as usize {
                            assert!(r == t, "row leak {}", y);
                        }
                    }
                } else if name == "generator" {
                    assert_eq!(over, 0);
                    assert!(a.pixels == b.pixels);
                }
                if let Some(path) = std::env::var_os("GHST_06_PREVIEW") {
                    for (suffix, layer) in [("start", &a), ("moving", &b)] {
                        if name != "marquee" && suffix == "moving" {
                            continue;
                        }
                        crate::paint::write_png(
                            &PathBuf::from(&path).join(format!("06-{name}-{click}-{suffix}.png")),
                            layer.width,
                            layer.height,
                            &layer.over([8, 14, 22, 255]),
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn atlas_routes_and_preview() {
        let _one = crate::knobs::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let p = crate::tree::pages();
        let l = Live::new(&p, &base(), None);
        let layout = crate::desk::arrange(p, &l);
        for i in layout.iter().flat_map(|p| &p.items) {
            if let Kind::Submenu(n) = i.kind {
                assert!(n < layout.len());
            }
        }
        assert_eq!(layout[20].title, KEYS);
        assert_eq!(
            layout[20]
                .items
                .iter()
                .skip(1)
                .take(4)
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            CORE
        );
        assert!(layout[20].items.len() > 35);
        println!(
            "06 bindable entries including menu: {}",
            layout[20].items.len()
        );
        let mut m = Menu::new(layout, 12);
        let mut b = Fake::default();
        m.handle(Input::Toggle, &mut b);
        assert_eq!(m.page().title, "本機");
        let fonts = crate::paint::Fonts::new(&*crate::app::system_fonts(), 1.);
        #[cfg(windows)]
        assert_ne!(
            fonts.body.glyph('鍵').unwrap().alpha,
            fonts.body.glyph('?').unwrap().alpha
        );
        for (to, click, name) in [
            (0, false, "list"),
            (1, false, "generator"),
            (11, false, "settings"),
            (20, false, "keys"),
            (2, true, "click"),
            (9, true, "map"),
        ] {
            m.jump_to(to);
            let mut v = m.view(&b);
            l.decorate(&mut v, &m);
            if to == 0 || to == 1 {
                assert!(v.footer.ends_with("Home 排序"));
            }
            if to == 11 {
                let app = crate::app::App::new(Box::new(crate::font::Dots));
                v = m.view(&app.backend);
                l.decorate(&mut v, &m);
            }
            let layer = crate::paint::panel::render(&v, &fonts, click);
            assert!(layer.width > 400 && layer.height < 900);
            if let Some(path) = std::env::var_os("GHST_06_PREVIEW") {
                crate::paint::write_png(
                    &PathBuf::from(path).join(format!("06-{name}.png")),
                    layer.width,
                    layer.height,
                    &layer.over([8, 14, 22, 255]),
                )
                .unwrap();
            }
        }
        m.jump_to(0);
        m.handle(Input::Select, &mut b);
        assert_eq!(m.page().title, "自身");
        m.handle(Input::Back, &mut b);
        assert_eq!(m.page().title, "本機");
        m.handle(Input::TabNext, &mut b);
        assert_eq!(m.page().title, "生成器");
    }
}
