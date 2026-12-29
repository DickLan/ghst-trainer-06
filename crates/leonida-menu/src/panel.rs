//! List and Click layouts share the same rows, cursor and action dispatch.
use super::{Atlas, Canvas, Colour, Fonts, Layers, trunc};
use crate::desk::NAV;
use crate::live::{NAVIGATION_HELP, SORT_HELP};
use crate::model::{Right, View};
const TEXT: Colour = [240, 246, 255, 255];
const SUB: Colour = [163, 189, 218, 255];
const ACCENT: Colour = [93, 184, 255, 255];
const BLUE: Colour = [39, 111, 186, 255];
const PANEL: Colour = [19, 24, 36, 248];
const DARK: Colour = [9, 13, 22, 248];
const CARD: Colour = [30, 37, 51, 255];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Hit {
    Nav(usize),
    Row(usize, i8),
    Destination(bool),
    Back,
    Up,
    Down,
    Keys,
    Close,
}
pub(crate) fn hit(x: i32, y: i32) -> Option<Hit> {
    if (14..166).contains(&x) && (90..474).contains(&y) {
        return Some(Hit::Nav(NAV[((y - 90) / 48) as usize].1));
    }
    if y >= 10 && y < 58 {
        return match x {
            642..=749 => Some(Hit::Keys),
            755..=848 => Some(Hit::Back),
            855..=933 => Some(Hit::Close),
            _ => None,
        };
    }
    if (493..=538).contains(&y) {
        return match x {
            420..=557 if (497..535).contains(&y) => Some(Hit::Destination(false)),
            568..=705 if (497..535).contains(&y) => Some(Hit::Destination(true)),
            750..=837 => Some(Hit::Up),
            844..=930 => Some(Hit::Down),
            _ => None,
        };
    }
    if !(112..484).contains(&y) {
        return None;
    }
    for col in 0..2 {
        let left = 188 + col * 378;
        if (left..left + 364).contains(&x) {
            let i = col * 6 + (y - 112) / 62;
            let delta = if x - left < 46 {
                -1
            } else if x - left > 317 {
                1
            } else {
                0
            };
            return Some(Hit::Row(i as usize, delta));
        }
    }
    None
}

struct Draw<'a> {
    c: Canvas,
    f: &'a Fonts,
    s: f32,
    elapsed_ms: u64,
    overflow: i32,
}

// 32 logical pixels per second, with both ends held long enough to read.
pub(crate) fn marquee_offset(extra: i32, elapsed: u64, scale: f32) -> i32 {
    if extra <= 0 {
        return 0;
    }
    let rate = (32.0 * scale).max(1.0);
    let travel = (1000.0 * extra as f32 / rate).ceil() as u64;
    let t = (elapsed % (900 + travel + 1300))
        .saturating_sub(900)
        .min(travel);
    ((rate * t as f32 / 1000.).round() as i32).min(extra)
}
impl Draw<'_> {
    fn box_at(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, col: Colour) {
        let f = |i: i32| i as f32 * self.s;
        self.c.rrect_fill(f(x), f(y), f(w), f(h), f(r), col);
    }
    fn word(
        &mut self,
        font: &Atlas,
        t: &str,
        x: i32,
        mid: i32,
        max: i32,
        color: Colour,
        align: i32,
    ) {
        let p = |x: i32| (x as f32 * self.s).round() as i32;
        let line = trunc(font, t, p(max).max(1));
        let pen = p(x) - font.measure(&line) * align / 2;
        self.c.text(
            font,
            pen,
            p(mid) + (font.ascent - font.descent) / 2,
            &line,
            color,
            false,
            None,
            0,
        );
    }
    fn destinations(&mut self, x: i32, y: i32, floor: bool) {
        for (i, label) in ["← 隨身", "地面 →"].iter().enumerate() {
            let active = (i == 1) == floor;
            let left = x + 148 * i as i32;
            self.box_at(left, y, 138, 38, 5, if active { BLUE } else { CARD });
            self.word(&self.f.bold, label, left + 69, y + 19, 134, if active { TEXT } else { SUB }, 1);
        }
    }
    fn tick(&mut self, x: i32, y: i32, on: bool, active: bool) {
        let s = self.s;
        self.box_at(
            x,
            y - 11,
            22,
            22,
            4,
            if on { [9, 64, 123, 255] } else { DARK },
        );
        self.c.rrect_outline(
            x as f32 * s,
            (y - 11) as f32 * s,
            22. * s,
            22. * s,
            4. * s,
            1.4 * s,
            if active { TEXT } else { SUB },
        );
        if on {
            let pt = |dx: i32, dy: i32| [(x + dx) as f32 * s, (y + dy) as f32 * s];
            self.c.line(pt(4, 0), pt(9, 5), 2.8 * s, TEXT);
            self.c.line(pt(9, 5), pt(18, -5), 2.8 * s, TEXT);
        }
    }
    fn row(&mut self, v: &View, i: usize, x: i32, y: i32, w: i32, h: i32, click: bool) {
        let Some(row) = v.rows.get(i) else { return };
        let active = i == v.highlight;
        let cy = y + h / 2;
        let fg = if row.enabled {
            TEXT
        } else {
            [149, 161, 181, 255]
        };
        let f = self.f;
        self.box_at(
            x,
            y,
            w,
            h,
            if click { 5 } else { 0 },
            if active {
                BLUE
            } else if click {
                CARD
            } else if i % 2 == 0 {
                [23, 29, 42, 230]
            } else {
                [17, 22, 32, 230]
            },
        );
        if row.group_header {
            self.word(&f.bold, &row.label, x + 15, cy, w - 30, ACCENT, 0);
            return;
        }
        let mut start = x + 16;
        let mut end = x + w - 15;
        if let Right::Toggle(on) = row.right {
            self.tick(start, cy, on, active);
            start += 34;
        }
        let value = match &row.right {
            Right::Submenu => row.chip.as_ref().map_or_else(|| ">>".into(), |n| format!("{n}  >>")),
            Right::Slider { text, .. } | Right::Value(text) => text.clone(),
            Right::Segment { opts, index } => opts.get(*index).copied().unwrap_or("").to_owned(),
            _ => row.chip.clone().unwrap_or_default(),
        };
        let value = match value.as_str() {
            "Right" => "靠右",
            "Left" => "靠左",
            "Full" => "完整",
            "Reduced" => "簡化",
            "Off" => "關閉",
            "On me" => "隨身",
            "On floor" => "地面",
            _ => &value,
        }
        .to_owned();
        let adjust = !v.sorting && matches!(
            row.right,
            Right::Slider { .. } | Right::Value(_) | Right::Segment { .. }
        );
        if adjust && !click && active {
            self.word(
                &f.bold,
                "<",
                end - ((f.bold.measure(&value) as f32 / self.s) as i32).min(w / 2) - 20,
                cy,
                18,
                TEXT,
                1,
            );
            self.word(&f.bold, ">", end, cy, 18, TEXT, 1);
            end -= 12;
        }
        if adjust && click {
            self.word(&f.bold, "<", x + 20, cy, 20, TEXT, 1);
            start += 22;
            self.word(&f.bold, ">", end - 4, cy, 20, TEXT, 1);
            end -= 23;
        }
        if !value.is_empty() {
            let width =
                (((f.bold.measure(&value) as f32) / self.s).ceil() as i32 + 6).min(w / 2 - 8);
            self.word(
                &f.bold,
                &value,
                end,
                cy,
                width,
                if active { TEXT } else { ACCENT },
                2,
            );
            end -= width + if adjust && !click { 29 } else { 12 };
        }
        let font = if click { &f.help } else { &f.body };
        if active && crate::spawn_zh::on_page(&v.caption) {
            let px = |n: i32| (n as f32 * self.s).round() as i32;
            let (left, right) = (px(start), px(end));
            self.overflow = (font.measure(&row.label) - (right - left)).max(0);
            if self.overflow > 0 {
                let mut pen = left - marquee_offset(self.overflow, self.elapsed_ms, self.s);
                let baseline = px(cy) + (font.ascent - font.descent) / 2;
                for ch in row.label.chars() {
                    let Some(g) = font.glyph(ch) else { continue };
                    let x = pen + g.left;
                    let lo = (left - x).max(0);
                    let hi = (right - x).min(g.width as i32);
                    if hi > lo {
                        for gy in 0..g.height as i32 {
                            for gx in lo..hi {
                                self.c.blend(
                                    x + gx,
                                    baseline - g.top + gy,
                                    fg,
                                    g.alpha[(gy * g.width as i32 + gx) as usize],
                                );
                            }
                        }
                    }
                    pen += g.advance;
                    if pen >= right {
                        break;
                    }
                }
                return;
            }
        }
        self.word(font, &row.label, start, cy, end - start, fg, 0);
    }
}

// The font has a minimum size even when the panel shrinks to fit a short window.
fn footer_text<'a>(text: &'a str, font: &Atlas, width: i32) -> &'a str {
    let (full, compact, brief) = match text {
        "" | NAVIGATION_HELP => (
            NAVIGATION_HELP,
            "上下選擇  左右分類  Enter 確認  Esc 返回  Home 排序",
            "Enter 確認  Esc 返回  Home 排序",
        ),
        SORT_HELP => (
            SORT_HELP,
            "− 上移  + 下移  5/6 進入  Esc 返回  Home 完成",
            "− 上移  + 下移  Home 完成",
        ),
        _ => return text,
    };
    [full, compact]
        .into_iter()
        .find(|line| font.measure(line) <= width)
        .unwrap_or(brief)
}

#[cfg(all(test, windows))]
#[test]
fn home_hint_fits_the_list_footer() {
    let source = crate::app::system_fonts();
    for scale in [0.45, 0.6, 1.0, 1.45] {
        let fonts = Fonts::new(&*source, scale);
        let width = (508.0 * scale).round() as i32;
        for (help, ending) in [
            ("", "Home 排序"),
            (NAVIGATION_HELP, "Home 排序"),
            (SORT_HELP, "Home 完成"),
        ] {
            let line = footer_text(help, &fonts.bold, width);
            assert!(line.ends_with(ending));
            assert!(fonts.bold.measure(line) <= width, "{scale}: {line}");
        }
    }
}

fn destination(v: &View) -> Option<bool> {
    v.search.as_ref().filter(|s| s.shown > 0).and_then(|s| s.weapon_floor)
}
pub(crate) fn list_height(v: &View) -> i32 {
    242 + v.rows.len() as i32 * 43 + if destination(v).is_some() { 50 } else { 0 }
}

#[cfg(test)]
pub(crate) fn render(v: &View, f: &Fonts, click: bool) -> Layers {
    render_at(v, f, click, 0).0
}
pub(crate) fn render_at(v: &View, f: &Fonts, click: bool, elapsed_ms: u64) -> (Layers, i32) {
    let s = f.scale;
    let px = |n: i32| (n as f32 * s).round() as u32;
    let rows = v.rows.len() as i32;
    let (w, h) = if click {
        (944, 602)
    } else {
        (540, list_height(v))
    };
    let preview = v
        .preview
        .as_ref()
        .and_then(|pv| crate::picture::fitted(pv.kind, &pv.key, px(388), px(172)));
    let (width, height) = (px(w), px(h + if preview.is_some() { 184 } else { 0 }));
    let mut d = Draw {
        c: Canvas::new(width, height),
        elapsed_ms,
        overflow: 0,
        f,
        s,
    };
    d.box_at(0, 0, w, h, 12, DARK);
    let caption = if v.sorting {
        format!("排序中  ·  {}", v.caption)
    } else if let Some(q) = &v.search {
        if q.editing {
            format!("搜尋  ›  {}▏", q.query)
        } else if q.query.is_empty() {
            format!("{}  ·  按 / 搜尋", v.caption)
        } else {
            format!("{}  ·  /  {}", v.caption, q.query)
        }
    } else {
        v.caption.clone()
    };
    let hint = if v.sorting {
        "Home 完成"
    } else if let Some(q) = &v.search
        && q.weapon_floor.is_some()
    {
        if q.editing { "退格刪字" } else { "/ 重新搜尋" }
    } else {
        "Home 排序"
    };
    if click {
        d.box_at(0, 0, w, 5, 0, BLUE);
        d.word(&f.bold, hint, 23, 34, 150, ACCENT, 0);
        d.word(&f.body, &caption, 188, 34, 442, TEXT, 0);
        for (x, b, t) in [(642, 108, "快捷鍵"), (755, 94, "Esc 返回"), (855, 78, "關閉")] {
            d.box_at(x, 14, b, 40, 5, CARD);
            d.word(&f.bold, t, x + b / 2, 34, b - 8, TEXT, 1);
        }
        d.word(&f.bold, "本機", 25, 71, 130, SUB, 0);
        for (i, (name, _)) in NAV.iter().enumerate() {
            let y = 90 + 48 * i as i32;
            let active = matches!(
                (v.page, i),
                (2 | 16, 0)
                    | (5 | 14 | 18, 1)
                    | (4, 2)
                    | (9, 3)
                    | (15, 4)
                    | (10 | 12 | 13, 5)
                    | (1 | 6 | 7 | 8 | 19, 6)
                    | (11 | 20, 7)
            );
            let active = active || (v.page == 3 && i == if v.tab == 1 { 6 } else { 0 })
                || (v.page >= 23 && i == if crate::spawn_zh::weapon_child(&v.caption) {
                    2
                } else if v.tab == 1 { 6 } else { 1 });
            if active {
                d.box_at(12, y + 1, 154, 44, 6, BLUE);
            }
            d.word(
                &f.bold,
                &format!("{:02}", i + 1),
                25,
                y + 23,
                30,
                if active { TEXT } else { ACCENT },
                0,
            );
            d.word(&f.help, name, 67, y + 23, 94, TEXT, 0);
        }
        for col in 0..2 {
            let x = 188 + col * 378;
            d.box_at(x - 6, 66, 376, 424, 8, PANEL);
            let title = if col == 0 {
                v.caption.as_str()
            } else if rows > 6 {
                "更多選項"
            } else {
                "操作說明"
            };
            d.word(&f.bold, title, x + 12, 89, 330, SUB, 0);
            if col == 1 && rows <= 6 {
                let guidance = if v.sorting {
                    ["8 / 2 選擇項目", "− 上移    + 下移", "每次移動自動儲存", "Home 結束排序"]
                } else if v.search.as_ref().is_some_and(|q| q.weapon_floor.is_some() && q.shown == 0) {
                    ["找不到項目", "按退格鍵修改搜尋", "按 Esc 回到完整清單", ""]
                } else if let Some(floor) = destination(v) {
                    ["↑↓ 選擇搜尋結果", "← 隨身    → 地面",
                     if floor { "按 Enter 或點擊項目放到地面" } else { "按 Enter 或點擊項目給角色" },
                     "同類欄位已滿時會掉落舊裝備"]
                } else { [
                    "點擊項目執行或切換",
                    "點兩側箭頭或按小鍵盤 − / + 調整",
                    "在快捷鍵頁點擊功能後按新鍵",
                    "修改會自動儲存",
                ] };
                for (j, t) in guidance.iter().enumerate()
                {
                    d.word(&f.help, t, x + 12, 145 + j as i32 * 48, 340, SUB, 0);
                }
            }
        }
        for i in 0..rows {
            d.row(
                v,
                i as usize,
                188 + (i / 6) * 378,
                112 + i % 6 * 62,
                364,
                56,
                true,
            );
        }
        for (x, t) in [(750, "上一頁"), (844, "下一頁")] {
            d.box_at(x, 497, 86, 38, 4, CARD);
            d.word(&f.bold, t, x + 43, 516, 76, TEXT, 1);
        }
        if let Some(floor) = destination(v) {
            d.destinations(420, 497, floor);
        }
        d.word(&f.bold, &v.counter, 192, 516, if destination(v).is_some() { 218 } else { 400 }, SUB, 0);
        d.word(&f.bold, "GHST   /   06", 24, 516, 145, ACCENT, 0);
    } else {
        d.box_at(0, 0, w, 108, 10, [9, 25, 49, 255]);
        for i in 0..5 {
            let x = (46 + i * 12) as f32 * s;
            d.c.line(
                [x, 71. * s],
                [x + 24. * s, 29. * s],
                5. * s,
                [53, 130 + i as u8 * 19, 240, 255],
            );
        }
        d.word(&f.display, "G H S T", w / 2, 47, 245, TEXT, 1);
        d.word(
            &f.bold,
            "S I N G L E    P L A Y E R",
            w / 2,
            79,
            300,
            ACCENT,
            1,
        );
        d.word(&f.help, hint, w - 18, 49, 129, ACCENT, 2);
        for (i, t) in ["本機", "生成器"].iter().enumerate() {
            d.box_at(
                i as i32 * 270,
                107,
                270,
                46,
                0,
                if i == v.tab { BLUE } else { CARD },
            );
            d.word(&f.body, t, i as i32 * 270 + 135, 130, 240, TEXT, 1);
        }
        for i in 0..rows {
            d.row(v, i as usize, 0, 158 + 43 * i, w, 43, false);
        }
        if let Some(floor) = destination(v) {
            d.destinations(16, h - 126, floor);
            let caution = if f.help.measure("滿欄會掉落舊裝備") <= px(212) as i32 {
                "滿欄會掉落舊裝備"
            } else {
                "滿欄掉舊裝備"
            };
            d.word(&f.help, caution, w - 16, h - 107, 212, SUB, 2);
        }
        d.box_at(0, h - 82, w, 1, 0, BLUE);
        d.word(&f.bold, &caption, 16, h - 62, 343, ACCENT, 0);
        d.word(&f.bold, &v.counter, w - 16, h - 62, 150, SUB, 2);
    }
    let foot = footer_text(&v.footer, &f.bold, px(w - 32) as i32);
    d.word(
        &f.bold,
        foot,
        16,
        h - 26,
        w - 32,
        if v.footer_warns {
            [255, 196, 118, 255]
        } else {
            TEXT
        },
        0,
    );
    if let Some(pic) = preview {
        d.box_at(0, h + 4, w, 180, 8, PANEL);
        d.c.picture(
            &pic,
            (width as i32 - pic.width as i32) / 2,
            px(h + 8) as i32,
            4.0 * s,
        );
    }
    // The overlay compositor consumes two equal-width layers. Selection is painted once above.
    let mut pixels = Vec::with_capacity(d.c.px.len() * 2);
    for row in d.c.px.chunks_exact(width as usize * 4) {
        pixels.extend_from_slice(row);
        pixels.extend_from_slice(row);
    }
    (
        Layers {
            width,
            height,
            pixels,
            rows_top: px(if click { 112 } else { 158 }),
            row_height: px(if click { 62 } else { 43 }),
            rows: v.rows.len(),
            highlight: v.highlight,
            page: v.page,
            scroll: v.scroll,
            depth: v.depth,
            scale: s,
            weights: vec![],
            alpha: (crate::knobs::MENU_OPACITY.get().clamp(0.80, 1.) * 255.) as u8,
            slide: 0,
        },
        d.overflow,
    )
}
