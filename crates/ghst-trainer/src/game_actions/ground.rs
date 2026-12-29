//! The ground under the player and under a spawned vehicle, with VIper's engine functions ([`crate::place`] decides,
//! this reads the game and does it): teleport to the waypoint, high above it at once and onto the ground the first
//! update a downward probe finds it (the collision under it asked for every update meanwhile); a spawned vehicle
//! found in the vehicle pool the moment it is in the world and settled on its wheels, set down onto the ground if it
//! is still in the air.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use leonida_sites::engine::{self as eng, Engine};

use super::{Game, read_u32, travel::Target};
use crate::log::line as log;
use crate::mem;
use crate::place::{self, Land, Landing, ManagerRead, SpawnWatch, WaypointReads};

/// `IS_WAYPOINT_ACTIVE() -> bool` and `GET_WATER_HEIGHT(vec3, f32*) -> bool` (VIper's hash; the NativeDB calls it
/// `GET_WATER_HEIGHT_NO_WAVES`).
const IS_WAYPOINT_ACTIVE: u64 = 0x3954_A11B_DFD4_E440;
const GET_WATER_HEIGHT: u64 = 0x5D9D_3FC0_230C_96F5;

fn floats3(b: &[u8]) -> Option<[f32; 3]> {
    let f = |i: usize| Some(f32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    Some([f(0)?, f(4)?, f(8)?])
}

/// The teleport waiting for the ground, with what it moves; the spawn waiting for its vehicle.
static LANDING: Mutex<Option<(Landing, Target)>> = Mutex::new(None);
static WATCH: Mutex<Option<(SpawnWatch, Option<&'static super::FleetRow>, Option<super::garage08::Ticket>)>> = Mutex::new(None);
/// Whether either waits: the game's thread then runs our work every update.
static BUSY: AtomicBool = AtomicBool::new(false);

#[repr(C, align(16))]
struct Float4([f32; 4]);

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

fn landing() -> std::sync::MutexGuard<'static, Option<(Landing, Target)>> {
    LANDING.lock().unwrap_or_else(|e| e.into_inner())
}

fn watch() -> std::sync::MutexGuard<'static, Option<(SpawnWatch, Option<&'static super::FleetRow>, Option<super::garage08::Ticket>)>> {
    WATCH.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn spawn_waiting() -> bool { watch().is_some() }
pub(super) fn abort_spawn() { *watch()=None; refresh_busy(); }

fn refresh_busy() {
    let waits = landing().is_some() || watch().is_some();
    BUSY.store(waits, Ordering::Relaxed);
}

pub(super) fn cancel_landing() {
    let previous = landing().take();
    if previous.is_some() {
        refresh_busy();
    }
}

fn same_trip(expected: Target, current: Option<Target>) -> bool {
    current == Some(expected)
}
fn fallback_height(l: Landing, terrain: Option<f32>) -> Option<f32> {
    terrain.filter(|z| z.is_finite()).map(|z| {
        z + if l.vehicle {
            place::VEHICLE_ABOVE_GROUND
        } else {
            place::PED_ABOVE_GROUND
        }
    })
}

fn plausible(p: usize) -> bool {
    (0x1_0000..0x7FFF_FFFF_0000).contains(&p) && p & 7 == 0
}

impl Game {
    /// An entity's place in the world, from its packed position.
    pub(super) fn position_of(&self, ent: usize) -> Option<[f32; 3]> {
        let b: [u8; 16] = mem::read_vec(ent + eng::ENTITY_POSITION, 16)?
            .try_into()
            .ok()?;
        let p = place::unpack(&b, eng::POSITION_CELL);
        p.iter()
            .all(|c| c.is_finite() && c.abs() < 1.0e6)
            .then_some(p)
    }

    /// The map waypoint's (x, y) and which read gave it ([`place::choose_waypoint`]): VIper's waypoint manager, the
    /// map's waypoint place (VIper's build only) and `IS_WAYPOINT_ACTIVE`, every value read written to the log.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn waypoint(&self) -> Result<([f32; 2], &'static str), String> {
        let global = self.eng(Engine::WaypointMgr).ok();
        let manager = global.map(|g| {
            let at = mem::read_u64(g).unwrap_or(0) as usize;
            if at == 0 {
                return ManagerRead {
                    at,
                    blip: 0,
                    set: 0,
                    x: None,
                    y: None,
                };
            }
            ManagerRead {
                at,
                blip: mem::read_u64(at + eng::waypoint::BLIP).unwrap_or(0),
                set: mem::read_vec(at + eng::waypoint::SET_FLAG, 1).map_or(0, |b| b[0]),
                x: read_u32(at + eng::waypoint::X).map(f32::from_bits),
                y: read_u32(at + eng::waypoint::Y).map(f32::from_bits),
            }
        });
        let map = if self.vipers_build {
            mem::read_vec(self.base + eng::waypoint::MAP_PLACE_RVA, 12).and_then(|b| floats3(&b))
        } else {
            None
        };
        // SAFETY: forwarded from this function's contract; IS_WAYPOINT_ACTIVE takes nothing and gives a bool.
        let active = unsafe { self.native(IS_WAYPOINT_ACTIVE, &[]) }
            .ok()
            .map(|r| r[0] & 0xFF != 0);
        let reads = WaypointReads {
            manager,
            map,
            active,
        };
        let dump = manager
            .filter(|m| m.at != 0)
            .and_then(|m| mem::read_vec(m.at, 0x40))
            .map_or_else(
                || "unreadable".to_owned(),
                |b| {
                    b.as_chunks::<8>()
                        .0
                        .iter()
                        .map(|q| format!("{:016x}", u64::from_le_bytes(*q)))
                        .collect::<Vec<_>>()
                        .join(" ")
                },
            );
        let chosen = place::choose_waypoint(&reads);
        log(&format!(
            "teleport: waypoint reads: VIper's manager (global {}) {}; its first 0x40 bytes {dump}; the map's waypoint place (+{:#x}) {}; IS_WAYPOINT_ACTIVE {}; taken: {}",
            global.map_or("not found".to_owned(), |g| format!("+{:#x}", g - self.base)),
            manager.map_or("not read".to_owned(), |m| format!(
                "at {:#x}: blip {:#x}, set flag {}, x {:?}, y {:?}",
                m.at, m.blip, m.set, m.x, m.y
            )),
            eng::waypoint::MAP_PLACE_RVA,
            if self.vipers_build {
                map.map_or("unreadable".to_owned(), |p| {
                    format!("x {}, y {}, ground z {}", p[0], p[1], p[2])
                })
            } else {
                "not read (not VIper's build)".to_owned()
            },
            active.map_or("not called (native not found)".to_owned(), |a| a
                .to_string()),
            match &chosen {
                Ok(([x, y], from)) => format!("({x:.1}, {y:.1}) from {from}"),
                Err(why) => format!("none: {why}"),
            }
        ));
        chosen
    }

    /// Open water ([`place::open_water`]): its surface (x, y, height). Around `at` for a boat
    /// ([`place::water_probes`], nearest first, `None` when there is none within [`place::WATER_NEAR`]), or right
    /// at `at` with `only_here` (whether the player is on the water).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn water_near(
        &self,
        at: [f32; 3],
        only_here: bool,
    ) -> Result<Option<[f32; 3]>, String> {
        let probes = if only_here {
            vec![[at[0], at[1]]]
        } else {
            place::water_probes(at)
        };
        for [x, y] in probes {
            let mut h = Float4([f32::NAN; 4]);
            let args = [
                u64::from(x.to_bits()) | (u64::from(y.to_bits()) << 32),
                u64::from(at[2].to_bits()),
                &raw mut h as usize as u64,
            ];
            // SAFETY: forwarded; GET_WATER_HEIGHT as VIper calls it: a vec3 in two slots and an aligned float out.
            let found = unsafe { self.native(GET_WATER_HEIGHT, &args) }?[0] & 0xFF != 0;
            let water = found.then_some(h.0[0]);
            // SAFETY: forwarded; the probe down from above the water.
            let ground =
                water.and_then(|w| unsafe { self.ground_z([x, y, w + place::PROBE_ABOVE]) });
            if let Some(w) = place::open_water(water, ground) {
                return Ok(Some([x, y, w]));
            }
        }
        Ok(None)
    }

    /// The terrain height map's height at (x, y), if it is loaded there.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn terrain(&self, x: f32, y: f32) -> Option<f32> {
        let at = self.eng(Engine::HeightmapHeight).ok()?;
        // SAFETY: the game's function at a site checked by its bytes: two floats in, one out.
        let height = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(f32, f32) -> f32>(at)(x, y)
        };
        place::terrain(height)
    }

    /// The ground below `from`, where its collision is loaded.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn ground_z(&self, from: [f32; 3]) -> Option<f32> {
        let at = self.eng(Engine::GroundZ).ok()?;
        let pos = Float4([from[0], from[1], from[2], 0.0]);
        let mut z = 0.0f32;
        let mut normal = Float4([0.0; 4]);
        // SAFETY: the game's probe at a site checked by its bytes, with VIper's arguments: an aligned position in,
        // a height and an aligned normal out.
        let found = unsafe {
            std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(*const Float4, *mut f32, *mut Float4) -> bool,
            >(at)(&pos, &mut z, &mut normal)
        };
        (found && z.is_finite()).then_some(z)
    }

    /// Asks the collision streaming for the collision at `at` (one-shot: asked again every update while waiting).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn request_collision(&self, at: [f32; 3]) {
        if let Ok(f) = self.eng(Engine::CollisionRequestAt) {
            let p = Float4([at[0], at[1], at[2], 0.0]);
            // SAFETY: the game's request at a site checked by its bytes, with an aligned position.
            unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(*const Float4)>(f)(&p) };
        }
    }

    /// Moves `ent` through its own position setter, when that is the entities' or the vehicles' one VIper knows.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call; `ent` a live entity.
    pub(super) unsafe fn set_position(
        &self,
        ent: usize,
        at: [f32; 3],
        warp: bool,
    ) -> Result<(), String> {
        let slot = mem::read_u64(ent)
            .and_then(|vt| mem::read_u64(vt as usize + eng::VT_SET_POSITION))
            .ok_or("its position setter does not read")? as usize;
        let known =
            [Engine::EntitySetPosition, Engine::VehicleSetPosition].map(|e| self.eng(e).ok());
        if !known.contains(&Some(slot)) {
            return Err(format!(
                "its position setter (+{:#x}) is not one VIper knows",
                slot.wrapping_sub(self.base)
            ));
        }
        let v = Float4([at[0], at[1], at[2], 0.0]);
        // SAFETY: the entity's own setter, checked above against VIper's sites: (entity, position, update the world,
        // update the physics, warp).
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *const Float4, u8, u8, u8)>(
                slot,
            )(ent, &v, 1, 1, u8::from(warp));
        }
        Ok(())
    }

    /// The game's own settling of a vehicle on its wheels on the ground.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call; `veh` a live vehicle.
    pub(super) unsafe fn place_on_ground(&self, veh: usize) -> Result<(), String> {
        let f = self.eng(Engine::VehiclePlaceOnGround)?;
        // SAFETY: the game's function at a site checked by its bytes; it takes the vehicle.
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(f)(veh) };
        Ok(())
    }

    /// Teleport the seated pair via the vehicle, never by moving the rider separately.
    /// # Safety
    /// On the deferred title update, with a target resolved this frame.
    unsafe fn place_traveller(&self, t: Target, at: [f32; 3]) -> Result<(), String> {
        // SAFETY: do not carry an engine pointer across streaming or seat changes.
        unsafe {
            if let Some(v) = t.vehicle {
                self.stop_ride(t)?;
                self.put(v, at)
            } else {
                self.set_position(self.ped().ok_or("找不到目前角色")?, at, true)
            }
        }
    }

    /// # Safety
    /// On the game's deferred update.
    pub(super) unsafe fn teleport_to_waypoint(&self, frame: u64) -> Result<String, String> {
        // SAFETY: existing waypoint and terrain reads on the game thread.
        unsafe {
            let ([x, y], from) = self.waypoint()?;
            let t = self.travel_target()?;
            let terrain = self.terrain(x, y);
            let high = place::waiting_height(terrain);
            let l = Landing {
                x,
                y,
                high,
                since: frame,
                vehicle: t.vehicle.is_some(),
            };
            self.request_collision([x, y, high]);
            self.place_traveller(t, [x, y, high])?;
            *landing() = Some((l, t));
            refresh_busy();
            Ok(format!(
                "06 teleport: {} to waypoint ({x:.1}, {y:.1}, {from}); waiting at {high:.1}",
                t.name()
            ))
        }
    }

    /// # Safety
    /// Only on the deferred update. Revalidate both handles before each write.
    pub(super) unsafe fn keep_landing(&self, frame: u64) {
        let pending = *landing();
        let Some((l, expected)) = pending else { return };
        // SAFETY: script handles are freshly resolved for this update.
        let current = unsafe { self.travel_target() };
        if !same_trip(expected, current.as_ref().ok().copied()) {
            log(&format!(
                "update {frame}: 06 teleport stopped: {} changed or seat unavailable",
                expected.name()
            ));
            cancel_landing();
            return;
        }
        // SAFETY: the same player and current vehicle were checked above.
        unsafe {
            self.request_collision([l.x, l.y, l.high]);
            let ground = self.ground_z([l.x, l.y, l.high + place::PROBE_ABOVE]);
            // Water at the pin may sit above the seabed. Never search for a
            // nearby body of water or change the user's X/Y.
            let surface = if l.vehicle {
                self.water_near([l.x, l.y, l.high], true)
                    .ok()
                    .flatten()
                    .map(|p| p[2])
            } else {
                None
            };
            let step = l.step(frame, place::open_water(surface, ground).or(ground));
            let z = match step {
                Land::Hold => l.high,
                Land::At(z) => z,
                Land::GiveUp => match fallback_height(l, self.terrain(l.x, l.y)) {
                    Some(z) => z,
                    None => {
                        log(&format!(
                            "update {frame}: 06 teleport: terrain not ready, leaving {} at waiting height",
                            expected.name()
                        ));
                        leonida_menu::knobs::notify(
                            "落點地形尚未載入，已停止自動落地".to_owned(),
                            true,
                        );
                        cancel_landing();
                        return;
                    }
                },
            };
            match self.place_traveller(expected, [l.x, l.y, z]) {
                Ok(()) if matches!(step, Land::Hold) => return,
                Ok(()) => log(&format!(
                    "update {frame}: 06 teleport: {} placed at ({:.1}, {:.1}, {z:.1}), {step:?}",
                    expected.name(),
                    l.x,
                    l.y
                )),
                Err(why) => {
                    log(&format!("update {frame}: 06 teleport stopped: {why}"));
                    leonida_menu::knobs::notify(format!("傳送中止  {why}"), true);
                }
            }
        }
        cancel_landing();
    }

    /// The vehicles of model `key` in the vehicle pool: address, place and whether it is in the world yet.
    pub(super) fn vehicles_of(&self, key: u64) -> Result<Vec<(usize, [f32; 3], bool)>, String> {
        let pool = mem::read_u64(self.eng(Engine::VehiclePool)?).unwrap_or(0) as usize;
        if !plausible(pool) {
            return Err("the vehicle pool is not there".into());
        }
        let storage = mem::read_u64(pool + eng::pool::STORAGE).unwrap_or(0) as usize;
        let stride = read_u32(pool + eng::pool::STRIDE).unwrap_or(0) as usize;
        let cap = (read_u32(pool + eng::pool::CAPACITY).unwrap_or(0) as usize).min(1 << 14);
        let flags = mem::read_u64(pool + eng::pool::FLAGS).unwrap_or(0) as usize;
        let mask = read_u32(pool + eng::pool::LIVE_MASK).unwrap_or(0);
        if !plausible(storage) || stride == 0 || !plausible(flags) {
            return Err("the vehicle pool does not read".into());
        }
        let flags = mem::read_vec(flags, 4 * cap).ok_or("the vehicle pool's slots do not read")?;
        Ok(flags
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, f)| mask & !u32::from_le_bytes(**f) == 0)
            .map(|(i, _)| storage + stride * i)
            .filter(|&v| {
                let arch = mem::read_u64(v + eng::ENTITY_ARCHETYPE).unwrap_or(0) as usize;
                arch != 0 && mem::read_u64(arch + eng::ARCHETYPE_MODEL_HASH) == Some(key)
            })
            .filter_map(|v| {
                let in_world =
                    read_u32(v + eng::ENTITY_WORLD_SLOT).is_some_and(|s| s & 0xFFFE != 0x7FFE);
                Some((v, self.position_of(v)?, in_world))
            })
            .collect())
    }

    /// Before the game's vehicle spawn: notes the vehicles of that model already there, so the new one is found and
    /// set on the ground ([`Self::keep_spawn`]). Why not, if it can't be.
    pub(super) fn watch_spawn(
        &self,
        key: u64,
        frame: u64,
        water: Option<[f32; 3]>,
        spec: Option<&'static super::FleetRow>,
        ticket: Option<super::garage08::Ticket>,
    ) -> Result<(), String> {
        if let Some(site) = self
            .engine
            .first_missing(&[Engine::VehiclePool, Engine::VehiclePlaceOnGround])
        {
            return Err(format!("VIper's engine site {site} was not found"));
        }
        let before = self
            .vehicles_of(key)?
            .into_iter()
            .map(|(v, _, _)| v)
            .collect();
        *watch() = Some((SpawnWatch {
            key,
            before,
            since: frame,
            water,
        }, spec, ticket));
        refresh_busy();
        Ok(())
    }

    /// A spawn's step this update: its vehicle, once it is in the world near the player, on the ground.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn keep_spawn(&self, frame: u64) {
        let Some((w, spec, ticket)) = watch().clone() else { return };
        let me = self.ped().and_then(|p| self.position_of(p));
        let picked = match (self.vehicles_of(w.key), me) {
            (Ok(mut seen), Some(me)) => {
                if let Some(t) = ticket {
                    // A nearby ambient car of the same model is never enough.
                    seen.retain(|&(ptr,_,_)|t.matches(ptr));
                }
                if let Some(row) = spec && super::jobs::ambiguous(row, &w, &seen, me) {
                    *watch() = None;
                    refresh_busy();
                    super::jobs::fail(row, "有多台新車，已取消換裝");
                    return;
                }
                w.pick(&seen, me).map(|v| (v, me))
            },
            (Err(why), _) => {
                log(&format!(
                    "update {frame}: spawn: not put on the ground: {why}"
                ));
                if let Some(row) = spec { super::jobs::fail(row,"無法辨識新車"); }
                *watch() = None;
                refresh_busy();
                return;
            }
            (_, None) => None,
        };
        let Some((veh, me)) = picked else {
            if w.expired(frame) {
                if let Some(row) = spec { super::jobs::fail(row,"等候新車逾時"); }
                else if ticket.is_some() {leonida_menu::knobs::notify("等候新車逾時，原車已保留",true);}
                log(&format!(
                    "update {frame}: spawn: the vehicle did not show up near you in {} updates; not put on the ground",
                    place::SPAWN_WAIT
                ));
                *watch() = None;
                refresh_busy();
            }
            return;
        };
        *watch() = None;
        refresh_busy();
        if let Some(t) = ticket {
            if let Err(why)=super::garage08::finish(self,t,veh,w.key,w.before.contains(&veh)) {
                log(&format!("Fleet08 rejected {why}"));
                leonida_menu::knobs::notify(why,true);
                return;
            }
        }
        if let Some(row) = spec {
            super::jobs::schedule(self, row, veh);
        }
        let first = self.position_of(veh);
        if let Some([x, y, h]) = w.water {
            let on = [x, y, h + place::BOAT_ABOVE_WATER];
            // SAFETY: forwarded; `veh` is a live vehicle the pool holds this update.
            let set = unsafe { self.set_position(veh, on, true) };
            log(&format!(
                "update {frame}: spawn: boat {:#018x} found after {} updates at {:?}; {}",
                w.key,
                frame - w.since,
                first,
                match set {
                    Ok(()) => format!("set on the water at ({x:.1}, {y:.1}, {:.1})", on[2]),
                    Err(why) => format!("not moved to the water: {why}"),
                }
            ));
            // SAFETY: forwarded; on the game's thread.
            unsafe { self.clean_spawned(veh, self.position_of(veh), frame) };
            return;
        }
        // SAFETY: forwarded; `veh` is a live vehicle the pool holds this update.
        unsafe {
            let _ = self.place_on_ground(veh);
            let Some(at) = self.position_of(veh) else {
                return;
            };
            let (ground, from) = place::ground_for_spawn(
                self.ground_z([at[0], at[1], at[2] + 2.0]),
                self.terrain(at[0], at[1]),
                me[2],
            );
            let mut line = format!(
                "update {frame}: spawn: vehicle {:#018x} put on its wheels after {} updates, at height {:.1} (was {:.1}); ground {ground:.1} from {from}",
                w.key,
                frame - w.since,
                at[2],
                first.map_or(f32::NAN, |p| p[2])
            );
            if at[2] - ground > place::STILL_IN_THE_AIR {
                let down = [at[0], at[1], ground + place::VEHICLE_ABOVE_GROUND];
                match self.set_position(veh, down, true) {
                    Ok(()) => {
                        let _ = self.place_on_ground(veh);
                        line += &format!(
                            "; it was still in the air, so it was set down at {:.1}",
                            down[2]
                        );
                    }
                    Err(why) => line += &format!("; still in the air, not set down: {why}"),
                }
            }
            log(&line);
            self.clean_spawned(veh, self.position_of(veh), frame);
        }
    }
}

#[cfg(test)]
mod ride_tests {
    use super::*;
    #[test]
    fn ride_landing_rechecks_seat_and_player() {
        let foot = Target {
            ped: [1, 2],
            vehicle: None,
        };
        let first = Target {
            vehicle: Some([3, 4]),
            ..foot
        };
        let other = Target {
            vehicle: Some([5, 6]),
            ..foot
        };
        assert!(same_trip(first, Some(first)));
        for current in [
            None,
            Some(foot),
            Some(other),
            Some(Target {
                ped: [7, 8],
                ..first
            }),
        ] {
            assert!(!same_trip(first, current));
        }
        assert!(!same_trip(foot, Some(first)));
    }
    #[test]
    fn ride_ground_and_timeout_use_consistent_clearance() {
        for (vehicle, lift) in [
            (true, place::VEHICLE_ABOVE_GROUND),
            (false, place::PED_ABOVE_GROUND),
        ] {
            let l = Landing {
                x: 100.,
                y: 10.,
                high: 31.,
                since: 0,
                vehicle,
            };
            assert_eq!(l.step(1, None), Land::Hold);
            assert_eq!(l.step(2, Some(10.)), Land::At(10. + lift));
            assert_eq!(l.step(place::LAND_WAIT, None), Land::GiveUp);
            assert_eq!(fallback_height(l, Some(10.)), Some(10. + lift));
            assert_eq!(fallback_height(l, Some(f32::NAN)), None);
        }
    }
}
