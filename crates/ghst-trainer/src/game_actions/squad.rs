//! Spawned story-mode companions. Only deferred title callbacks construct Story.
//! Native signatures from modpapi ScriptHook VI, CC BY 4.0, Xbox 1.0.2.1,
//! ViceHook data/natives-1794606036.json revision f08ca1ff2276d46d0ee3e2e3700938a856425cbc.
use super::{
    Game,
    nat::{N, f, v3},
};
use crate::log::line as log;
use leonida_menu::{knobs, model::Value};
use leonida_sites::engine::Engine;
use std::{
    collections::BTreeMap,
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

type Ref = [u64; 2];
const ZERO: Ref = [0; 2];
const MAX: usize = 7;
const POLL: Duration = Duration::from_millis(350);
const SCAN: Duration = Duration::from_millis(650);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static SELECTED: AtomicUsize = AtomicUsize::new(0);
static PARTY: LazyLock<Mutex<Party>> = LazyLock::new(|| Mutex::new(Party::default()));
static NEXT_FRAME: AtomicU64 = AtomicU64::new(0);
pub(super) fn due(frame: u64) -> bool {
    ACTIVE.load(Relaxed) && frame >= NEXT_FRAME.load(Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Select,
    Attack,
    Dismiss,
    Delete,
    DismissAll,
    DeleteAll,
}
pub(super) fn command(id: &str) -> Option<Command> {
    Some(match id {
        "world.squad_select" => Command::Select,
        "world.squad_attack" => Command::Attack,
        "world.squad_dismiss" => Command::Dismiss,
        "world.squad_delete" => Command::Delete,
        "world.squad_dismiss_all" => Command::DismissAll,
        "world.squad_delete_all" => Command::DeleteAll,
        _ => return None,
    })
}
pub(super) fn selected() -> usize {
    SELECTED.load(Relaxed)
}
struct Story<'a>(&'a Game);
impl Story<'_> {
    fn run(&self, n: N, args: &[u64]) -> Result<[u64; 4], String> {
        // SAFETY: Story is local to a deferred update; Game::call enforces the native slot count.
        unsafe { self.0.call(n, args) }
    }
    fn yes(&self, n: N, args: &[u64]) -> Result<bool, String> {
        Ok(self.run(n, args)?[0] & 255 != 0)
    }
    fn player(&self) -> Result<Ref, String> {
        unsafe { self.0.ped_h() }
    }
    fn valid(&self, r: Ref) -> Result<bool, String> {
        if r == ZERO {
            return Ok(false);
        }
        self.yes(N::DOES_ENTITY_EXIST, &r)
    }
    fn vehicle(&self, p: Ref) -> Result<Ref, String> {
        if !self.yes(IS_SEATED, &[p[0], p[1], 0, 0, 0])? {
            return Ok(ZERO);
        }
        let v = self.run(N::GET_VEHICLE_PED_IS_USING, &[p[0], p[1], 0])?;
        if [v[0], v[1]] == ZERO {
            return Err("乘坐狀態切換中".into());
        }
        Ok([v[0], v[1]])
    }
    fn protect(&self, p: Ref, me: Ref, allies: &[Ref]) -> Result<bool, String> {
        if p == me
            || allies.contains(&p)
            || !self.valid(p)?
            || !self.yes(IS_PED, &p)?
            || self.yes(PLAYER, &p)?
            || self.yes(DEAD, &p)?
        {
            return Ok(true);
        }
        let g = self.run(GROUP, &me)?;
        Ok([g[0], g[1]] != ZERO && self.yes(GROUP_MEMBER, &[p[0], p[1], g[0], g[1], 0])?)
    }
    fn aimed(&self) -> Result<Ref, String> {
        let player = self.run(N::GET_PLAYER_INDEX, &[])?[0] & 0xffff_ffff;
        #[repr(C, align(16))]
        struct Out([u64; 4]);
        let mut out = Out([0; 4]);
        if self.yes(
            N::GET_ENTITY_PLAYER_IS_FREE_AIMING_AT,
            &[player, out.0.as_mut_ptr() as u64],
        )? {
            Ok([out.0[0], out.0[1]])
        } else {
            Ok(ZERO)
        }
    }
    fn owned(&self, m: &Member, me: Ref) -> Result<bool, String> {
        Ok(m.id != me
            && self.valid(m.id)?
            && !self.yes(PLAYER, &m.id)?
            && self.run(MODEL, &m.id)?[0] == m.model)
    }
    fn release(&self, m: &Member, me: Ref, delete: bool) -> Result<(), String> {
        if !self.owned(m, me)? {
            return Err("隊員身分已改變，未操作 NPC".into());
        }
        #[repr(C, align(16))]
        struct Entity(Ref);
        let mut entity = Entity(m.id);
        let p = m.id;
        if delete {
            self.run(DELETE, &[entity.0.as_mut_ptr() as u64])?;
            if self.valid(p)? {
                return Err("遊戲尚未移除這名隊員，已保留編號供重試".into());
            }
        } else {
            self.run(CLEAR, &[p[0], p[1], 0, 0])?;
            self.run(BLOCK, &[p[0], p[1], 0])?;
            self.run(RELEASE, &[entity.0.as_mut_ptr() as u64])?;
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Task {
    Follow,
    Enter(Ref, usize),
    Leave(Ref),
    Ride(Ref),
    Fight(Ref),
    RideFight(Ref, Ref),
    Wait,
}
struct Member {
    id: Ref,
    model: u64,
    task: Option<(Task, Instant)>,
}
#[derive(Default)]
struct Party {
    members: [Option<Member>; MAX],
    leader: Ref,
    target: Option<(Ref, Instant)>,
    manual_until: Option<Instant>,
    last_poll: Option<Instant>,
    last_scan: Option<Instant>,
    seen: BTreeMap<Ref, (bool, bool)>,
    primed: bool,
    last_error: Option<String>,
}
fn free_seat(available: &[bool], reserved: &[usize], preferred: Option<usize>) -> Option<usize> {
    let free = |&n: &usize| available.get(n) == Some(&true) && !reserved.contains(&n);
    preferred
        .filter(free)
        .or_else(|| (0..available.len()).find(free))
}
fn triggered(prev: Option<(bool, bool)>, now: (bool, bool), primed: bool, attacking: bool) -> bool {
    attacking || (primed && prev.is_some_and(|before| (now.0 && !before.0) || (now.1 && !before.1)))
}
fn open_slot(party: &Party) -> Result<usize, String> {
    party
        .members
        .iter()
        .position(Option::is_none)
        .ok_or_else(|| format!("同伴已滿（{MAX} 名），請先解散一人"))
}
pub(super) fn room() -> Result<(), String> {
    open_slot(&PARTY.lock().unwrap_or_else(|e| e.into_inner())).map(|_| ())
}

pub(super) unsafe fn adopt(game: &Game, ptr: usize) -> Result<String, String> {
    let s = Story(game);
    let id = game.script_ref(ptr)?;
    let me = s.player()?;
    if id == me || !s.valid(id)? || s.yes(PLAYER, &id)? {
        return Err("新 NPC 身分未確認".into());
    }
    let model = s.run(MODEL, &id)?[0];
    if model == 0 {
        return Err("新 NPC 模型未就緒".into());
    }
    let mut party = PARTY.lock().unwrap_or_else(|e| e.into_inner());
    let slot = open_slot(&party)?;
    if party.members.iter().flatten().any(|m| m.id == id) {
        return Err("此 NPC 已在隊伍中".into());
    }
    s.run(CLAIM, &[id[0], id[1], 1, 0])?;
    if let Err(e) = s.run(BLOCK, &[id[0], id[1], 1]) {
        let member = Member {
            id,
            model,
            task: None,
        };
        let _ = s.release(&member, me, false);
        return Err(e);
    }
    if party.members.iter().all(Option::is_none) {
        *party = Party::default();
        party.leader = me;
    }
    party.members[slot] = Some(Member {
        id,
        model,
        task: None,
    });
    SELECTED.store(slot, Relaxed);
    NEXT_FRAME.store(0, Relaxed);
    ACTIVE.store(true, Relaxed);
    Ok(format!("隊員 {} 已加入 · 生成器 → 同伴管理", slot + 1))
}
pub(super) unsafe fn act(game: &Game, cmd: Command, value: Value) -> Result<String, String> {
    let s = Story(game);
    let mut party = PARTY.lock().unwrap_or_else(|e| e.into_inner());
    let me = s.player()?;
    if cmd == Command::Select {
        let Value::Index(n) = value else {
            return Err("無效的隊員編號".into());
        };
        if n >= MAX {
            return Err("無效的隊員編號".into());
        }
        SELECTED.store(n, Relaxed);
        return Ok(format!(
            "隊員 {} · {}",
            n + 1,
            if party.members[n].is_some() {
                "在隊"
            } else {
                "空位"
            }
        ));
    }
    let allies: Vec<_> = party.members.iter().flatten().map(|m| m.id).collect();
    if allies.is_empty() {
        return Err("目前沒有同伴，請先按本頁第一列「生成同伴」".into());
    }
    if cmd == Command::Attack {
        let target = s.aimed()?;
        if s.protect(target, me, &allies)? {
            return Err("請瞄準一名隊伍以外的 NPC，再按攻擊指令".into());
        }
        log(&format!("companion explicit order, target {target:?}"));
        let now = Instant::now();
        party.manual_until = Some(now + Duration::from_secs(3));
        party.target = Some((target, now));
        party.last_poll = None;
        return Ok(format!("已向 {} 名隊員指定目標", allies.len()));
    }
    let all = matches!(cmd, Command::DismissAll | Command::DeleteAll);
    let delete = matches!(cmd, Command::DeleteAll | Command::Delete);
    let mut done = Vec::new();
    let mut errors = Vec::new();
    for (i, slot) in party.members.iter_mut().enumerate() {
        if !all && i != selected() {
            continue;
        }
        if let Some(m) = slot {
            match s.release(m, me, delete) {
                Ok(()) => {
                    *slot = None;
                    done.push((i + 1).to_string());
                }
                Err(e) => errors.push(format!("#{} {e}", i + 1)),
            }
        }
    }
    if party.members.iter().all(Option::is_none) {
        *party = Party::default();
        ACTIVE.store(false, Relaxed);
    }
    if !errors.is_empty() {
        return Err(format!(
            "已完成 [{}]；待重試 {}",
            done.join(", "),
            errors.join(", ")
        ));
    }
    if done.is_empty() {
        return Err(format!("隊員 {} 是空位", selected() + 1));
    }
    Ok(format!(
        "已{}隊員 {}",
        if delete { "移除" } else { "解散" },
        done.join(", ")
    ))
}

impl Party {
    fn detect(
        &mut self,
        s: &Story,
        me: Ref,
        allies: &[Ref],
    ) -> Result<Option<(Ref, bool)>, String> {
        let center =
            s.0.position_of(s.0.local_ped()?)
                .ok_or("無法取得玩家位置")?;
        let mut nearby: Vec<_> =
            s.0.pool_live(Engine::PedPool)?
                .into_iter()
                .filter_map(|p| {
                    let xyz = s.0.position_of(p)?;
                    let dist = (0..3).map(|i| (xyz[i] - center[i]).powi(2)).sum::<f32>();
                    (dist < 120.0 * 120.0).then_some((dist, p))
                })
                .collect();
        nearby.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut next = BTreeMap::new();
        let mut threat = None;
        let mut player_target = None;
        for (_, ptr) in nearby.into_iter().take(40) {
            let Ok(p) = s.0.script_ref(ptr) else { continue };
            if s.protect(p, me, allies)? {
                continue;
            }
            let hit = s.yes(DAMAGE, &[p[0], p[1], me[0], me[1], 1, 0])?;
            let hurt = s.yes(DAMAGE, &[me[0], me[1], p[0], p[1], 1, 0])?;
            // A missed shot or melee attack counts only during actual combat with the player.
            let attacking = s.yes(IN_COMBAT, &[p[0], p[1], me[0], me[1]])?
                && (s.yes(N::IS_PED_SHOOTING, &p)? || s.yes(MELEE, &p)?);
            let before = self.seen.get(&p).copied();
            if self.primed && hit && before.is_some_and(|(hit_before, _)| !hit_before) {
                player_target.get_or_insert((p, true));
            } else if triggered(before, (hit, hurt), self.primed, attacking) {
                threat.get_or_insert((p, false));
            }
            next.insert(p, (hit, hurt));
        }
        self.seen = next;
        self.primed = true;
        Ok(player_target.or(threat))
    }

    fn update(&mut self, s: &Story, now: Instant) -> Result<(), String> {
        let me = s.player()?;
        if self.leader != me {
            self.leader = me;
            self.target = None;
            self.seen.clear();
            self.primed = false;
            self.last_scan = None;
            for m in self.members.iter_mut().flatten() {
                m.task = None;
            }
        }
        for slot in &mut self.members {
            if let Some(m) = slot {
                if !s.owned(m, me)? {
                    *slot = None
                } else if s.yes(DEAD, &m.id)? {
                    s.release(m, me, false)?;
                    *slot = None;
                }
            }
        }
        let allies: Vec<_> = self.members.iter().flatten().map(|m| m.id).collect();
        if allies.is_empty() {
            ACTIVE.store(false, Relaxed);
            return Ok(());
        }
        if let Some((t, since)) = self.target
            && (s.protect(t, me, &allies)?
                || (now.duration_since(since) > Duration::from_secs(8)
                    && !allies
                        .iter()
                        .any(|p| s.yes(IN_COMBAT, &[p[0], p[1], t[0], t[1]]).unwrap_or(false))))
        {
            self.target = None;
        }
        if self
            .last_scan
            .is_none_or(|at| now.duration_since(at) >= SCAN)
        {
            self.last_scan = Some(now);
            if let Some((t, player_hit)) = self.detect(s, me, &allies)?
                && (self.target.is_none()
                    || (player_hit && self.manual_until.is_none_or(|until| now >= until)))
            {
                if self.target.is_none_or(|(old, _)| old != t) {
                    log(&format!(
                        "companion assist, player hit={player_hit}, target {t:?}"
                    ));
                }
                self.target = Some((t, now));
            }
        }
        let car = unsafe { s.0.travel_target() }?.vehicle.unwrap_or(ZERO);
        let mut available = Vec::new();
        let mut occupants = Vec::new();
        if car != ZERO {
            let n = (s.run(PASSENGERS, &car)?[0] as i32).clamp(0, 32);
            for i in 0..n {
                let args = [car[0], car[1], i as u64];
                let row = s.run(OCCUPANT, &args)?;
                occupants.push([row[0], row[1]]);
                available.push([row[0], row[1]] == ZERO && s.yes(SEAT_FREE, &args)?);
            }
        }
        let mut reserved = Vec::new();
        // Preserve a later member's in-progress seat even when an earlier slot becomes vacant.
        let claims: Vec<_> = self
            .members
            .iter()
            .flatten()
            .filter_map(|m| match m.task {
                Some((Task::Enter(v, n), at))
                    if v == car
                        && occupants.get(n) == Some(&ZERO)
                        && now.duration_since(at) < Duration::from_secs(6) =>
                {
                    Some((m.id, n))
                }
                _ => None,
            })
            .collect();
        let mut error = None;
        for (index, member) in self.members.iter_mut().enumerate() {
            let Some(m) = member else { continue };
            let result = (|| {
                let aboard = if car != ZERO && occupants.contains(&m.id) {
                    car
                } else {
                    s.vehicle(m.id)?
                };
                let desired = if aboard != ZERO && aboard != car {
                    Task::Leave(aboard)
                } else if car != ZERO && aboard == car {
                    self.target
                        .map_or(Task::Ride(car), |(t, _)| Task::RideFight(car, t))
                } else if let Some((t, _)) = self.target {
                    Task::Fight(t)
                } else if car != ZERO {
                    let mut used = reserved.clone();
                    used.extend(claims.iter().filter(|(p, _)| *p != m.id).map(|(_, n)| *n));
                    let pref = claims.iter().find(|(p, _)| *p == m.id).map(|(_, n)| *n);
                    if let Some(n) = pref
                        .filter(|n| !used.contains(n))
                        .or_else(|| free_seat(&available, &used, None))
                    {
                        reserved.push(n);
                        Task::Enter(car, n)
                    } else {
                        Task::Wait
                    }
                } else {
                    Task::Follow
                };
                m.apply(s, index, me, desired, now)
            })();
            if let Err(e) = result {
                error.get_or_insert(e);
            }
        }
        error.map_or(Ok(()), Err)
    }
}
impl Member {
    fn apply(
        &mut self,
        s: &Story,
        slot: usize,
        me: Ref,
        task: Task,
        now: Instant,
    ) -> Result<(), String> {
        if let Some((old, at)) = self.task
            && old == task
        {
            let retry = match task {
                Task::Enter(..) | Task::Leave(_) => 6,
                Task::Follow => 12,
                Task::Fight(_) | Task::RideFight(..) => 8,
                _ => return Ok(()),
            };
            if now.duration_since(at) < Duration::from_secs(retry) {
                return Ok(());
            }
        }
        let p = self.id;
        match task {
            Task::Follow => {
                let side = if slot % 2 == 0 { -1. } else { 1. };
                let offset = v3([side * 1.4, -1.8 - (slot / 2) as f32 * 1.3, 0.]);
                s.run(
                    FOLLOW,
                    &[
                        p[0],
                        p[1],
                        me[0],
                        me[1],
                        offset[0],
                        offset[1],
                        f(2.5),
                        u32::MAX as u64,
                        f(1.5),
                        1,
                        0,
                        0,
                        0,
                        0,
                    ],
                )?;
            }
            Task::Enter(v, n) => {
                let args = [v[0], v[1], n as u64];
                let same_attempt = self.task.is_some_and(|(old, _)| old == task);
                if same_attempt && s.yes(SEAT_FREE, &args)? && s.run(OCCUPANT, &args)?[..2] == ZERO
                {
                    // Same deferred update: recheck the vehicle, passenger seat, and ownership before seating.
                    if unsafe { s.0.travel_target() }?.vehicle != Some(v) || !s.owned(self, me)? {
                        return Ok(());
                    }
                    s.run(N::SET_PED_INTO_VEHICLE, &[p[0], p[1], v[0], v[1], n as u64])?;
                    if s.run(OCCUPANT, &args)?[..2] == p {
                        log(&format!(
                            "companion #{} confirmed passenger seat {n}",
                            slot + 1
                        ));
                        self.task = Some((Task::Ride(v), now));
                        return Ok(());
                    }
                }
                s.run(ENTER, &[p[0], p[1], v[0], v[1], 5000, n as u64, f(2.), 1])?;
            }
            Task::Leave(_) => {
                s.run(LEAVE, &[p[0], p[1], 0, 0])?;
            }
            Task::Fight(t) => {
                s.run(FIGHT, &[p[0], p[1], t[0], t[1], 0, 0, 0, 0])?;
            }
            Task::Wait => {
                s.run(CLEAR, &[p[0], p[1], 0, 0])?;
            }
            Task::RideFight(_, t) => {
                s.run(
                    RIDE_SHOOT,
                    &[p[0], p[1], t[0], t[1], f(std::f32::consts::PI)],
                )?;
            }
            Task::Ride(_) => {
                if matches!(self.task, Some((Task::RideFight(..), _))) {
                    s.run(CLEAR, &[p[0], p[1], 0, 0])?;
                }
            }
        }
        if self.task.is_none_or(|(old, _)| old != task) {
            log(&format!("companion #{} issued/status {task:?}", slot + 1));
        }
        self.task = Some((task, now));
        Ok(())
    }
}
pub(super) unsafe fn tick(game: &Game, frame: u64) {
    NEXT_FRAME.store(frame.saturating_add(2), Relaxed);
    let mut p = PARTY.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    if !ACTIVE.load(Relaxed) || p.last_poll.is_some_and(|t| now.duration_since(t) < POLL) {
        return;
    }
    p.last_poll = Some(now);
    match p.update(&Story(game), now) {
        Ok(()) => {
            p.last_error = None;
        }
        Err(e) => {
            if p.last_error.as_ref() != Some(&e) {
                log(&format!("companions: {e}"));
                knobs::notify(format!("同伴：{e}"), true);
                p.last_error = Some(e);
            }
        }
    }
}

const IS_SEATED: N = N {
    name: "IS_PED_IN_ANY_VEHICLE",
    hash: 0xE2DA35F466854298,
    slots: 5,
};
const IS_PED: N = N {
    name: "IS_ENTITY_A_PED",
    hash: 0xD225B15A307E896E,
    slots: 2,
};
const PLAYER: N = N {
    name: "IS_PED_A_PLAYER",
    hash: 0x73934974EDACB3CB,
    slots: 2,
};
const DEAD: N = N {
    name: "IS_ENTITY_DEAD",
    hash: 0x18AFB44582A4E077,
    slots: 2,
};
const GROUP: N = N {
    name: "GET_PED_GROUP_INDEX",
    hash: 0x4B18598A0E9D1ECC,
    slots: 2,
};
const GROUP_MEMBER: N = N {
    name: "IS_PED_GROUP_MEMBER",
    hash: 0xCB98EE6E644FE1C7,
    slots: 5,
};
const MODEL: N = N {
    name: "GET_ENTITY_MODEL",
    hash: 0x6DEF2C9A2589560C,
    slots: 2,
};
const DELETE: N = N {
    name: "DELETE_PED",
    hash: 0x066C9A3A33F10EBF,
    slots: 1,
};
const RELEASE: N = N {
    name: "SET_ENTITY_AS_NO_LONGER_NEEDED",
    hash: 0xE9D4698BB68E2D07,
    slots: 1,
};
const BLOCK: N = N {
    name: "SET_BLOCKING_OF_NON_TEMPORARY_EVENTS",
    hash: 0x9268240B607556B2,
    slots: 3,
};
const CLEAR: N = N {
    name: "CLEAR_PED_TASKS",
    hash: 0xE9500D321E10C3ED,
    slots: 4,
};
const CLAIM: N = N {
    name: "SET_ENTITY_AS_MISSION_ENTITY",
    hash: 0xF7D1A79123E63D77,
    slots: 4,
};
const DAMAGE: N = N {
    name: "HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY",
    hash: 0xEEBC537984918413,
    slots: 6,
};
const IN_COMBAT: N = N {
    name: "IS_PED_IN_COMBAT",
    hash: 0x9959D871B7A60E03,
    slots: 4,
};
const MELEE: N = N {
    name: "IS_PED_IN_MELEE_COMBAT",
    hash: 0xE152AEA6B1DF64D3,
    slots: 2,
};
const FOLLOW: N = N {
    name: "TASK_FOLLOW_TO_OFFSET_OF_ENTITY",
    hash: 0xCA847381CFB51BD1,
    slots: 14,
};
const ENTER: N = N {
    name: "TASK_ENTER_VEHICLE",
    hash: 0xB92F63573DF1AF55,
    slots: 8,
};
const LEAVE: N = N {
    name: "TASK_LEAVE_ANY_VEHICLE",
    hash: 0xC090DDB8AFB2AB20,
    slots: 4,
};
const FIGHT: N = N {
    name: "TASK_COMBAT_PED",
    hash: 0xF8453B7B0E991B7B,
    slots: 8,
};
const RIDE_SHOOT: N = N {
    name: "TASK_VEHICLE_SHOOT_AT_PED",
    hash: 0x778DEB27EF54EF84,
    slots: 5,
};
const PASSENGERS: N = N {
    name: "GET_VEHICLE_MAX_NUMBER_OF_PASSENGERS",
    hash: 0xEA19D1F9563AA0E3,
    slots: 2,
};
const SEAT_FREE: N = N {
    name: "IS_VEHICLE_SEAT_FREE",
    hash: 0x355B131B1FAD3E4E,
    slots: 3,
};
const OCCUPANT: N = N {
    name: "GET_PED_IN_VEHICLE_SEAT",
    hash: 0x8F49AC9944BF22DD,
    slots: 3,
};
const REQUIRED: &[N] = &[
    OCCUPANT,
    IS_SEATED,
    IS_PED,
    PLAYER,
    DEAD,
    GROUP,
    GROUP_MEMBER,
    MODEL,
    DELETE,
    RELEASE,
    BLOCK,
    CLEAR,
    CLAIM,
    DAMAGE,
    IN_COMBAT,
    MELEE,
    FOLLOW,
    ENTER,
    LEAVE,
    FIGHT,
    RIDE_SHOOT,
    PASSENGERS,
    SEAT_FREE,
    N::DOES_ENTITY_EXIST,
    N::GET_PLAYER_INDEX,
    N::GET_ENTITY_PLAYER_IS_FREE_AIMING_AT,
    N::SET_PED_INTO_VEHICLE,
    N::IS_PED_SHOOTING,
    N::GET_VEHICLE_PED_IS_USING,
];
pub(super) fn missing(g: &Game) -> Option<String> {
    REQUIRED
        .iter()
        .find(|n| g.natives.find(n.hash).is_none())
        .map(|n| format!("這個遊戲版本缺少 {}", n.name))
        .or_else(|| {
            g.engine
                .first_missing(&[Engine::PedPool, Engine::EntityMakeRef])
                .map(|site| format!("這個遊戲版本缺少 {site}"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn this_game_package_has_all_companion_actions() {
        use leonida_sites::{
            natives::{functions_of, scan},
            pe::{ImageInfo, SCN_MEM_EXECUTE, SectionInfo},
        };
        let Some(dir) = std::env::var_os("VICTORY_TRAINER_GAME_DIR") else {
            return;
        };
        let data =
            std::fs::read(std::path::Path::new(&dir).join("game_scarlett_master.exe")).unwrap();
        let info = ImageInfo::parse(&data).unwrap();
        let bytes = |s: &SectionInfo| {
            &data
                [s.file_offset as usize..(s.file_offset + s.file_size.min(s.virtual_size)) as usize]
        };
        let code: Vec<_> = info
            .sections
            .iter()
            .filter(|s| s.characteristics & SCN_MEM_EXECUTE != 0)
            .map(|s| (s.rva as usize, bytes(s)))
            .collect();
        let pdata = info
            .sections
            .iter()
            .find(|s| s.name == ".pdata")
            .map(bytes)
            .unwrap();
        let catalog = scan(&code, &functions_of(pdata));
        let missing: Vec<_> = REQUIRED
            .iter()
            .filter(|n| catalog.find(n.hash).is_none())
            .map(|n| n.name)
            .collect();
        assert!(missing.is_empty(), "missing in 06: {missing:?}");
        println!(
            "06 companion APIs: {} of {} found in the retail executable",
            REQUIRED.len(),
            REQUIRED.len()
        );
    }
    #[test]
    fn seats_are_distinct_and_only_free_passenger_indices_are_used() {
        assert_eq!(free_seat(&[false, true, true], &[], None), Some(1));
        assert_eq!(free_seat(&[false, true, true], &[1], Some(1)), Some(2));
        assert_eq!(free_seat(&[true, true], &[], Some(1)), Some(1));
        assert_eq!(free_seat(&[], &[], None), None);
        assert_eq!(free_seat(&[false], &[], None), None);
    }
    #[test]
    fn damage_is_an_edge_and_aim_by_itself_never_creates_one() {
        assert!(!triggered(None, (true, false), false, false));
        assert!(!triggered(None, (true, false), true, false));
        assert!(triggered(Some((false, false)), (true, false), true, false));
        assert!(triggered(Some((false, false)), (false, true), true, false));
        assert!(!triggered(Some((true, false)), (true, false), true, false));
        assert!(!triggered(
            Some((false, false)),
            (false, false),
            true,
            false
        ));
        assert!(triggered(None, (false, false), true, true));
    }
}
