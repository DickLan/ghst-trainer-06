//! 06 single-player navigation. Keep original destination indices under two roots.
use crate::live::Live;
use crate::model::{Id, Item, Kind, Page};
pub const KEYS: &str = "快捷鍵";
pub const CONFIG: &str = "設定";
pub const LOCAL: &str = "本機";
pub const SPAWN: &str = "生成器";
pub const NAV: [(&str, usize); 8] = [
    ("自身", 2),
    ("載具", 5),
    ("武器", 4),
    ("傳送", 9),
    ("顯示", 15),
    ("世界", 10),
    ("生成器", 1),
    ("設定", 11),
];
fn link(id: Id, name: Id, n: usize) -> Item {
    Item::new(id, name, "", Kind::Submenu(n))
}
fn button(id: Id, name: Id) -> Item {
    Item::new(id, name, "", Kind::Action)
}
fn page(title: Id, items: Vec<Item>, tab: bool) -> Page {
    Page {
        title,
        items,
        tab,
        searchable: false,
    }
}

pub(crate) fn vehicle_group(id: &str) -> bool {
    id.starts_with("hdr.cars.") || id.starts_with("hdr.bikes.") || id.starts_with("hdr.fleet.")
}

pub(crate) fn weapon_group(id: &str) -> bool {
    id.starts_with("hdr.weapon.")
}

// Retain the catalog ids, including the headers of validated extra rows.
// Pinned settings stay on the index. Only final rows dispatch game actions.
pub(crate) fn group_weapons(pages: &mut Vec<Page>, index: usize) {
    let mut rows = std::mem::take(&mut pages[index].items).into_iter().peekable();
    while let Some(header) = rows.next() {
        if !header.header || !weapon_group(header.id) {
            pages[index].items.push(header);
            continue;
        }
        let mut items = Vec::new();
        while let Some(row) = rows.next_if(|i| i.id.starts_with(crate::tree::WEAPON_PREFIX)) {
            items.push(row);
        }
        if items.is_empty() { continue; }
        let title = crate::spawn_zh::weapon_title(header.label);
        let to = pages.len();
        pages[index].items.push(link(header.id, header.label, to));
        pages.push(Page { title, items, tab: false, searchable: true });
    }
    // Make categories visible in both layouts before the preset shortcuts.
    // A saved ordering is applied by the caller after this default layout.
    pages[index].items.sort_by_key(|i| {
        if i.id == "weapons.pickup" { 0 } else if weapon_group(i.id) { 1 } else { 2 }
    });
}

// Convert the catalog's existing group headers into links. Append only after
// both root tabs and all fixed pages have their final indices.
fn group_vehicles(pages: &mut Vec<Page>, index: usize) {
    let mut rows = std::mem::take(&mut pages[index].items).into_iter().peekable();
    while let Some(group) = rows.next() {
        if !group.header || !vehicle_group(group.id) {
            pages[index].items.push(group);
            continue;
        }
        let mut models = Vec::new();
        while let Some(row) = rows.next_if(|i| !i.header) {
            let digger = row.id == "model.digger";
            models.push(row);
            if digger {
                models.push(Item::new(
                    "variant.digger_claw",
                    "B3000 Claw",
                    "生成新的 B3000，等候確認夾爪後再上車",
                    Kind::Action,
                ).new_test());
            }
        }
        if models.is_empty() {
            continue;
        }
        let destination = pages.len();
        pages[index].items.push(link(group.id, group.label, destination));
        pages.push(Page {
            title: crate::spawn_zh::group_title(group.id).unwrap_or(group.label),
            items: models,
            tab: false,
            searchable: true,
        });
    }
}

pub fn arrange(mut p: Vec<Page>, live: &Live) -> Vec<Page> {
    let names = [
        "自身",
        "角色",
        "武器",
        "載具",
        "摩托車",
        "船隻",
        "飛行器",
        "傳送",
        "世界",
        "設定",
        "天氣",
        "時間",
        "載具改裝",
        "顯示",
        "人物屬性",
        "金錢",
        "更多載具選項",
    ];
    for (index, group) in p.iter_mut().enumerate() {
        group.tab = false;
        group.title = names[index];
        group
            .items
            .retain(|i| !matches!(i.id, "go.money" | "settings.hotkeys"));
        for i in &mut group.items {
            if let Kind::Submenu(n) = &mut i.kind {
                *n += 2;
            }
            i.label = label(i.id, i.label);
        }
    }
    // Atlas groups ammo under weapons. The backend and the hotkey use the same switch.
    let mut extra = Vec::new();
    p[0].items.retain(|i| {
        if matches!(i.id, "player.ammo" | "more.explosive" | "more.one_shot") {
            extra.push(i.clone().pinned());
            false
        } else {
            true
        }
    });
    p[2].items.splice(0..0, extra);
    p[0].items.sort_by_key(|i| match i.id {
        "player.never_wanted" => 0,
        "player.god" => 1,
        "player.heat_clear" => 2,
        "player.heal" => 3,
        _ => 4,
    });
    let carlist = p[3]
        .items
        .iter()
        .position(|i| i.id == "hdr.vehicle.spawn")
        .expect("vehicle list");
    let cars = p[3].items.split_off(carlist + 1);
    p[3].items.pop();
    p[3].searchable = false;
    let spawn_index = p.len() + 2;
    p[3].items.push(link("go.cars", "生成載具", spawn_index));
    p.push(Page {
        title: "汽車",
        items: cars,
        tab: false,
        searchable: true,
    });
    let key_index = p.len() + 2;
    p[9].items.splice(
        0..0,
        [
            button("go.style", "雙欄介面  Click UI"),
            link("go.keys", KEYS, key_index),
            button("go.menu_mode", "選單按鍵"),
            button("go.load06", "載入已儲存的配置"),
            button("go.save06", "儲存目前配置"),
        ],
    );
    let mut binds = vec![button("go.menu_key", "選單開關")];
    for id in live.ids() {
        if let Some(i) = p.iter().flat_map(|g| &g.items).find(|i| i.id == id) {
            binds.push(button(i.id, i.label));
        }
    }
    p.push(page(KEYS, binds, false));
    let misc = p.len() + 2;
    let misc_items = p[8]
        .items
        .iter()
        .filter(|i| {
            matches!(
                i.id,
                "world.inspect"
                    | "world.look"
                    | "world.skip_cutscene"
                    | "more.next_radio"
                    | "more.clear_effects"
                    | "more.stop_shake"
            )
        })
        .cloned()
        .collect();
    p.push(page("其他", misc_items, false));
    let main = page(
        LOCAL,
        vec![
            link("go.self", "自身", 2),
            link("go.arms", "武器", 4),
            link("go.cars", "載具", 5),
            link("go.tele", "傳送", 9),
            link("go.info", "顯示", 15),
            link("go.world", "世界", 10),
            link("go.misc", "其他", misc),
            link("go.settings", CONFIG, 11),
        ],
        true,
    );
    let mut spawn = vec![
        link("go.carlist", "汽車", spawn_index),
        link("go.bikes", "摩托車", 6),
        link("go.boats", "船隻", 7),
        link("go.planes", "飛行器", 8),
        link("go.peds", "角色", 3),
    ];
    spawn.extend(
        p[8].items
            .iter()
            .filter(|i| matches!(i.id, "world.prop" | "world.companion"))
            .cloned(),
    );
    let squad = p[8].items.iter()
        .filter(|i| i.id == "world.companion" || i.id.starts_with("world.squad_"))
        .cloned()
        .collect();
    p[8].items.retain(|i|!i.id.starts_with("world.squad_"));
    spawn.push(link("go.squad","同伴管理",p.len()+2));
    p.push(page("同伴管理",squad,false));
    p.insert(0, page(SPAWN, spawn, true));
    p.insert(0, main);
    group_vehicles(&mut p, spawn_index);
    group_vehicles(&mut p, 6);
    p[spawn_index].items.sort_by_key(|row| row.id != "hdr.cars.exotic");
    crate::fleet::append(&mut p);
    // Keep existing category indices and hotkeys intact.
    p[1].items.extend([
        Item::new("fleet08.keep","保留多台載具","關閉後下次叫車只留最新一台，仍保護乘坐和掛接車輛",Kind::Toggle),
        Item::new("fleet08.limit","載具保留上限","預設 20 台，達上限時換掉最早的空車",Kind::Number {
            min:1.0, max:20.0, step:1.0, decimals:0, suffix:" 台",
        }),
        Item::new("fleet08.clear","清除生成的空車","只清本次叫出的空車，保留有人乘坐或已掛接的車輛",Kind::Action),
    ]);
    // Honor within-section order saved by the flat menu before splitting it.
    live.order.apply(&mut p[4..5]);
    group_weapons(&mut p, 4);
    live.order.apply(&mut p);
    p
}
pub(crate) fn label(id: Id, old: Id) -> Id {
    match id {
        "world.waypoint" => "傳送到導航點",
        "player.never_wanted" => "永不通緝",
        "player.god" => "無敵模式",
        "player.ammo" => "無限彈藥",
        "player.heat_clear" => "清除通緝與熱度",
        "player.heal" => "恢復生命",
        "player.stamina" => "無限體力",
        "player.fast_run" => "快速奔跑",
        "player.proof_bullet" => "防彈",
        "player.proof_fire" => "防火",
        "player.proof_explosion" => "防爆",
        "player.proof_fall" => "防摔傷",
        "player.no_ragdoll" => "不倒地",
        "player.wanted" => "通緝等級",
        "player.criminal" => "犯罪等級",
        "player.relationship" => "關係等級",
        "go.character" => "角色",
        "go.attributes" => "人物屬性",
        "hdr.player.more" => "進階選項",
        "more.invisible" => "隱身",
        "more.police_ignore" => "警察忽略玩家",
        "more.everyone_ignore" => "所有人忽略玩家",
        "more.super_jump" => "超級跳躍",
        "more.noclip" => "穿牆模式",
        "more.freeze" => "固定位置",
        "more.breath" => "水下呼吸",
        "more.armour" => "補滿體力與護甲",
        "more.explosive" => "爆炸子彈",
        "more.one_shot" => "一擊必殺",
        "swap.lead" => "切換男女主角",
        "swap.nearest" => "切換到附近角色",
        "swap.back" => "恢復原角色",
        "weapons.pickup" => "給予位置",
        "weapons.loadout" => "取得預設組合",
        "hdr.vehicle.current" => "目前載具",
        "vehicle.repair" => "修復並清潔",
        "vehicle.flip" => "翻正載具",
        "vehicle.boost" => "加速",
        "vehicle.god" => "載具無敵",
        "vehicle.engine" => "引擎",
        "vehicle.power" => "提升動力",
        "go.vehicle_more" => "更多載具選項",
        "go.customize" => "載具改裝",
        "more.veh_fix_tyres" => "修復輪胎",
        "more.veh_tyres" => "防爆輪胎",
        "more.veh_autorepair" => "自動維修",
        "more.veh_invisible" => "載具隱形",
        "more.veh_seatbelt" => "安全帶",
        "more.veh_doors_open" => "開門",
        "more.veh_doors_shut" => "關門",
        "more.veh_lock" => "上鎖",
        "more.veh_unlock" => "解鎖",
        "more.veh_lights" => "車燈",
        "more.veh_windows_down" => "降下車窗",
        "more.veh_windows_up" => "升起車窗",
        "more.veh_jump" => "載具跳躍",
        "more.veh_stop" => "立即停車",
        "more.veh_dirt" => "髒污程度",
        "more.veh_speed_limit" => "最高時速",
        "more.veh_power" => "動力倍率",
        "more.veh_enter_nearest" => "進入最近的載具",
        "teleport.vehicle_waypoint" => "連車傳送到附近道路",
        "teleport.save" => "儲存目前位置 1",
        "teleport.load" => "返回位置 1",
        "teleport.forward" => "前進 10 公尺",
        "more.tp_fwd50" => "前進 50 公尺",
        "more.tp_up" => "上移 10 公尺",
        "more.tp_down" => "下移 10 公尺",
        "more.tp_nearest_vehicle" => "前往最近的載具",
        "more.tp_other" => "前往另一名主角",
        "more.bring_other" => "呼叫另一名主角",
        "more.tp_save2" => "儲存目前位置 2",
        "more.tp_load2" => "返回位置 2",
        "more.tp_save3" => "儲存目前位置 3",
        "more.tp_load3" => "返回位置 3",
        "go.time" => "時間",
        "go.weather" => "天氣",
        "go.info" => "顯示資訊",
        "time.paused" => "凍結時間",
        "time.hour" => "小時",
        "time.system" => "同步系統時間",
        "time.forward" => "前進一小時",
        "time.back" => "倒退一小時",
        "world.slow" => "慢動作",
        "world.clear_area" => "清空周圍區域",
        "world.skip_cutscene" => "跳過過場動畫",
        "world.skip_mission" => "跳過任務",
        "world.skip_checkpoint" => "跳過檢查點",
        "world.mission_patches" | "settings.mission_patches" => "實驗性任務修改",
        "world.inspect" => "檢查目前狀態",
        "world.companion" => "生成同伴(Spawn companion)",
        "world.prop" => "生成物件",
        "world.look" => "檢查眼前物件",
        "more.sunrise" => "日出",
        "more.population" => "交通與人口",
        "more.traffic" => "車流密度",
        "more.peds" => "行人密度",
        "more.no_npcs" => "清除行人和車流",
        "more.no_cops" => "停用隨機警察",
        "more.no_trains" => "停用隨機列車",
        "more.no_boats" => "停用隨機船隻",
        "more.peds_flee" => "行人逃離",
        "more.gravity" => "重力",
        "more.rain" => "雨量",
        "more.wind" => "風速",
        "more.clear_effects" => "清除畫面效果",
        "more.stop_shake" => "停止鏡頭晃動",
        "more.next_radio" => "下一首電台歌曲",
        "weather.type" => "天氣類型",
        "weather.natural" => "自然天氣",
        "info.speed" => "速度",
        "info.health" => "生命值",
        "menu.scale" => "介面大小",
        "menu.side" => "選單位置",
        "menu.opacity" => "不透明度",
        "menu.motion" => "動畫",
        "settings.previews" => "圖片預覽",
        "settings.badges" => "狀態標示",
        "settings.about" => "關於 GHST",
        "info.position" => "目前座標",
        "info.wanted" => "通緝等級",
        "world.morning" => "早上",
        "world.noon" => "中午",
        "world.evening" => "傍晚",
        "world.night" => "午夜",
        "more.veh_spawn_clean" => "生成乾淨載具",
        "more.veh_remove_tracker" => "移除追蹤器",
        "more.veh_register" => "登記載具",
        "more.veh_explode" => "引爆載具",
        "more.nos" => "氮氣加速",
        "more.nos_strength" => "氮氣強度",
        "more.nitrous" => "氮氣系統",
        "more.juggernaut" => "強力衝撞",
        "more.juggernaut_strength" => "衝撞力道",
        "weather.freeze" => "鎖定天氣",
        "more.neon" => "霓虹燈",
        "more.light_colour" | "custom.light_colour" => "車燈顏色",
        "custom.max_all" => "最高改裝",
        "custom.neon_colour" => "霓虹燈顏色",
        "custom.neon_front" => "前方霓虹燈",
        "custom.neon_rear" => "後方霓虹燈",
        "custom.neon_sides" => "兩側霓虹燈",
        "custom.primary" => "主色",
        "custom.secondary" => "副色",
        "custom.random" => "隨機顏色",
        "custom.stock" => "原廠設定",
        "custom.tint" => "車窗隔熱紙",
        "custom.wheels" => "輪圈",
        "hdr.custom.cosmetics" => "外觀",
        "hdr.cars.yours" => "擁有的載具",
        "more.weapons_basic" => "06 基礎組合",
        "more.weapons_gunslinger" => "06 槍手組合",
        "more.weapons_heavy" => "06 重型組合",
        "more.weapons_stealth" => "06 潛行組合",
        _ => old,
    }
}

// Glyphs for asynchronous B3000 status messages in the menu font atlas.
const _: &str = "少看稍符缺試識辨逾";

// Utility vehicle notifications rendered by the trainer.
const _: &str = "仍求當落要";
