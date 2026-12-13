//! Single-player travel. Keep script references, never a vehicle pointer across frames.
//! Only the occupied vehicle moves. Its seat attachment carries the rider.
use super::{Game, Site, character_swap, ground, nat::N};
use crate::{log::line as log, mem};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

type Ref = [u64; 2];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub ped: Ref,
    pub vehicle: Option<Ref>,
}

impl Target {
    pub fn mover(self) -> Ref {
        self.vehicle.unwrap_or(self.ped)
    }
    pub fn name(self) -> &'static str {
        if self.vehicle.is_some() {
            "vehicle + rider"
        } else {
            "on foot"
        }
    }
    fn valid(self) -> bool {
        self.ped != [0, 0] && self.vehicle.is_none_or(|v| v != [0, 0] && v != self.ped)
    }
}

const UNSETTLED: &str = "乘車狀態尚未確認，已暫停移動，請等坐穩後再試";

// 'using' alone can refer to a vehicle during entry or exit. A seat check wins
// over a stale candidate. A failed query must never mean "just move the ped".
fn resolve(
    ped: Ref,
    seated: Option<bool>,
    using: Result<Option<Ref>, String>,
    has_vehicle: bool,
    seat: impl FnOnce() -> Option<Ref>,
    engine: impl FnOnce() -> Option<Ref>,
) -> Result<Target, String> {
    if ped == [0, 0] {
        return Err("找不到目前角色".into());
    }
    let candidate = using
        .as_ref()
        .ok()
        .copied()
        .flatten()
        .filter(|v| *v != ped && *v != [0, 0]);
    let vehicle = if let Some(v) = seat() {
        Some(v)
    } else if seated == Some(true) && candidate.is_some() {
        candidate
    } else if has_vehicle && seated == Some(false) {
        return Err(UNSETTLED.into());
    } else if seated == Some(true) || has_vehicle {
        Some(engine().ok_or(UNSETTLED)?)
    } else if matches!(using, Ok(None)) || (seated == Some(false) && using.is_err()) {
        None
    } else {
        return Err(UNSETTLED.into());
    };
    let t = Target { ped, vehicle };
    t.valid().then_some(t).ok_or_else(|| UNSETTLED.into())
}

impl Game {
    /// # Safety
    /// Called only by the game's deferred update, like Game::call.
    pub(super) unsafe fn travel_target(&self) -> Result<Target, String> {
        // SAFETY: existing title queries, with the same layouts used by
        // character swap, the vehicle controls and the road waypoint action.
        unsafe {
            let ped = self.ped_h()?;
            let seated = self
                .native(
                    character_swap::IS_PED_IN_ANY_VEHICLE,
                    &[ped[0], ped[1], 0, 0, 0],
                )
                .ok()
                .map(|r| r[0] & 0xff != 0);
            let using = self
                .call(N::GET_VEHICLE_PED_IS_USING, &[ped[0], ped[1], 0])
                .map(|r| [r[0], r[1]])
                .map(|v| (v != [0, 0]).then_some(v));
            // This optional context is only a veto against a false on-foot
            // fallback. It is never dereferenced as an entity.
            let occupied = self
                .at(Site::PlayerVehicle)
                .and_then(mem::read_u64)
                .is_some_and(|v| v != 0);
            let target = resolve(
                ped,
                seated,
                using,
                occupied,
                || self.my_vehicle().ok(),
                || {
                    self.my_vehicle_ptr()
                        .ok()
                        .and_then(|p| self.script_ref(p).ok())
                },
            )?;
            if let Some(v) = target.vehicle
                && !self.travel_exists(v)?
            {
                return Err(UNSETTLED.into());
            }
            Ok(target)
        }
    }

    unsafe fn travel_exists(&self, e: Ref) -> Result<bool, String> {
        if e == [0, 0] {
            return Ok(false);
        }
        // SAFETY: a two-slot reference, including one retained for cleanup.
        Ok(unsafe { self.call(N::DOES_ENTITY_EXIST, &e) }?[0] & 0xff != 0)
    }

    /// # Safety
    /// The target was resolved in the current deferred update.
    pub(super) unsafe fn stop_ride(&self, t: Target) -> Result<(), String> {
        if let Some([a, b]) = t.vehicle {
            // SAFETY: two reference slots and a packed zero velocity vector.
            unsafe { self.call(N::SET_ENTITY_VELOCITY, &[a, b, 0, 0]) }?;
        }
        Ok(())
    }

    /// A completed direct jump supersedes any old pending waypoint landing.
    /// # Safety
    /// The target was resolved in the current deferred update.
    pub(super) unsafe fn travel_jump(&self, t: Target, at: [f32; 3]) -> Result<(), String> {
        // SAFETY: use the seated vehicle as the single transform owner.
        unsafe {
            self.stop_ride(t)?;
            self.put(t.mover(), at)?;
        }
        ground::cancel_landing();
        log(&format!("06 travel: direct jump, {}", t.name()));
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Effect {
    Freeze(Ref, bool),
    Collision(Ref, bool),
}

impl Effect {
    fn entity(self) -> Ref {
        match self {
            Self::Freeze(e, _) | Self::Collision(e, _) => e,
        }
    }
}

// Undo the exact handles we affected, even if the actor has exited or changed
// seats. Try all undo operations after an error. Keep ownership until success.
#[derive(Default)]
struct Ghost {
    applied: Option<Target>,
}

impl Ghost {
    fn sync(
        &mut self,
        next: Option<Target>,
        ped_frozen: bool,
        mut apply: impl FnMut(Effect, bool) -> Result<(), String>,
    ) -> Result<(), String> {
        use Effect::*;
        if self.applied != next
            && let Some(old) = self.applied
        {
            let mut error = None;
            let mut restore = |effect| {
                if let Err(why) = apply(effect, true) {
                    error.get_or_insert(why);
                }
            };
            if let Some(v) = old.vehicle {
                restore(Collision(v, true));
                restore(Freeze(v, false));
            }
            restore(Collision(old.ped, true));
            if old.vehicle.is_none() && !ped_frozen {
                restore(Freeze(old.ped, false));
            }
            if let Some(why) = error {
                return Err(why);
            }
            self.applied = None;
        }
        if let Some(t) = next {
            // Record before the first change so even a partial application
            // remains undoable. Never freeze or relocate a seated ped alone.
            self.applied = Some(t);
            apply(Freeze(t.mover(), true), false)?;
            apply(Collision(t.mover(), false), false)?;
            if t.vehicle.is_some() {
                apply(Collision(t.ped, false), false)?;
            }
        }
        Ok(())
    }
}
static GHOST: Mutex<Ghost> = Mutex::new(Ghost { applied: None });
static RETRY: AtomicBool = AtomicBool::new(false);
pub(super) fn retry() -> bool {
    RETRY.load(Ordering::Relaxed)
}

impl Game {
    /// # Safety
    /// Only run in the game's deferred update. No raw entity pointer is saved.
    pub(super) unsafe fn sync_ghost(
        &self,
        next: Option<Target>,
        ped_frozen: bool,
    ) -> Result<(), String> {
        let mut state = GHOST.lock().unwrap_or_else(|e| e.into_inner());
        let old = state.applied;
        let result = state.sync(next, ped_frozen, |op, undo| {
            // SAFETY: fresh reference or existence-checked retained one.
            unsafe {
                if undo && !self.travel_exists(op.entity())? {
                    return Ok(());
                }
                match op {
                    Effect::Freeze([a, b], on) => {
                        self.call(N::FREEZE_ENTITY_POSITION, &[a, b, on as u64])?
                    }
                    Effect::Collision([a, b], on) => {
                        self.call(N::SET_ENTITY_COLLISION, &[a, b, on as u64, on as u64, 0])?
                    }
                };
            }
            Ok(())
        });
        RETRY.store(
            result.is_err() && state.applied.is_some(),
            Ordering::Relaxed,
        );
        if old != state.applied {
            log(&format!(
                "06 noclip: {} -> {}",
                old.map_or("off", Target::name),
                state.applied.map_or("off", Target::name)
            ));
        }
        result
    }
}

/// GET_GAMEPLAY_CAM_ROT(2) returns radians on build 1.0.2.1. Only explicit vertical input changes Z.
pub(super) fn step(
    p: [f32; 3],
    yaw_rad: f32,
    dt: f32,
    forward: f32,
    side: f32,
    up: f32,
    fast: bool,
) -> Option<[f32; 3]> {
    if !dt.is_finite() || dt <= 0. || (forward == 0. && side == 0. && up == 0.) {
        return None;
    }
    let speed = dt.min(0.2) * if fast { 60.0 } else { 15.0 };
    let mut to = p;
    if forward != 0. || side != 0. {
        let (sin, cos) = yaw_rad.sin_cos();
        let stride = speed / forward.hypot(side).max(1.);
        to[0] += (-sin * forward + cos * side) * stride;
        to[1] += (cos * forward + sin * side) * stride;
    }
    to[2] += up * speed;
    (to != p && to.iter().all(|v| v.is_finite())).then_some(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Effect::*;
    const P: Ref = [11, 21];
    const A: Ref = [12, 22];
    const B: Ref = [13, 23];
    const FOOT: Target = Target {
        ped: P,
        vehicle: None,
    };
    const CAR: Target = Target {
        ped: P,
        vehicle: Some(A),
    };
    const BIKE: Target = Target {
        ped: P,
        vehicle: Some(B),
    };
    #[test]
    fn ride_world_target_driver_passenger_and_foot() {
        assert_eq!(
            resolve(P, Some(false), Ok(None), false, || None, || None).unwrap(),
            FOOT
        );
        assert_eq!(
            resolve(P, Some(true), Ok(Some(A)), true, || None, || panic!())
                .unwrap()
                .mover(),
            A
        );
        assert_eq!(
            resolve(P, Some(true), Err("late".into()), true, || Some(A), || None).unwrap(),
            CAR
        );
        assert_eq!(
            resolve(P, None, Ok(Some(A)), true, || Some(B), || None).unwrap(),
            BIKE
        );
        assert_eq!(
            resolve(P, Some(true), Ok(None), true, || None, || Some(A)).unwrap(),
            CAR
        );
        assert_eq!(
            resolve(P, Some(false), Ok(None), false, || None, || None)
                .unwrap()
                .mover(),
            P
        );
    }
    #[test]
    fn ride_seat_change_beats_a_stale_using_handle() {
        assert_eq!(
            resolve(P, Some(true), Ok(Some(A)), true, || Some(B), || None).unwrap(),
            BIKE
        );
        assert!(resolve(P, Some(false), Ok(None), true, || None, || Some(A)).is_err());
    }
    #[test]
    fn ride_uncertain_or_stale_never_separates_pair() {
        assert!(resolve(P, Some(true), Ok(None), false, || None, || None).is_err());
        assert!(resolve(P, None, Err("missing".into()), false, || None, || None).is_err());
        assert!(resolve(P, None, Ok(None), true, || None, || None).is_err());
        assert!(resolve(P, Some(false), Ok(Some(A)), false, || None, || None).is_err());
        assert!(resolve(P, Some(true), Ok(Some(P)), false, || None, || None).is_err());
        assert!(resolve(P, None, Ok(Some(A)), true, || Some([0, 0]), || None).is_err());
    }
    fn actions(s: &mut Ghost, t: Option<Target>) -> Vec<(Effect, bool)> {
        let mut events = vec![];
        s.sync(t, false, |op, undo| {
            events.push((op, undo));
            Ok(())
        })
        .unwrap();
        events
    }
    #[test]
    fn ride_ghost_never_moves_a_seated_ped_independently() {
        let mut s = Ghost::default();
        assert_eq!(
            actions(&mut s, Some(CAR)),
            vec![
                (Freeze(A, true), false),
                (Collision(A, false), false),
                (Collision(P, false), false)
            ]
        );
        assert_eq!(s.applied.unwrap().mover(), A);
        assert_eq!(
            actions(&mut s, None),
            vec![
                (Collision(A, true), true),
                (Freeze(A, false), true),
                (Collision(P, true), true)
            ]
        );
        assert!(actions(&mut s, None).is_empty());
    }
    #[test]
    fn ride_enter_switch_exit_then_off() {
        let mut s = Ghost::default();
        actions(&mut s, Some(FOOT));
        let enter = actions(&mut s, Some(CAR));
        assert!(enter.contains(&(Freeze(P, false), true)));
        assert!(enter.contains(&(Collision(P, false), false)));
        let swap = actions(&mut s, Some(BIKE));
        assert_eq!(swap[0], (Collision(A, true), true));
        assert_eq!(swap[1], (Freeze(A, false), true));
        assert_eq!(swap[3], (Freeze(B, true), false));
        let exit = actions(&mut s, Some(FOOT));
        assert!(exit.contains(&(Freeze(B, false), true)));
        assert_eq!(s.applied.unwrap().mover(), P);
        assert_eq!(
            actions(&mut s, None),
            vec![(Collision(P, true), true), (Freeze(P, false), true)]
        );
    }
    #[test]
    fn ride_undo_failure_does_not_abandon_collider_or_freeze() {
        let mut s = Ghost::default();
        assert!(
            s.sync(Some(CAR), false, |op, _| if op == Collision(P, false) {
                Err("test".into())
            } else {
                Ok(())
            })
            .is_err()
        );
        let mut restore = vec![];
        assert!(
            s.sync(Some(BIKE), false, |op, undo| {
                assert!(undo);
                restore.push(op);
                if op == Collision(A, true) {
                    Err("test".into())
                } else {
                    Ok(())
                }
            })
            .is_err()
        );
        assert_eq!(
            restore,
            vec![Collision(A, true), Freeze(A, false), Collision(P, true)]
        );
        assert_eq!(s.applied, Some(CAR));
        actions(&mut s, None);
        assert!(s.applied.is_none());
        actions(&mut s, Some(FOOT));
        s.sync(None, true, |op, _| {
            assert_ne!(op, Freeze(P, false));
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn noclip_tracks_live_camera_turns_for_all_four_keys() {
        use std::f32::consts::{FRAC_PI_2, PI};
        // Model successive samples from GET_GAMEPLAY_CAM_ROT(2), including the yaw wrap.
        let mut p = [0., 0., 15.];
        for (yaw, front, right) in [
            (0., [0., 1.], [1., 0.]),
            (FRAC_PI_2, [-1., 0.], [0., 1.]),
            (PI, [0., -1.], [-1., 0.]),
            (-PI, [0., -1.], [-1., 0.]),
            (-FRAC_PI_2, [1., 0.], [0., -1.]),
        ] {
            for (fwd, side, axis, sign) in [
                (1., 0., front, 1.),
                (-1., 0., front, -1.),
                (0., 1., right, 1.),
                (0., -1., right, -1.),
            ] {
                let to = step(p, yaw, 1. / 15., fwd, side, 0., false).unwrap();
                for i in 0..2 {
                    assert!(
                        (to[i] - p[i] - axis[i] * sign).abs() < 1e-5,
                        "yaw={yaw}, forward={fwd}, side={side}: {p:?} -> {to:?}"
                    );
                }
                assert_eq!(to[2], p[2]);
            }
            p = step(p, yaw, 1. / 15., 1., 0., 0., false).unwrap();
        }
    }

    #[test]
    fn noclip_horizontal_motion_holds_altitude_at_every_heading() {
        for yaw in [-180_f32, -90., -30., 0., 45., 90., 180.].map(f32::to_radians) {
            for (forward, side) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (1., 1.)] {
                let mut p = [0., 0., 30.];
                for _ in 0..120 {
                    p = step(p, yaw, 1. / 60., forward, side, 0., false).unwrap();
                }
                assert_eq!(p[2], 30.);
                assert!((p[0].hypot(p[1]) - 30.).abs() < 0.001);
            }
        }
    }
    #[test]
    fn noclip_descent_and_ascent_are_independent_of_horizontal_input() {
        let p = [10., 20., 30.];
        assert_eq!(
            step(p, f32::NAN, 0.1, 0., 0., -1., false),
            Some([10., 20., 28.5])
        );
        assert_eq!(
            step(p, 0., 0.1, 1., 0., -1., false),
            Some([10., 21.5, 28.5])
        );
        assert_eq!(step(p, 0., 0.1, 0., -1., 1., true), Some([4., 20., 36.]));
        assert_eq!(step(p, 0., 0.1, 0., 0., 0., false), None);
        assert_eq!(step(p, 0., f32::NAN, 1., 0., 0., false), None);
        assert_eq!(step(p, f32::NAN, 0.1, 1., 0., 0., false), None);
    }
}
