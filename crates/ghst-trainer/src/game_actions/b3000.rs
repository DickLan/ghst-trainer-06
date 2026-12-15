//! Offline single-player only. One attachment request belongs to one newly spawned digger.
//! Build 1.0.2.1. IDs cross-checked with Kerosene ba9169ab, data/vehicle_parts.txt
//! and data/vehicle_model_parts.txt. The name claw_mod is inferred by JOAAT.
//! Slot and part call shapes: https://kerosene.gg/research/vehicles/mod-shop-and-parts/
use super::{Game, nat::N};
use crate::{log::line as log, place::SpawnWatch};
use leonida_menu::knobs;
use leonida_sites::engine::Engine;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

pub(super) const ROW: &str = "variant.digger_claw";
pub(super) const KEY: u64 = 0xc5d7_b9cd_1ca9_d5de;
const CLAW: u32 = 0xfe6f_531e;
const BUCKET: u32 = 0x8f02_707c;
const EMPTY_HEAD: u32 = 0xe6e7_0a49;
// All 18 records belong to digger_base_spec only. No entries for other models.
const PRESETS: [u32; 18] = [
    0x6F1DE472, 0x73232994, 0x8D56E538, 0x5C1902BD, 0x38D2BC31, 0xD7087B83, 0x48DDDAD8, 0x8533E2D1,
    0x0E66DA19, 0x383C5F5B, 0xD5DD5A1F, 0xDA9CD964, 0x99641243, 0xB4C64907, 0xC6F3784C, 0x5243C7BB,
    0x838E2A4F, 0x1B1D7A70,
];
pub(super) const SLOT: N = N {
    name: "B3000 item slot",
    hash: 0xAC7E_989C_A030_3B7A,
    slots: 1,
};
// The part fitter takes an explicit fourth (false) argument on this game build.
pub(super) const FIT: N = N {
    name: "B3000 fit",
    hash: N::VEHICLE_PART_ADD.hash,
    slots: 4,
};
pub(super) const PRESET: N = N {
    name: "B3000 preset",
    hash: 0x6641_A3E9_5C5A_9BCF,
    slots: 3,
};
const WAIT: Duration = Duration::from_millis(520);
type Vehicle = [u64; 2];
static JOB: Mutex<Option<Job>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
pub(super) fn busy() -> bool {
    BUSY.load(Ordering::Acquire)
}

pub(super) fn ready(g: &Game, key: u64) -> Result<(), String> {
    if key != KEY {
        return Err("B3000 車型不符".into());
    }
    if g.engine
        .first_missing(&[
            Engine::VehiclePool,
            Engine::VehiclePlaceOnGround,
            Engine::EntityMakeRef,
        ])
        .is_some()
    {
        return Err("無法辨識 B3000 新車".into());
    }
    for n in [
        SLOT,
        FIT,
        N::VEHICLE_PART_IN,
        N::VEHICLE_PART_REMOVE,
        N::DOES_ENTITY_EXIST,
    ] {
        if g.natives.find(n.hash).is_none() {
            return Err(format!("B3000 缺少配件功能 {}", n.name));
        }
    }
    Ok(())
}

pub(super) fn ambiguous(w: &SpawnWatch, seen: &[(usize, [f32; 3], bool)], me: [f32; 3]) -> bool {
    w.key != KEY
        || seen
            .iter()
            .filter(|entry| w.pick(std::slice::from_ref(*entry), me).is_some())
            .take(2)
            .count()
            > 1
}
pub(super) fn fail(why: &str) {
    log(&format!("B3000/claw v1: stopped: {why}"));
    knobs::notify(format!("B3000 夾爪未確認  {why}"), true);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Initial,
    Fitted,
    Factory(usize),
    Restore(u32),
}
struct Job {
    object: usize,
    v: Vehicle,
    started: Instant,
    due: Instant,
    phase: Phase,
    original: Option<u32>,
}
pub(super) fn schedule(g: &Game, object: usize) {
    match g.script_ref(object) {
        Ok(v) if v != [0, 0] => {
            let now = Instant::now();
            *JOB.lock().unwrap_or_else(|e| e.into_inner()) = Some(Job {
                object,
                v,
                started: now,
                due: now + WAIT,
                phase: Phase::Initial,
                original: None,
            });
            BUSY.store(true, Ordering::Release);
            log("B3000/claw v1: new digger identified, waiting for factory parts");
        }
        _ => fail("找不到新車資料"),
    }
}

#[derive(Debug, Clone, Copy)]
struct Heads {
    slot: u32,
    item: u32,
    bucket_slot: u32,
    bucket_item: u32,
}
impl Heads {
    fn valid(&self) -> bool {
        ![0, u32::MAX].contains(&self.slot)
    }
    fn bucket_on(&self) -> bool {
        self.bucket_item == BUCKET || self.item == BUCKET
    }
    fn confirmed(&self) -> bool {
        self.valid() && self.item == CLAW && !self.bucket_on()
    }
    fn removable(&self) -> Option<u32> {
        if self.bucket_on() {
            Some(BUCKET)
        } else if self.item == EMPTY_HEAD {
            Some(EMPTY_HEAD)
        } else {
            None
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Done,
    Fit,
    Try(usize),
    Restore(u32),
    Stop,
}
fn decision(phase: Phase, h: Heads, can_preset: bool, old: Option<u32>) -> Step {
    if !h.valid() {
        return Step::Stop;
    }
    if h.confirmed() {
        return Step::Done;
    }
    if let Phase::Restore(_) = phase {
        return Step::Stop;
    }
    if phase == Phase::Initial && matches!(h.item, 0 | BUCKET | EMPTY_HEAD | CLAW | u32::MAX) {
        return Step::Fit;
    }
    let i = if let Phase::Factory(prev) = phase {
        prev + 1
    } else {
        0
    };
    if can_preset && i < PRESETS.len() {
        return Step::Try(i);
    }
    if let Some(was @ (BUCKET | EMPTY_HEAD)) = old
        && matches!(h.item, 0 | u32::MAX)
        && !h.bucket_on()
    {
        return Step::Restore(was);
    }
    Step::Stop
}

// Do not target the closest vehicle or the vehicle the player happens to enter.
// Revalidate the exact same world object, model and script reference on every deferred step.
fn same_vehicle(job: &Job, in_pool: bool, current: Vehicle, exists: bool) -> bool {
    in_pool && job.v != [0, 0] && current == job.v && exists
}

/// Safety: game update thread only. Calls use the validated two-cell vehicle reference.
unsafe fn step(g: &Game, j: &mut Job) -> Result<bool, String> {
    if j.started.elapsed() > Duration::from_secs(16) {
        return Err("換頭逾時".into());
    }
    let found = g
        .vehicles_of(KEY)?
        .iter()
        .any(|(p, _, world)| *world && *p == j.object);
    if !found {
        return Err("新車已離開".into());
    }
    let v = g.script_ref(j.object)?;
    let [a, b] = v;
    // SAFETY: the game has just identified a live digger. Only its reference is used below.
    unsafe {
        if !same_vehicle(j, found, v, g.call(N::DOES_ENTITY_EXIST, &v)?[0] & 255 != 0) {
            return Err("新車已變更".into());
        }
        let find =
            |part: u32| -> Result<u32, String> { Ok(g.call(SLOT, &[part.into()])?[0] as u32) };
        let get = |slot: u32| -> Result<u32, String> {
            if matches!(slot, 0 | u32::MAX) {
                return Ok(0);
            }
            Ok(g.call(N::VEHICLE_PART_IN, &[a, b, slot.into()])?[0] as u32)
        };
        let slot = find(CLAW)?;
        let bucket_slot = find(BUCKET)?;
        let item = get(slot)?;
        let bucket_item = if bucket_slot == slot {
            item
        } else {
            get(bucket_slot)?
        };
        let h = Heads {
            slot,
            item,
            bucket_slot,
            bucket_item,
        };
        let action = decision(
            j.phase,
            h,
            g.natives.find(PRESET.hash).is_some(),
            j.original,
        );
        log(&format!(
            "B3000/claw v1: {:?} claw_slot={:08X} current={:08X} bucket_slot={:08X} bucket_current={:08X} -> {action:?}",
            j.phase, h.slot, h.item, h.bucket_slot, h.bucket_item
        ));
        let fit = |part: u32| g.call(FIT, &[a, b, part.into(), 0]);
        match action {
            Step::Done => {
                log(&format!(
                    "B3000/claw v1: verified FE6F531E in slot {slot:08X} after {:?}",
                    j.phase
                ));
                knobs::notify("B3000 已讀到夾爪配件，請上車測試", false);
                return Ok(true);
            }
            Step::Fit => {
                j.original = h.removable();
                if let Some(old) = j.original {
                    g.call(N::VEHICLE_PART_REMOVE, &[a, b, old.into()])?;
                }
                if item != CLAW {
                    if let Err(e) = fit(CLAW) {
                        if let Some(old) = j.original {
                            let _ = fit(old);
                        }
                        return Err(e);
                    }
                }
                j.phase = Phase::Fitted;
            }
            Step::Try(i) => {
                // Only the new vehicle's own factory configurations. Never in a blocking loop.
                if i == 0 {
                    knobs::notify("B3000 正在比對原廠夾爪，請稍候", false);
                }
                let preset = PRESETS[i];
                log(&format!(
                    "B3000/claw v1: factory {}/{} {preset:08X}",
                    i + 1,
                    PRESETS.len()
                ));
                g.call(PRESET, &[a, b, preset.into()])?;
                j.phase = Phase::Factory(i);
            }
            Step::Restore(old) => {
                fit(old)?;
                j.phase = Phase::Restore(old);
            }
            Step::Stop => {
                return Err(if !h.valid() {
                    "查不到夾爪配件欄位"
                } else {
                    "配件讀回不符，請查看紀錄"
                }
                .into());
            }
        }
    }
    j.due = Instant::now() + WAIT;
    Ok(false)
}

/// Safety: only from Game's deferred update. No sleeping or polling on the menu thread.
pub(super) unsafe fn tick(g: &Game) {
    let mut j = {
        let mut work = JOB.lock().unwrap_or_else(|e| e.into_inner());
        if work.as_ref().is_some_and(|j| Instant::now() < j.due) {
            return;
        }
        let Some(job) = work.take() else { return };
        job
    };
    // SAFETY: forwarded from the deferred update.
    match unsafe { step(g, &mut j) } {
        Ok(false) => {
            *JOB.lock().unwrap_or_else(|e| e.into_inner()) = Some(j);
            return;
        }
        Ok(true) => {}
        Err(e) => fail(&e),
    }
    BUSY.store(false, Ordering::Release)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn head(i: u32) -> Heads {
        Heads {
            slot: 7,
            item: i,
            bucket_slot: 7,
            bucket_item: i,
        }
    }
    #[test]
    fn b3000_names_and_menu_route() {
        assert!(super::super::ours(ROW));
        assert_eq!(super::super::model_key("digger"), KEY);
        for (part, id) in [
            ("claw_mod", CLAW),
            ("bucket_mod", BUCKET),
            ("nobucket_mod", EMPTY_HEAD),
        ] {
            assert_eq!(super::super::joaat(part), id)
        }
        assert_eq!(
            PRESETS
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            18
        );
        assert_eq!(FIT.slots, 4);
    }
    #[test]
    fn b3000_exact_vehicle_only() {
        let w = SpawnWatch {
            key: KEY,
            before: vec![11],
            since: 5,
            water: None,
        };
        let p = [0.; 3];
        let mut s = vec![
            (11, p, true),
            (23, [3., 0., 0.], true),
            (35, p, false),
            (40, [80., 0., 0.], true),
        ];
        assert_eq!(w.pick(&s, p), Some(23));
        assert!(!ambiguous(&w, &s, p));
        s.push((24, p, true));
        assert!(ambiguous(&w, &s, p));
        let now = Instant::now();
        let j = Job {
            object: 23,
            v: [9, 11],
            started: now,
            due: now,
            phase: Phase::Initial,
            original: None,
        };
        assert!(same_vehicle(&j, true, [9, 11], true));
        assert!(!same_vehicle(&j, false, [9, 11], true));
        assert!(!same_vehicle(&j, true, [9, 12], true));
        assert!(!same_vehicle(&j, true, [9, 11], false));
    }
    #[test]
    fn b3000_claw_requires_slot_readback() {
        assert_eq!(head(BUCKET).removable(), Some(BUCKET));
        assert_eq!(head(EMPTY_HEAD).removable(), Some(EMPTY_HEAD));
        assert_eq!(head(0).removable(), None);
        for x in [0, BUCKET, EMPTY_HEAD] {
            assert_eq!(decision(Phase::Initial, head(x), true, None), Step::Fit);
            assert_eq!(decision(Phase::Fitted, head(x), true, None), Step::Try(0));
        }
        let conflict = Heads {
            bucket_item: BUCKET,
            bucket_slot: 8,
            ..head(CLAW)
        };
        assert!(!conflict.confirmed());
        assert_eq!(decision(Phase::Initial, conflict, true, None), Step::Fit);
        assert_eq!(decision(Phase::Initial, head(CLAW), true, None), Step::Done);
        assert_eq!(decision(Phase::Fitted, head(CLAW), false, None), Step::Done);
        assert_eq!(
            decision(
                Phase::Fitted,
                Heads {
                    slot: 0,
                    ..head(CLAW)
                },
                true,
                None
            ),
            Step::Stop
        );
        assert_eq!(
            decision(Phase::Fitted, head(0), false, Some(BUCKET)),
            Step::Restore(BUCKET)
        );
        assert_eq!(
            decision(Phase::Restore(BUCKET), head(BUCKET), true, Some(BUCKET)),
            Step::Stop
        );
        for i in 0..18 {
            assert_eq!(
                decision(Phase::Factory(i), head(CLAW), true, None),
                Step::Done
            );
            assert_eq!(
                decision(Phase::Factory(i), head(BUCKET), true, None),
                if i == 17 {
                    Step::Stop
                } else {
                    Step::Try(i + 1)
                }
            );
        }
    }
}
