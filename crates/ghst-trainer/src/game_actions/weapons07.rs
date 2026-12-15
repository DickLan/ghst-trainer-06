//! Story-mode GHST 06. Only invoked by the trainer's normal deferred game update.
//! https://kerosene.gg/research/weapons/giving-weapons-and-ammo/
//! The game's own 1.0.2.1 give builds a request (192DA80) and submits it
//! (192D31D) to the same InvAddWeapon used by GHST. A transaction is not a receipt.
use super::{Game, PLAYER_PED_ID, nat::N, read_u32, viper};
use crate::{log::line as log, mem};
use leonida_menu::{knobs, weapons07 as db};
use leonida_sites::engine::{self as eng, Engine, inventory as inv};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
type Entity = [u64; 2];
type Res<T> = Result<T, String>;
const VALID: u64 = 0xA30CCB4C6C838EE9;
const CARRY: u64 = 0x2BD74AAD0D65E791;
const OWNED: u64 = 0x770BD74372134FD0;
const EQUIP: u64 = 0xAB6883F352096D4D;
const CURRENT: u64 = 0x465FE2ABC5781BB4;
const DROP: u64 = 0x1AFD2C98310B39A2;
const MAX_AMMO: u64 = 0x85DF36CC23E9EDD3;
const AMMO_TYPE: u64 = 0xCD94608B80152C74;
const SET_AMMO: u64 = 0xEE189281A02E1E0F;
pub(super) const REQUIRED: &[(&str, u64)] = &[
    ("player", PLAYER_PED_ID),
    ("valid", VALID),
    ("carrying", CARRY),
    ("owned", OWNED),
    ("equip", EQUIP),
    ("current", CURRENT),
];
const FLOOR: &[(&str, u64)] = &[("drop", DROP), ("exists", N::DOES_ENTITY_EXIST.hash)];
const BASIC: u32 = 0x63701876;
const TIMEOUT: u64 = 120;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static LISTED: AtomicBool = AtomicBool::new(false);
static RUN: Mutex<Option<Batch>> = Mutex::new(None);
static SCAN: Mutex<(usize, Vec<u32>)> = Mutex::new((0, Vec::new()));
pub(super) fn due(frame: u64) -> bool {
    ACTIVE.load(Ordering::Acquire) || (!LISTED.load(Ordering::Acquire) && frame.is_multiple_of(6))
}

// Story-mode presets. The game's NPC collections do not populate a protagonist's wheel.
// No silent confiscation or "remove" mode. At most two long and two short per preset.
pub(super) fn preset(i: usize) -> Res<&'static [u32]> {
    Ok(match i {
        0 => &[BASIC, 0x77080F3E, 0xF238661C, 0x6B992EEE],
        1 => &[0x63900E61, 0x796A1F2A, 0x5694B416],
        2 => &[0x29EB8AE0, 0xD1882243, 0x7115D13A],
        3 => &[db::SHOCKER, 0x5875B5DC, 0x6B992EEE],
        _ => return Err("無此組合".into()),
    })
}

#[repr(C, align(16))]
struct Give([u8; inv::GIVE_REQ_SIZE]);
impl Give {
    fn new(hash: u32, swap: bool) -> Self {
        let mut req = Self([0; inv::GIVE_REQ_SIZE]);
        let mut put = |at: usize, v: u32| req.0[at..at + 4].copy_from_slice(&v.to_le_bytes());
        // 192DE36..192DE70, 2EE4C2C. Equip + selector 2 + drop the displaced item (1).
        put(0x28, 1);
        put(0x2c, if swap { 2 } else { 1 });
        put(0x7c, u32::from(swap));
        put(inv::GIVE_WEAPON_HASH, hash);
        put(inv::GIVE_REASON, 0xE4DF46D5); // default, not an existing pickup
        // The public give cell 0xFFFFFFFF00000001 selects branch 1 at 192DC24.
        // 192DDC4 copies the signed high word (-1) verbatim, NOT the low 1.
        put(inv::GIVE_AMMO, u32::MAX);
        put(inv::GIVE_SLOT_HINT, inv::SLOT_NONE);
        req
    }
}

// The only constructor is in the title-thread functions below.
struct GameApi<'a>(&'a Game);
trait Api {
    fn player(&self) -> Res<Entity>;
    fn valid(&self, h: u32) -> Res<bool>;
    fn carried(&self, p: Entity, h: u32) -> Res<bool>;
    fn owned(&self, p: Entity, h: u32) -> Res<bool>;
    fn give(&self, p: Entity, h: u32, swap: bool) -> Res<u32>;
    fn equip(&self, p: Entity, h: u32) -> Res<()>;
    fn hand(&self, p: Entity) -> Res<u32>;
    fn drop_current(&self, p: Entity) -> Res<Entity>;
    fn exists(&self, e: Entity) -> Res<bool>;
    fn refill(&self, p: Entity, h: u32);
}
impl GameApi<'_> {
    fn call(&self, n: u64, x: &[u64]) -> Res<[u64; 4]> {
        // SAFETY: private wrapper used only in the existing deferred title update;
        // argument widths and result slots checked on 1.0.2.1.
        unsafe { self.0.native(n, x) }
    }
}
impl Api for GameApi<'_> {
    fn player(&self) -> Res<Entity> {
        let r = self.call(PLAYER_PED_ID, &[])?;
        if r[0] == 0 || self.0.ped().is_none() {
            return Err("角色尚未就緒".into());
        }
        Ok([r[0], r[1]])
    }
    fn valid(&self, h: u32) -> Res<bool> {
        Ok(h != 0 && h != db::UNARMED && self.call(VALID, &[h.into()])?[0] & 0xff != 0)
    }
    fn carried(&self, p: Entity, h: u32) -> Res<bool> {
        Ok(self.call(CARRY, &[p[0], p[1], h.into()])?[0] & 0xff != 0)
    }
    fn owned(&self, p: Entity, h: u32) -> Res<bool> {
        Ok(self.call(OWNED, &[p[0], p[1], h.into(), 0, 0])?[0] & 0xff != 0)
    }
    fn give(&self, p: Entity, h: u32, swap: bool) -> Res<u32> {
        let g = self.0;
        if self.player()? != p || !g.vipers_build {
            return Err("角色或版本已改變".into());
        }
        let ped = g.ped().ok_or("找不到角色")?;
        let id = read_u32(ped + eng::ENTITY_ID).ok_or("讀不到角色編號")?;
        let registry = mem::read_u64(g.eng(Engine::ItemDefRegistry)?).unwrap_or_default() as usize;
        if registry == 0 {
            return Err("道具表尚未載入".into());
        }
        let mut req = Give::new(h, swap);
        #[repr(C, align(16))]
        struct Callback([u8; inv::CALLBACK_SIZE]);
        let mut cb = Callback([0; inv::CALLBACK_SIZE]);
        let mut txn = 0u32;
        // SAFETY: same checked ABI, query offset and synchronous copy as the original
        // GHST path. The query may normalize the item definition in place.
        unsafe {
            let find: unsafe extern "win64" fn(usize, u32) -> usize =
                std::mem::transmute(g.eng(Engine::ItemDefFind)?);
            let rec = find(registry, h);
            if rec == 0 || read_u32(rec + eng::ITEMDEF_REC_TYPE) != Some(eng::ITEM_TYPE_WEAPON) {
                return Err("此項目無法放入角色裝備欄".into());
            }
            let get: unsafe extern "win64" fn(u32) -> usize =
                std::mem::transmute(g.eng(Engine::InventoryGet)?);
            let inv = get(id);
            if inv == 0 {
                return Err("角色沒有背包".into());
            }
            let add: unsafe extern "win64" fn(usize, *mut u32, *mut u8, *mut u8) =
                std::mem::transmute(g.eng(Engine::InvAddWeapon)?);
            add(
                inv + inv::QUERY,
                &mut txn,
                req.0.as_mut_ptr(),
                cb.0.as_mut_ptr(),
            );
        }
        Ok(txn)
    }
    fn equip(&self, p: Entity, h: u32) -> Res<()> {
        self.call(EQUIP, &[p[0], p[1], h.into(), 1, 0, 0, 0, 0])?;
        Ok(())
    }
    fn hand(&self, p: Entity) -> Res<u32> {
        let mut val = 0u64;
        let ok = self.call(CURRENT, &[p[0], p[1], (&raw mut val) as u64, 0, 0])?[0] & 0xff;
        Ok(if ok != 0 { val as u32 } else { 0 })
    }
    fn drop_current(&self, p: Entity) -> Res<Entity> {
        let r = self.call(DROP, &[p[0], p[1], 1, 0, 0, 0])?;
        Ok([r[0], r[1]])
    }
    fn exists(&self, e: Entity) -> Res<bool> {
        Ok(e[0] != 0 && self.call(N::DOES_ENTITY_EXIST.hash, &e)?[0] & 0xff != 0)
    }
    fn refill(&self, p: Entity, h: u32) {
        let n = viper::config().ammo;
        if n == 0 {
            return;
        }
        let Ok(kind) = self.call(AMMO_TYPE, &[p[0], p[1], h.into()]) else {
            return;
        };
        let typ = kind[0] as u32;
        if typ == 0 || typ == u32::MAX {
            return;
        }
        let mut max = 0u64;
        if self
            .call(MAX_AMMO, &[p[0], p[1], (&raw mut max) as u64, h.into()])
            .is_ok_and(|r| r[0] & 255 != 0)
            && (max as i32) > 0
        {
            let _ = self.call(
                SET_AMMO,
                &[p[0], p[1], typ.into(), n.min(max as u32).into(), 0],
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Start,
    Carry,
    Select,
    Ground(Entity),
    Restore(Entity),
}
struct Job {
    hash: u32,
    floor: bool,
    phase: Phase,
    since: u64,
    prior: bool,
}
impl Job {
    fn new(hash: u32, floor: bool) -> Self {
        Self {
            hash,
            floor,
            phase: Phase::Start,
            since: 0,
            prior: false,
        }
    }
    fn next(&mut self, phase: Phase, f: u64) {
        self.phase = phase;
        self.since = f;
    }
    fn step(&mut self, api: &impl Api, p: Entity, f: u64) -> Res<Option<&'static str>> {
        if p != api.player()? {
            return Err("角色改變，已停止".into());
        }
        let h = self.hash;
        let age = f.saturating_sub(self.since);
        if self.phase != Phase::Start && age == 0 {
            return Ok(None);
        }
        match self.phase {
            Phase::Start => {
                if !api.valid(h)? {
                    return Err("遊戲無法辨識這個項目".into());
                }
                self.prior = api.carried(p, h)?;
                if !self.prior {
                    let txn = api.give(p, h, true)?;
                    log(&format!(
                        "W07 {h:08X} floor={} txn={txn} swap=drop",
                        self.floor
                    ));
                    if txn == 0 && !api.carried(p, h)? {
                        return Err(if api.owned(p, h)? {
                            "已擁有，背包拒絕移入隨身欄"
                        } else {
                            "背包拒絕加入，請確認角色可換裝"
                        }
                        .into());
                    }
                }
                self.next(Phase::Carry, f);
            }
            Phase::Carry => {
                if api.carried(p, h)? {
                    if !self.prior || !self.floor {
                        api.refill(p, h);
                    }
                    api.equip(p, h)?;
                    self.next(Phase::Select, f)
                } else if age >= TIMEOUT {
                    return Err(if api.owned(p, h)? {
                        "已入庫，但未進入隨身欄"
                    } else {
                        "背包未收到裝備"
                    }
                    .into());
                }
            }
            Phase::Select => {
                if !api.carried(p, h)? {
                    return Err("裝備已離開隨身欄，操作中止".into());
                }
                let current = api.hand(p)?;
                if current == h {
                    if !self.floor {
                        return Ok(Some(if self.prior {
                            "已持有，已切換到手上"
                        } else {
                            "已確認隨身並拿在手上"
                        }));
                    }
                    // Never issue a drop until both the carried and the hand readback match.
                    let obj = api.drop_current(p)?;
                    if obj[0] == 0 {
                        return Err("遊戲未回傳掉落物，請檢查隨身欄".into());
                    }
                    self.next(Phase::Ground(obj), f);
                } else if age >= TIMEOUT {
                    if self.floor {
                        return Err("未拿到指定裝備，沒有丟棄其他物品".into());
                    }
                    return Ok(Some("已確認在隨身欄，尚未拿到手上"));
                }
            }
            Phase::Ground(obj) => {
                if age >= 4 && api.exists(obj)? && api.hand(p)? != h {
                    if self.prior && !api.carried(p, h)? {
                        // Preserve an already carried copy. This request may not displace another item.
                        if api.give(p, h, false)? == 0 {
                            return Err("已有地面物件，原隨身裝備未能補回".into());
                        }
                        self.next(Phase::Restore(obj), f)
                    } else {
                        return Ok(Some("已確認地面掉落物"));
                    }
                } else if age >= TIMEOUT {
                    return Err("未確認地面掉落物，請檢查隨身欄".into());
                }
            }
            Phase::Restore(obj) => {
                if api.carried(p, h)? {
                    if !api.exists(obj)? {
                        return Err("原裝備已補回，地面物件已消失".into());
                    }
                    return Ok(Some("已確認地面掉落物，原裝備已補回"));
                }
                if age >= TIMEOUT {
                    return Err("已掉落，原裝備未能補回".into());
                }
            }
        }
        Ok(None)
    }
}
struct Batch {
    player: Entity,
    items: Vec<Job>,
    index: usize,
    ok: usize,
    last: u64,
}
pub(super) unsafe fn start(g: &Game, hashes: &[u32], floor: bool) -> Res<String> {
    if !g.vipers_build {
        return Err("需要遊戲 1.0.2.1".into());
    }
    if let Some(why) = viper::missing(g, viper::Feat::Loadout) {
        return Err(why);
    }
    if floor && FLOOR.iter().any(|(_, h)| g.natives.find(*h).is_none()) {
        return Err("無法檢查地面物件，本次未換裝".into());
    }
    if hashes.is_empty() {
        return Err("組合沒有項目".into());
    }
    let mut run = RUN.lock().unwrap_or_else(|e| e.into_inner());
    if run.is_some() {
        return Err("正在處理上一次裝備，請稍候".into());
    }
    let p = GameApi(g).player()?;
    *run = Some(Batch {
        player: p,
        items: hashes.iter().map(|&h| Job::new(h, floor)).collect(),
        index: 0,
        ok: 0,
        last: u64::MAX,
    });
    ACTIVE.store(true, Ordering::Release);
    Ok(format!(
        "W07 queued {} floor={floor} {hashes:08X?}",
        hashes.len()
    ))
}
fn scan(api: &GameApi) {
    if LISTED.load(Ordering::Acquire) || api.player().is_err() {
        return;
    }
    if !api.0.vipers_build || api.0.natives.find(VALID).is_none() {
        LISTED.store(true, Ordering::Release);
        log("W07 cannot validate catalogue on this build");
        return;
    }
    let mut s = SCAN.lock().unwrap_or_else(|e| e.into_inner());
    if s.0 == 0 && !api.valid(BASIC).unwrap_or(false) {
        return;
    }
    let end = (s.0 + 24).min(db::CANDIDATES.len());
    for c in &db::CANDIDATES[s.0..end] {
        if api.valid(c.hash).unwrap_or(false) {
            s.1.push(c.hash)
        }
    }
    s.0 = end;
    if s.0 == db::CANDIDATES.len() {
        db::publish(&s.1);
        LISTED.store(true, Ordering::Release);
        log(&format!(
            "W07 catalog base=57 extra={} total={} Shocker={} valid extras={:08X?}",
            s.1.len(),
            57 + s.1.len(),
            s.1.contains(&db::SHOCKER),
            s.1
        ));
    }
}
pub(super) unsafe fn tick(g: &Game, f: u64) {
    let api = GameApi(g);
    scan(&api);
    if !ACTIVE.load(Ordering::Acquire) {
        return;
    }
    let mut run = RUN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(batch) = run.as_mut() else { return };
    if batch.last == f {
        return;
    }
    batch.last = f;
    let job = &mut batch.items[batch.index];
    let result = job.step(&api, batch.player, f);
    let (msg, warn) = match result {
        Ok(None) => return,
        Ok(Some(msg)) => {
            batch.ok += 1;
            (msg.to_string(), false)
        }
        Err(msg) => (msg, true),
    };
    log(&format!(
        "W07 {:08X} floor={} stage={:?} failed={warn} {msg}",
        job.hash, job.floor, job.phase
    ));
    batch.index += 1;
    let total = batch.items.len();
    if batch.index == total || api.player().ok() != Some(batch.player) {
        if total == 1 {
            knobs::notify(msg, warn)
        } else {
            knobs::notify(
                format!("組合逐項確認 {}/{}，請留意滿欄掉落", batch.ok, total),
                batch.ok != total,
            )
        }
        *run = None;
        ACTIVE.store(false, Ordering::Release);
    } else {
        knobs::notify(format!("組合 {}/{total}　{msg}", batch.index), warn)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    const P: Entity = [7, 8];
    const OBJ: Entity = [81, 9];
    #[derive(Default)]
    struct Sim {
        carried: Cell<bool>,
        hand: Cell<u32>,
        txn: Cell<u32>,
        entity: Cell<bool>,
        create: Cell<bool>,
        events: RefCell<Vec<&'static str>>,
    }
    impl Api for Sim {
        fn player(&self) -> Res<Entity> {
            Ok(P)
        }
        fn valid(&self, h: u32) -> Res<bool> {
            Ok(h == db::SHOCKER)
        }
        fn carried(&self, _: Entity, _: u32) -> Res<bool> {
            Ok(self.carried.get())
        }
        fn owned(&self, _: Entity, _: u32) -> Res<bool> {
            Ok(true)
        }
        fn give(&self, _: Entity, _: u32, swap: bool) -> Res<u32> {
            self.events
                .borrow_mut()
                .push(if swap { "swap" } else { "keep" });
            Ok(self.txn.get())
        }
        fn equip(&self, _: Entity, _: u32) -> Res<()> {
            self.events.borrow_mut().push("equip");
            Ok(())
        }
        fn hand(&self, _: Entity) -> Res<u32> {
            Ok(self.hand.get())
        }
        fn drop_current(&self, _: Entity) -> Res<Entity> {
            assert_eq!(self.hand.get(), db::SHOCKER);
            self.events.borrow_mut().push("drop");
            Ok(if self.create.get() { OBJ } else { [0; 2] })
        }
        fn exists(&self, e: Entity) -> Res<bool> {
            assert_eq!(e, OBJ);
            Ok(self.entity.get())
        }
        fn refill(&self, _: Entity, _: u32) {}
    }
    fn new(floor: bool) -> (Sim, Job) {
        let api = Sim::default();
        api.txn.set(47);
        (api, Job::new(db::SHOCKER, floor))
    }
    #[test]
    fn swap_drops_displaced_never_removes_it() {
        for swap in [true, false] {
            let g = Give::new(db::SHOCKER, swap);
            let at = |i: usize| u32::from_le_bytes(g.0[i..i + 4].try_into().unwrap());
            assert_eq!(
                (at(0x28), at(0x2c), at(0x7c)),
                if swap { (1, 2, 1) } else { (1, 1, 0) }
            );
            assert_eq!(
                (at(0x64), at(0x70), at(0x74), at(0x78)),
                (db::SHOCKER, 0xe4df46d5, u32::MAX, 0xa1212100)
            );
            assert_eq!(&g.0[0x80..0x83], &[0u8; 3]);
        }
    }
    #[test]
    fn transaction_alone_never_confirms() {
        for floor in [true, false] {
            let (api, mut j) = new(floor);
            for t in [0, 1, 50, 119] {
                assert_eq!(j.step(&api, P, t), Ok(None))
            }
            assert!(j.step(&api, P, 120).unwrap_err().contains("未進入"));
            assert_eq!(&*api.events.borrow(), &["swap"]);
        }
    }
    #[test]
    fn invalid_and_rejected_and_character_switch() {
        let (api, mut j) = new(true);
        assert!(Job::new(0, true).step(&api, P, 1).is_err());
        assert!(j.step(&api, [9; 2], 1).is_err());
        assert!(api.events.borrow().is_empty());
        api.txn.set(0);
        assert!(j.step(&api, P, 1).is_err());
        assert_eq!(&*api.events.borrow(), &["swap"]);
    }
    #[test]
    fn body_waits_for_real_equipment() {
        let (api, mut j) = new(false);
        assert_eq!(j.step(&api, P, 0), Ok(None));
        api.carried.set(true);
        assert_eq!(j.step(&api, P, 1), Ok(None));
        api.hand.set(BASIC);
        assert_eq!(j.step(&api, P, 5), Ok(None));
        api.hand.set(db::SHOCKER);
        assert!(j.step(&api, P, 6).unwrap().unwrap().contains("拿在手上"));
        assert_eq!(&*api.events.borrow(), &["swap", "equip"]);
    }
    fn to_hand(api: &Sim, j: &mut Job) {
        assert_eq!(j.step(api, P, 0), Ok(None));
        api.carried.set(true);
        assert_eq!(j.step(api, P, 1), Ok(None));
        api.hand.set(BASIC);
        assert_eq!(j.step(api, P, 2), Ok(None));
        api.hand.set(db::SHOCKER);
    }
    #[test]
    fn wrong_target_and_rejected_drop() {
        let (api, mut j) = new(true);
        to_hand(&api, &mut j);
        api.hand.set(BASIC);
        assert!(j.step(&api, P, 121).is_err());
        assert!(!api.events.borrow().contains(&"drop"));
        let (api, mut j) = new(true);
        to_hand(&api, &mut j);
        assert!(j.step(&api, P, 3).is_err());
    }
    #[test]
    fn ground_object_must_survive_and_leave_hand() {
        for confirmed in [false, true] {
            let (api, mut j) = new(true);
            to_hand(&api, &mut j);
            api.create.set(true);
            assert_eq!(j.step(&api, P, 3), Ok(None));
            api.entity.set(true);
            assert_eq!(j.step(&api, P, 4), Ok(None));
            api.hand.set(0);
            api.entity.set(false);
            assert_eq!(j.step(&api, P, 5), Ok(None));
            api.entity.set(confirmed);
            let r = j.step(&api, P, 124);
            if confirmed {
                assert!(r.unwrap().is_some())
            } else {
                assert!(r.is_err())
            }
            assert_eq!(&*api.events.borrow(), &["swap", "equip", "drop"]);
        }
    }
    #[test]
    fn duplicate_restores_only_without_another_swap() {
        let (api, mut j) = new(true);
        api.carried.set(true);
        to_hand(&api, &mut j);
        api.create.set(true);
        assert_eq!(j.step(&api, P, 3), Ok(None));
        api.entity.set(true);
        api.hand.set(0);
        api.carried.set(false);
        assert_eq!(j.step(&api, P, 7), Ok(None));
        api.carried.set(true);
        assert!(j.step(&api, P, 9).unwrap().unwrap().contains("補回"));
        assert_eq!(&*api.events.borrow(), &["equip", "drop", "keep"]);
    }
    #[test]
    fn presets_and_f4_rows_use_existing_dispatch() {
        use leonida_menu::tree::{WEAPON_SETS, weapon_hash};
        for c in db::CANDIDATES {
            assert_eq!(viper::feat(c.id), Some(viper::Feat::Weapon(c.hash)));
            assert_eq!(weapon_hash(c.id), Some(c.hash))
        }
        for (i, (id, _, _)) in WEAPON_SETS.into_iter().enumerate() {
            assert_eq!(
                super::super::more::feat(id),
                Some(super::super::more::M::WeaponSet(i))
            );
            assert!(
                preset(i).unwrap().iter().all(|&h| h == db::SHOCKER
                    || leonida_menu::catalog::WEAPONS.iter().any(|w| w.hash == h))
            )
        }
    }
}
