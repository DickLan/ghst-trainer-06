//! Putting things on the ground: the decisions behind teleporting to the waypoint and settling a spawned vehicle,
//! platform-free so they are tested anywhere. `game_actions` reads the game and does what these say, on the game's
//! thread, one update at a time.
//!
//! As VIper's runtime does it (viper-community/viper, `crates/viper/src/game.rs`, `finish_teleport` and
//! `teleport_to_waypoint`, GPL-3.0-or-later): the player goes high above the waypoint at once, the collision under it
//! is asked for every update, and the player is set on the ground the first update a downward probe finds it.

/// How many of the game's updates a teleport waits for the ground under the waypoint (about 5 s at 60 a second),
/// and a spawn waits for its vehicle to show up.
pub const LAND_WAIT: u64 = 300;
pub const SPAWN_WAIT: u64 = 300;
/// Height above the terrain height map a teleport waits at, and where without it (VIper's numbers).
pub const WAIT_ABOVE_TERRAIN: f32 = 10.0;
pub const WAIT_HEIGHT_WITHOUT_TERRAIN: f32 = 1000.0;
/// The probe starts this far above the waiting height.
pub const PROBE_ABOVE: f32 = 50.0;
/// Where the player and a vehicle are set above the ground found.
pub const PED_ABOVE_GROUND: f32 = 1.0;
pub const VEHICLE_ABOVE_GROUND: f32 = 0.5;
/// A spawned vehicle this far above the ground after the game's own settling is set down.
pub const STILL_IN_THE_AIR: f32 = 1.5;
/// A spawned vehicle is looked for this near the player.
pub const SPAWN_NEAR: f32 = 40.0;
/// A boat is spawned only with water this near the player; the probes go out in rings this far apart, eight to a
/// ring.
pub const WATER_NEAR: f32 = 40.0;
pub const WATER_RING: f32 = 10.0;
/// A boat is set this far above the water's surface.
pub const BOAT_ABOVE_WATER: f32 = 0.5;
/// Water the ground is above by more than this is not open water (a lake under a road, a probe through a bridge).
pub const WATER_UNDER_GROUND: f32 = 0.5;
/// Coordinates the map can have: the world is far smaller than this.
pub const WORLD_EDGE: f32 = 20_000.0;

/// A world position from an entity's packed one (`f32 x rem, f32 y rem, f32 z, i16 cell x, i16 cell y`).
pub fn unpack(packed: &[u8; 16], cell: f32) -> [f32; 3] {
    let f = |i: usize| f32::from_le_bytes([packed[i], packed[i + 1], packed[i + 2], packed[i + 3]]);
    let c = |i: usize| f32::from(i16::from_le_bytes([packed[i], packed[i + 1]]));
    [f(0) + cell * c(12), f(4) + cell * c(14), f(8)]
}

/// A height the terrain height map gives, if it is one (it gives 0 where it is not loaded).
pub fn terrain(h: f32) -> Option<f32> {
    (h != 0.0 && h.is_finite()).then_some(h)
}

/// Where a teleport waits for the ground: above the terrain, or high up without it.
pub fn waiting_height(terrain_height: Option<f32>) -> f32 {
    terrain_height.map_or(WAIT_HEIGHT_WITHOUT_TERRAIN, |h| h + WAIT_ABOVE_TERRAIN)
}

/// A teleport waiting for the ground under it to load.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    pub x: f32,
    pub y: f32,
    /// The height it waits at.
    pub high: f32,
    /// The update it started at.
    pub since: u64,
    /// Whether the player's vehicle is moved (else the player).
    pub vehicle: bool,
}

/// What a waiting teleport does this update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Land {
    /// Stay at the waiting height (the ground isn't loaded yet).
    Hold,
    /// Set down at this height.
    At(f32),
    /// Waited long enough: left at the waiting height.
    GiveUp,
}

impl Landing {
    /// This update's step, given the probe's ground (if it found any).
    pub fn step(&self, now: u64, ground: Option<f32>) -> Land {
        match ground.filter(|z| z.is_finite() && *z < self.high + PROBE_ABOVE) {
            Some(z) => Land::At(
                z + if self.vehicle {
                    VEHICLE_ABOVE_GROUND
                } else {
                    PED_ABOVE_GROUND
                },
            ),
            None if now.saturating_sub(self.since) >= LAND_WAIT => Land::GiveUp,
            None => Land::Hold,
        }
    }
}

/// The ground under a spawned vehicle: the collision probe, else the terrain height map, else the player's height.
pub fn ground_for_spawn(
    probe: Option<f32>,
    terrain_height: Option<f32>,
    player_z: f32,
) -> (f32, &'static str) {
    match (probe.filter(|z| z.is_finite()), terrain_height) {
        (Some(z), _) => (z, "the collision probe"),
        (None, Some(h)) => (h, "the terrain height map"),
        (None, None) => (player_z, "the player's height"),
    }
}

/// Whether (x, y) can be a place on the map: finite, inside the world, and not the (0, 0) of a read that found nothing.
pub fn on_the_map(x: f32, y: f32) -> bool {
    x.is_finite()
        && y.is_finite()
        && x.abs() < WORLD_EDGE
        && y.abs() < WORLD_EDGE
        && (x != 0.0 || y != 0.0)
}

/// What VIper's waypoint manager reads as: where it is, the blip and set flag VIper tests, the place it keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ManagerRead {
    pub at: usize,
    pub blip: u64,
    pub set: u8,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

/// The waypoint's reads, one attempt's: VIper's manager, the map's waypoint place (x, y, ground z; gta6-mod-sdk's
/// address, VIper's build only), and `IS_WAYPOINT_ACTIVE` when the native is there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointReads {
    pub manager: Option<ManagerRead>,
    pub map: Option<[f32; 3]>,
    pub active: Option<bool>,
}

/// Where the waypoint is, and which read said so: VIper's manager when its blip or set flag says there is one, else
/// the map's waypoint place. That one keeps the last waypoint placed, so it is taken unless `IS_WAYPOINT_ACTIVE`
/// says there is none.
pub fn choose_waypoint(r: &WaypointReads) -> Result<([f32; 2], &'static str), String> {
    if r.active == Some(false) {
        return Err("there is no waypoint on the map (the game says none is active)".into());
    }
    if let Some(m) = r.manager
        && m.at != 0
        && (m.blip != 0 || m.set != 0)
        && let (Some(x), Some(y)) = (m.x, m.y)
        && on_the_map(x, y)
    {
        return Ok(([x, y], "VIper's waypoint manager"));
    }
    match (r.map, r.active) {
        (Some([x, y, _]), active) if on_the_map(x, y) && active != Some(false) => {
            Ok(([x, y], "the map's waypoint"))
        }
        (Some([x, y, _]), Some(false)) if on_the_map(x, y) => Err(format!(
            "there is no waypoint on the map (the game says none is active; the last one was at {x:.0}, {y:.0})"
        )),
        _ if r.active == Some(true) => {
            Err("the game says a waypoint is set, but its place did not read".into())
        }
        _ => Err("there is no waypoint on the map: place one, then try again".into()),
    }
}

/// Where the water is probed for a boat around `at`: rings out to [`WATER_NEAR`], nearest first. Not under the
/// player, so a boat is never set on top of them.
pub fn water_probes(at: [f32; 3]) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    let rings = (WATER_NEAR / WATER_RING) as usize;
    for ring in 1..=rings {
        let r = WATER_RING * ring as f32;
        for k in 0..8 {
            let a = std::f32::consts::FRAC_PI_4 * k as f32;
            out.push([at[0] + r * a.cos(), at[1] + r * a.sin()]);
        }
    }
    out
}

/// The water surface at a probe, if it is open water: the game found water there, and the ground (if the probe
/// found any) is not above it.
pub fn open_water(water: Option<f32>, ground: Option<f32>) -> Option<f32> {
    let h = water.filter(|h| h.is_finite() && h.abs() < WORLD_EDGE)?;
    ground
        .filter(|g| g.is_finite())
        .is_none_or(|g| g <= h + WATER_UNDER_GROUND)
        .then_some(h)
}

/// A vehicle spawn waiting for its vehicle to show up in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnWatch {
    /// The model's key.
    pub key: u64,
    /// The vehicles of that model there were before the spawn.
    pub before: Vec<usize>,
    pub since: u64,
    /// A boat's: the water surface it is set on (x, y, height), else it is set on the ground.
    pub water: Option<[f32; 3]>,
}

impl SpawnWatch {
    /// The spawned vehicle among `seen` (address, position, in the world yet) of its model: a new one in the world,
    /// the nearest to `player` within [`SPAWN_NEAR`].
    pub fn pick(&self, seen: &[(usize, [f32; 3], bool)], player: [f32; 3]) -> Option<usize> {
        let d2 = |p: [f32; 3]| (0..3).map(|i| (p[i] - player[i]).powi(2)).sum::<f32>();
        seen.iter()
            .filter(|(at, p, in_world)| {
                *in_world && !self.before.contains(at) && d2(*p) <= SPAWN_NEAR * SPAWN_NEAR
            })
            .min_by(|a, b| d2(a.1).total_cmp(&d2(b.1)))
            .map(|(at, _, _)| *at)
    }

    pub fn expired(&self, now: u64) -> bool {
        now.saturating_sub(self.since) >= SPAWN_WAIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_positions_unpack_with_their_cells() {
        let mut b = [0u8; 16];
        b[0..4].copy_from_slice(&1.5f32.to_le_bytes());
        b[4..8].copy_from_slice(&(-2.0f32).to_le_bytes());
        b[8..12].copy_from_slice(&30.25f32.to_le_bytes());
        b[12..14].copy_from_slice(&10i16.to_le_bytes());
        b[14..16].copy_from_slice(&(-3i16).to_le_bytes());
        assert_eq!(unpack(&b, 32.0), [321.5, -98.0, 30.25]);
    }

    #[test]
    fn a_teleport_waits_above_the_terrain_then_lands_on_the_probe() {
        assert_eq!(terrain(0.0), None);
        assert_eq!(terrain(f32::NAN), None);
        assert_eq!(waiting_height(terrain(12.0)), 22.0);
        assert_eq!(waiting_height(None), 1000.0);
        let l = Landing {
            x: 1.0,
            y: 2.0,
            high: 22.0,
            since: 100,
            vehicle: false,
        };
        assert_eq!(l.step(101, None), Land::Hold);
        assert_eq!(l.step(101, Some(12.5)), Land::At(13.5));
        assert_eq!(
            Landing { vehicle: true, ..l }.step(101, Some(12.5)),
            Land::At(13.0)
        );
        assert_eq!(l.step(100 + LAND_WAIT, None), Land::GiveUp);
        assert_eq!(l.step(101, Some(f32::INFINITY)), Land::Hold, "not a height");
        assert_eq!(
            l.step(101, Some(500.0)),
            Land::Hold,
            "above where the probe starts"
        );
    }

    #[test]
    fn a_spawn_stands_on_the_probe_else_the_terrain_else_the_players_height() {
        assert_eq!(
            ground_for_spawn(Some(4.0), Some(3.0), 9.0),
            (4.0, "the collision probe")
        );
        assert_eq!(
            ground_for_spawn(None, Some(3.0), 9.0),
            (3.0, "the terrain height map")
        );
        assert_eq!(
            ground_for_spawn(Some(f32::NAN), None, 9.0),
            (9.0, "the player's height")
        );
    }

    #[test]
    fn the_spawned_vehicle_is_the_new_one_nearest_the_player() {
        let w = SpawnWatch {
            key: 7,
            before: vec![0x100],
            since: 50,
            water: None,
        };
        let me = [0.0, 0.0, 0.0];
        let seen = [
            (0x100, [1.0, 0.0, 0.0], true),   // there before
            (0x200, [10.0, 0.0, 0.0], true),  // new, farther
            (0x300, [5.0, 0.0, 0.0], false),  // new, not in the world yet
            (0x400, [6.0, 0.0, 0.0], true),   // new, nearest in the world
            (0x500, [300.0, 0.0, 0.0], true), // new, too far
        ];
        assert_eq!(w.pick(&seen, me), Some(0x400));
        assert_eq!(w.pick(&seen[..1], me), None);
        assert!(!w.expired(50 + SPAWN_WAIT - 1));
        assert!(w.expired(50 + SPAWN_WAIT));
    }

    #[test]
    fn the_waypoint_is_the_managers_when_it_has_one_else_the_maps() {
        let empty = ManagerRead {
            at: 0x1000,
            blip: 0,
            set: 0,
            x: Some(0.0),
            y: Some(0.0),
        };
        let set = ManagerRead {
            blip: 0x5000,
            x: Some(100.0),
            y: Some(-200.0),
            ..empty
        };
        let r = |manager, map, active| WaypointReads {
            manager,
            map,
            active,
        };
        assert!(choose_waypoint(&r(Some(set),Some([1500.,-900.,12.]),Some(false))).is_err());
        // The log's case: the manager is there, its blip and flag zero, a waypoint on the map.
        assert_eq!(
            choose_waypoint(&r(Some(empty), Some([1500.0, -900.0, 12.0]), None)),
            Ok(([1500.0, -900.0], "the map's waypoint"))
        );
        assert_eq!(
            choose_waypoint(&r(Some(empty), Some([1500.0, -900.0, 12.0]), Some(true))),
            Ok(([1500.0, -900.0], "the map's waypoint"))
        );
        assert_eq!(
            choose_waypoint(&r(Some(set), Some([1500.0, -900.0, 12.0]), None)),
            Ok(([100.0, -200.0], "VIper's waypoint manager"))
        );
        assert!(
            choose_waypoint(&r(Some(empty), Some([1500.0, -900.0, 12.0]), Some(false)))
                .unwrap_err()
                .contains("none is active")
        );
        assert!(
            choose_waypoint(&r(Some(empty), Some([0.0, 0.0, 0.0]), None))
                .unwrap_err()
                .contains("place one")
        );
        assert!(
            choose_waypoint(&r(None, None, Some(true)))
                .unwrap_err()
                .contains("did not read")
        );
        assert!(choose_waypoint(&r(None, Some([f32::NAN, 1.0, 0.0]), None)).is_err());
        assert!(choose_waypoint(&r(None, Some([1.0e7, 1.0, 0.0]), None)).is_err());
        // A flagged manager whose place is not one falls through to the map's.
        let bad = ManagerRead { x: None, ..set };
        assert_eq!(
            choose_waypoint(&r(Some(bad), Some([5.0, 6.0, 0.0]), None)).map(|w| w.1),
            Ok("the map's waypoint")
        );
    }

    #[test]
    fn water_is_probed_nearest_first_and_must_be_open() {
        let p = water_probes([100.0, 50.0, 3.0]);
        assert_eq!(p.len(), 8 * 4);
        let d = |q: [f32; 2]| ((q[0] - 100.0).powi(2) + (q[1] - 50.0).powi(2)).sqrt();
        assert!((d(p[0]) - WATER_RING).abs() < 1e-3, "not under the player");
        assert!(p.windows(2).all(|w| d(w[0]) <= d(w[1]) + 1e-3));
        assert!((d(p[p.len() - 1]) - WATER_NEAR).abs() < 1e-3);
        assert_eq!(
            open_water(Some(0.2), Some(-4.0)),
            Some(0.2),
            "sea over the seabed"
        );
        assert_eq!(open_water(Some(0.2), None), Some(0.2));
        assert_eq!(
            open_water(Some(0.2), Some(0.6)),
            Some(0.2),
            "a shore within the margin"
        );
        assert_eq!(
            open_water(Some(0.2), Some(12.0)),
            None,
            "water under a road"
        );
        assert_eq!(open_water(None, Some(1.0)), None);
        assert_eq!(open_water(Some(f32::NAN), None), None);
    }
}
