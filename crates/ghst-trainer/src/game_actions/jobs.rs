//! Single-player GHST 06 utility vehicles. Selection follows the existing model
//! hold and SpawnWatch. Each update only operates on that exact new world entity.
use super::{
    Game, Request,
    b3000::{self, FIT, PRESET, SLOT},
    model_key,
    nat::N,
};
use crate::{log::line as log, place::SpawnWatch};
use leonida_menu::{
    fleet::{self, Mode, Row},
    knobs,
};
use leonida_sites::engine::Engine;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

type Spec = &'static Row;
type Handle = [u64; 2];
static PENDING: Mutex<Option<Job>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
const SETTLE: Duration = Duration::from_millis(550);

pub(super) fn lookup(id: &str) -> Option<Spec> {
    fleet::find(if id == b3000::ROW {
        "work.tools.digger.claw"
    } else {
        id
    })
}
pub(super) fn request(r: Spec) -> Request {
    let key = model_key(r.model);
    if r.mode == Mode::Base {
        Request::Spawn(key)
    } else {
        Request::SpawnVariant(key, r)
    }
}
pub(super) fn requested(r: &Request) -> Option<Spec> {
    match *r {
        Request::SpawnVariant(_, e) => Some(e),
        Request::SpawnHeld(_, e) => e,
        _ => None,
    }
}
pub(super) fn busy() -> bool {
    BUSY.load(Ordering::Acquire)
}
pub(super) fn ready(g: &Game, key: u64, r: Spec) -> Result<(), String> {
    if key != model_key(r.model) || lookup(r.id) != Some(r) {
        return Err("車型資料不符".into());
    }
    if r.mode == Mode::Base {
        return Ok(());
    }
    if r.mode == Mode::Claw {
        return b3000::ready(g, key);
    }
    if g.engine
        .first_missing(&[
            Engine::VehiclePool,
            Engine::VehiclePlaceOnGround,
            Engine::EntityMakeRef,
        ])
        .is_some()
    {
        return Err("無法辨識功能車".into());
    }
    let part = matches!(r.mode, Mode::Part(..));
    for n in [
        N::DOES_ENTITY_EXIST,
        SLOT,
        N::VEHICLE_PART_IN,
        if part { FIT } else { PRESET },
        if part { N::VEHICLE_PART_REMOVE } else { PRESET },
    ] {
        if g.natives.find(n.hash).is_none() {
            return Err(format!("缺少配件功能 {}", n.name));
        }
    }
    Ok(())
}
pub(super) fn ambiguous(
    r: Spec,
    w: &SpawnWatch,
    seen: &[(usize, [f32; 3], bool)],
    me: [f32; 3],
) -> bool {
    if r.mode == Mode::Claw {
        return b3000::ambiguous(w, seen, me);
    }
    w.key != model_key(r.model)
        || seen
            .iter()
            .filter(|p| w.pick(std::slice::from_ref(*p), me).is_some())
            .take(2)
            .count()
            > 1
}
pub(super) fn fail(r: Spec, why: &str) {
    if r.mode == Mode::Claw {
        return b3000::fail(why);
    }
    log(&format!("Fleet07 {}: stopped {why}", r.id));
    knobs::notify(format!("{}  {}", r.title, why), true);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Start,
    Check,
    Retry,
    Alternate,
    Restore,
}
struct Job {
    r: Spec,
    object: usize,
    handle: Handle,
    started: Instant,
    due: Instant,
    phase: Phase,
    old: Option<u32>,
}
pub(super) fn schedule(g: &Game, r: Spec, object: usize) {
    if r.mode == Mode::Claw {
        return b3000::schedule(g, object);
    }
    if r.mode == Mode::Base {
        return;
    }
    let handle = match g.script_ref(object) {
        Ok(v) if v != [0; 2] => v,
        _ => return fail(r, "找不到新車資料"),
    };
    let now = Instant::now();
    // Apply a service preset while a vehicle is new. Shop items wait for stock parts to load.
    let due = if matches!(r.mode, Mode::Preset(..)) {
        now
    } else {
        now + SETTLE
    };
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Job {
        r,
        object,
        handle,
        started: now,
        due,
        phase: Phase::Start,
        old: None,
    });
    BUSY.store(true, Ordering::Release);
}
fn known(n: u32) -> bool {
    !matches!(n, 0 | u32::MAX)
}
fn same_vehicle(j: &Job, present: bool, v: Handle, exists: bool) -> bool {
    present && v != [0; 2] && j.handle == v && exists
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Next {
    Verified,
    Fit,
    Wait,
    Alternative(u32),
    RollBack(u32),
    Stop,
}
fn next(phase: Phase, current: u32, want: u32, old: Option<u32>, alt: Option<u32>) -> Next {
    if current == want && known(want) {
        return Next::Verified;
    }
    match phase {
        Phase::Start => Next::Fit,
        Phase::Check => Next::Wait,
        Phase::Retry if alt.is_some() => Next::Alternative(alt.unwrap()),
        Phase::Retry | Phase::Alternate if !known(current) && old.is_some() => {
            Next::RollBack(old.unwrap())
        }
        _ => Next::Stop,
    }
}
fn message(j: &Job, txt: &str) {
    log(&format!("Fleet07 {}: {txt}", j.r.id));
    knobs::notify(format!("{}  {txt}", j.r.title), false);
}
/// Safety: only on the normal deferred game update. The object and script
/// reference must both continue to identify the original, newly placed vehicle.
unsafe fn step(g: &Game, j: &mut Job) -> Result<bool, String> {
    if j.started.elapsed() > Duration::from_secs(6) {
        return Err("換裝逾時".into());
    }
    let present = g
        .vehicles_of(model_key(j.r.model))?
        .iter()
        .any(|(p, _, live)| *live && *p == j.object);
    if !present {
        return Err("新車已離開".into());
    }
    let v = g.script_ref(j.object)?;
    // SAFETY: only operate on the exact model's live handle, with the mod API's declared arguments.
    unsafe {
        if v != j.handle
            || !same_vehicle(
                j,
                present,
                v,
                g.call(N::DOES_ENTITY_EXIST, &v)?[0] & 255 != 0,
            )
        {
            return Err("新車已變更".into());
        }
        let [a, b] = v;
        let slot =
            |item: u32| -> Result<u32, String> { Ok(g.call(SLOT, &[item.into()])?[0] as u32) };
        let read = |s: u32| -> Result<u32, String> {
            if !known(s) {
                return Ok(0);
            }
            Ok(g.call(N::VEHICLE_PART_IN, &[a, b, s.into()])?[0] as u32)
        };
        let fit = |part: u32| g.call(FIT, &[a, b, part.into(), 0]);
        let apply = |p: u32| g.call(PRESET, &[a, b, p.into()]);
        match j.r.mode {
            Mode::Base | Mode::Claw => return Err("車型資料不符".into()),
            Mode::Preset(p, proof) => {
                if j.phase == Phase::Start {
                    apply(p)?;
                    log(&format!("Fleet07 {}: requested preset {p:08X}", j.r.id));
                    j.phase = Phase::Check;
                } else {
                    for &item in proof {
                        if read(slot(item)?)? == item {
                            log(&format!(
                                "Fleet07 {}: found equipment {item:08X} after {p:08X}",
                                j.r.id
                            ));
                            message(j, "已讀到勤務配件，請試車");
                            return Ok(true);
                        }
                    }
                    if j.phase == Phase::Check && !proof.is_empty() {
                        j.phase = Phase::Retry
                    } else {
                        message(j, "已送出版本要求，請確認車身與裝備");
                        return Ok(true);
                    }
                }
            }
            Mode::Part(item, fallback) => {
                let s = slot(item)?;
                if !known(s) {
                    return Err("查不到配件欄位".into());
                }
                let current = read(s)?;
                let action = next(
                    j.phase,
                    current,
                    item,
                    j.old,
                    fallback.filter(|_| g.natives.find(PRESET.hash).is_some()),
                );
                log(&format!(
                    "Fleet07 {}: {:?} slot={s:08X} want={item:08X} current={current:08X} -> {action:?}",
                    j.r.id, j.phase
                ));
                match action {
                    Next::Verified => {
                        message(j, "配件已確認，請上車測試");
                        return Ok(true);
                    }
                    Next::Fit => {
                        if known(current) {
                            if slot(current)? != s {
                                return Err("原配件欄位不符，保留原車".into());
                            }
                            g.call(N::VEHICLE_PART_REMOVE, &[a, b, current.into()])?;
                            j.old = Some(current);
                        }
                        if let Err(why) = fit(item) {
                            if let Some(old) = j.old {
                                let _ = fit(old);
                            }
                            return Err(why);
                        }
                        j.phase = Phase::Check;
                    }
                    Next::Wait => j.phase = Phase::Retry,
                    Next::Alternative(p) => {
                        // Only Packer's own second factory option. No other vehicle receives it.
                        apply(p)?;
                        j.phase = Phase::Alternate;
                    }
                    Next::RollBack(old) => {
                        fit(old)?;
                        j.phase = Phase::Restore
                    }
                    Next::Stop => {
                        return Err(if Some(current) == j.old && known(current) {
                            "換裝未成功，原配件仍在"
                        } else {
                            "未讀到指定配件，請查看紀錄"
                        }
                        .into());
                    }
                }
            }
        }
    }
    j.due = Instant::now() + SETTLE;
    Ok(false)
}
/// Safety: called by the same game update thread as the existing spawn workflow.
pub(super) unsafe fn tick(g: &Game) {
    let mut j = {
        let mut q = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        if q.as_ref().is_some_and(|j| Instant::now() < j.due) {
            return;
        }
        let Some(j) = q.take() else { return };
        j
    };
    // SAFETY: deferred game thread, validated again on each tick.
    match unsafe { step(g, &mut j) } {
        Ok(false) => {
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(j);
            return;
        }
        Ok(true) => {}
        Err(e) => fail(j.r, &e),
    }
    BUSY.store(false, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn fleet07_every_menu_row_and_held_request() {
        let mut ids = BTreeSet::new();
        let mut models = BTreeSet::new();
        let mut counts = [0; 4];
        for &(group, _, rows) in fleet::GROUPS {
            assert!(group.starts_with("hdr.fleet."));
            for r in rows {
                assert!(ids.insert(r.id));
                assert!(
                    leonida_menu::catalog::VEHICLES
                        .iter()
                        .any(|s| s.1 == r.model)
                );
                assert!(!matches!(r.model, "bus2_dmg" | "bus2_frag"));
                models.insert(r.model);
                assert_eq!(lookup(r.id), Some(r));
                assert!(super::super::ours(r.id));
                let key = model_key(r.model);
                let req = request(r);
                let spec = requested(&req);
                assert_eq!(requested(&Request::SpawnHeld(key, spec)), spec);
                if r.mode == Mode::Base {
                    assert_eq!(req, Request::Spawn(key));
                    assert!(spec.is_none())
                } else {
                    assert_eq!(req, Request::SpawnVariant(key, r));
                    assert_eq!(spec, Some(r))
                }
                match r.mode {
                    Mode::Base => counts[0] += 1,
                    Mode::Claw => {
                        assert_eq!(key, b3000::KEY);
                        counts[1] += 1;
                    }
                    Mode::Part(item, alt) => {
                        counts[2] += 1;
                        assert!(known(item));
                        if let Some(p) = alt {
                            assert_eq!((r.model, p), ("packer", 0xDC734F41))
                        }
                    }
                    Mode::Preset(p, _) => {
                        counts[3] += 1;
                        assert!(known(p));
                        assert!(![0x691E2C3B, 0x526BC3A0, 0x6459677B].contains(&p));
                    }
                }
            }
        }
        assert_eq!(ids.len(), 232);
        assert_eq!(models.len(), 135);
        assert_eq!(counts, [21, 1, 184, 26]);
        assert_eq!(lookup(b3000::ROW), lookup("work.tools.digger.claw"));
        assert_eq!(lookup("work.tools.digger.claw").unwrap().mode, Mode::Claw);
        assert!(lookup("work.tools.digger.unknown").is_none());
        assert!(lookup("work.police.bus2_frag").is_none());
    }
    #[test]
    fn fleet07_target_check() {
        let r = lookup("work.tools.packer.plough").unwrap();
        let mut w = SpawnWatch {
            key: model_key("packer"),
            before: vec![11],
            since: 0,
            water: None,
        };
        let p = [0.; 3];
        let mut seen = vec![
            (11, p, true),
            (16, p, false),
            (17, p, true),
            (18, [99., 0., 0.], true),
        ];
        assert!(!ambiguous(r, &w, &seen, p));
        assert_eq!(w.pick(&seen, p), Some(17));
        seen.push((19, p, true));
        assert!(ambiguous(r, &w, &seen, p));
        seen.pop();
        w.key = model_key("crane");
        assert!(ambiguous(r, &w, &seen, p));
        let now = Instant::now();
        let j = Job {
            r,
            object: 17,
            handle: [8, 2],
            started: now,
            due: now,
            phase: Phase::Start,
            old: None,
        };
        assert!(same_vehicle(&j, true, [8, 2], true));
        assert!(!same_vehicle(&j, true, [8, 2], false));
        assert!(!same_vehicle(&j, false, [8, 2], true));
        assert!(!same_vehicle(&j, true, [8, 3], true));
    }
    #[test]
    fn fleet07_require_readback_and_recover() {
        let old = Some(23);
        let alt = Some(61);
        for p in [
            Phase::Start,
            Phase::Check,
            Phase::Retry,
            Phase::Alternate,
            Phase::Restore,
        ] {
            assert_eq!(next(p, 14, 14, old, alt), Next::Verified);
            assert_ne!(next(p, 0, 14, old, alt), Next::Verified);
            assert_ne!(next(p, 23, 14, old, alt), Next::Verified);
        }
        assert_eq!(next(Phase::Start, 23, 14, None, None), Next::Fit);
        assert_eq!(next(Phase::Check, 0, 14, old, alt), Next::Wait);
        assert_eq!(next(Phase::Retry, 0, 14, old, alt), Next::Alternative(61));
        assert_eq!(next(Phase::Alternate, 0, 14, old, alt), Next::RollBack(23));
        assert_eq!(next(Phase::Retry, 0, 14, old, None), Next::RollBack(23));
        assert_eq!(next(Phase::Retry, 117, 14, old, None), Next::Stop);
        assert_eq!(next(Phase::Restore, 0, 14, old, alt), Next::Stop);
    }
}
