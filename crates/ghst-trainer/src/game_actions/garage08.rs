//! GHST 06 R4 story mode. The normal cheat spawner replaces its single previous
//! vehicle. Consume only the completion ID for a verified menu request.
//! No game code is patched, and no object pointer survives an update.
use super::{Game, read_u32};
use crate::{log::line as log, mem};
use leonida_menu::knobs;
use leonida_sites::engine::{self as eng, Engine};
use std::collections::{HashMap, HashSet};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery,
};

pub(super) const MAX: usize = 20;
pub(super) static KEEP: AtomicBool = AtomicBool::new(true);
pub(super) static LIMIT: AtomicUsize = AtomicUsize::new(MAX);
static CARS: Mutex<Vec<Car>> = Mutex::new(Vec::new());
const INVALID: u32 = 0x1ffff;
type Handle = [u64; 2];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Car {
    id: u32,
    key: u64,
    handle: Handle,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Ticket {
    slot: usize,
    limit: usize,
}
fn capacity(keep: bool, max: usize) -> usize {
    if keep { max.clamp(1, MAX) } else { 1 }
}
fn free(id: u32) -> bool {
    id & INVALID == INVALID
}

// Verify all three references to the same ID, invalid-index mask, resolver,
// engine delete target and the completion callback. Specific to 1.0.2.1.
fn layout(spawn: usize, delete: usize, reader: &[u8], completed: &[u8]) -> Option<usize> {
    fn dest(after: usize, bytes: &[u8]) -> Option<usize> {
        after.checked_add_signed(i32::from_le_bytes(bytes.try_into().ok()?) as isize)
    }
    if reader.len() != 36
        || completed.len() != 18
        || reader[..2] != [0x8b, 0x0d]
        || reader[6] != 0xe8
        || reader[11..22]
            != [
                0x48, 0x85, 0xc0, 0x74, 0x14, 0x48, 0x89, 0xc1, 0x31, 0xd2, 0xe8,
            ]
        || reader[26..28] != [0x81, 0x0d]
        || reader[32..] != INVALID.to_le_bytes()
        || completed[..14]
            != [
                0x41, 0x8b, 0xb8, 0x9c, 0, 0, 0, 0x4c, 0x89, 0xc6, 0x89, 0xf9, 0x89, 0x3d,
            ]
    {
        return None;
    }
    let start = spawn + 0x3b;
    let slot = dest(start + 6, &reader[2..6])?;
    (slot.is_multiple_of(4)
        && dest(start + 11, &reader[7..11])? == spawn.checked_add(0x4dd0bd0 - 0x3011d30)?
        && dest(start + 26, &reader[22..26])? == delete
        && dest(start + 36, &reader[28..32])? == slot
        && dest(spawn + 0x2e3 + 18, &completed[14..18])? == slot)
        .then_some(slot)
}
fn mailbox(g: &Game, spawn: usize) -> Result<usize, String> {
    let bad = "叫車版本不符，已保護現有載具";
    if !g.vipers_build || spawn != g.base + 0x3011d30 {
        return Err(bad.into());
    }
    let resolver = mem::read_vec(g.base + 0x4dd0bd0, 12).ok_or(bad)?;
    if resolver != [0x89, 0xc8, 0x25, 0xff, 0xff, 1, 0, 0x3d, 0xff, 0xff, 1, 0] {
        return Err(bad.into());
    }
    let reader = mem::read_vec(spawn + 0x3b, 36).ok_or(bad)?;
    let done = mem::read_vec(spawn + 0x2e3, 18).ok_or(bad)?;
    let slot = layout(spawn, g.eng(Engine::VehicleDelete)?, &reader, &done).ok_or(bad)?;
    if slot != g.base + 0x6a93230 || slot + 4 > g.base + g.size {
        return Err(bad.into());
    }
    let mut info = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: VirtualQuery only describes the page containing this image variable.
    if unsafe { VirtualQuery(slot as _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0
        || info.State != MEM_COMMIT
        || !matches!(info.Protect, PAGE_READWRITE | PAGE_WRITECOPY)
    {
        return Err("無法核對叫車狀態，已保護現有載具".into());
    }
    Ok(slot)
}
fn consume(cell: &AtomicU32, expected: u32) -> bool {
    !free(expected)
        && cell
            .compare_exchange(
                expected,
                expected | INVALID,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
}
fn same_new_car(id: u32, wanted: u64, live: Car, prior: bool) -> bool {
    !prior && !free(id) && id == live.id && live.key == wanted && live.handle != [0, 0]
}
impl Ticket {
    pub(super) fn matches(self, ptr: usize) -> bool {
        read_u32(self.slot)
            .is_some_and(|id| !free(id) && Some(id) == read_u32(ptr + eng::ENTITY_ID))
    }
    pub(super) fn empty(self) -> bool {
        read_u32(self.slot).is_some_and(free)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Gone,
    Protected,
    Empty,
}
trait World {
    fn state(&self, car: Car) -> State;
    fn remove(&self, car: Car) -> bool;
}
fn prune(cars: &mut Vec<Car>, world: &impl World) {
    cars.retain(|&car| world.state(car) != State::Gone)
}
fn can_fit(cars: &[Car], limit: usize, world: &impl World) -> bool {
    cars.len() < limit
        || cars
            .iter()
            .filter(|&&car| world.state(car) != State::Empty)
            .count()
            < limit
}
// Iterate in creation order. Never discard the record of a failed deletion.
fn trim(cars: &mut Vec<Car>, target: usize, world: &impl World) -> usize {
    prune(cars, world);
    let mut count = 0;
    let mut index = 0;
    while cars.len() > target && index < cars.len() {
        let car = cars[index];
        if world.state(car) == State::Empty && world.remove(car) {
            cars.remove(index);
            count += 1;
        } else {
            index += 1;
        }
    }
    count
}

// Native signatures are the Xbox 1.0.2.1 NativeDB (CC BY 4.0) used in nat.rs.
// In particular GET_VEHICLE_TRAILER_VEHICLE writes a two-cell reference.
const TRAILER: u64 = 0x613cf8be307985dc;
const LINKS: [u64; 3] = [0x75a99b7ea928ec77, 0xc0a55e5736330e13, 0x6f01e9e1dd20e629];
const ATTACHED: u64 = 0x40a63f48119529c5;
const PASSENGERS: u64 = 0x8832864da60c0e9a;
const OCCUPANT: u64 = 0x8f49ac9944bf22dd;
const EXISTS: u64 = 0xd1f0e9882bd42914;
const USING: u64 = 0xe5d157829f6b52fe;
struct Scene<'a> {
    g: &'a Game,
    // Valid only within a single deferred call. Never keep pointers in CARS.
    live: HashMap<u32, usize>,
    links: HashSet<Handle>,
    player: Handle,
    delete: usize,
}
fn pair(v: [u64; 4]) -> Handle {
    [v[0], v[1]]
}
fn link_both(set: &mut HashSet<Handle>, a: Handle, b: Handle) {
    if b != [0, 0] {
        set.insert(a);
        set.insert(b);
    }
}
fn identity(g: &Game, ptr: usize) -> Result<Car, String> {
    let id = read_u32(ptr + eng::ENTITY_ID)
        .filter(|&v| !free(v))
        .ok_or("載具編號無效")?;
    let arch = mem::read_u64(ptr + eng::ENTITY_ARCHETYPE).ok_or("載具資料無效")? as usize;
    let key = mem::read_u64(
        arch.checked_add(eng::ARCHETYPE_MODEL_HASH)
            .ok_or("車型無效")?,
    )
    .ok_or("讀不到車型")?;
    Ok(Car {
        id,
        key,
        handle: g.script_ref(ptr)?,
    })
}
fn in_world(p: usize) -> bool {
    read_u32(p + eng::ENTITY_WORLD_SLOT).is_some_and(|s| s & 0xfffe != 0x7ffe)
}
fn current(g: &Game, pool: &HashMap<u32, usize>, car: Car) -> Result<Option<usize>, String> {
    // Re-resolve from the live pool. Generation + model + both reference cells
    // must all match. Never delete using an old address or model name alone.
    if let Some(&p) = pool.get(&car.id) {
        if read_u32(p + eng::ENTITY_ID) != Some(car.id) || !in_world(p) {
            return Err("載具仍在載入".into());
        }
        return Ok((identity(g, p)? == car).then_some(p));
    }
    if unsafe { g.native(EXISTS, &car.handle) }?[0] & 255 != 0 {
        return Err("暫時無法確認載具".into());
    }
    Ok(None)
}
fn links_of(g: &Game, h: Handle, set: &mut HashSet<Handle>) -> Result<(), String> {
    // SAFETY: Only called on a deferred game update with a live vehicle.
    unsafe {
        let mut trailer = [0u64; 2];
        let hit = g.native(TRAILER, &[h[0], h[1], trailer.as_mut_ptr() as u64])?[0] & 255 != 0;
        if hit {
            set.insert(h);
            link_both(set, h, trailer);
        }
        for hash in LINKS {
            link_both(set, h, pair(g.native(hash, &h)?));
        }
        if g.native(ATTACHED, &h)?[0] & 255 != 0 {
            set.insert(h);
        }
    }
    Ok(())
}
fn seats_clear(mut seat: impl FnMut(i32) -> Result<Handle, String>) -> Result<bool, String> {
    // The checked seat getter bounds (seat+1) to 0..15 and handles a
    // missing seat component, including unoccupied, seatless trailers.
    for n in -1..=14 {
        if seat(n)? != [0, 0] {
            return Ok(false);
        }
    }
    Ok(true)
}
impl<'a> Scene<'a> {
    fn scan(g: &'a Game) -> Result<Self, String> {
        let delete = g.eng(Engine::VehicleDelete)?;
        let me = g.script_ref(g.ped().ok_or("請先進入遊戲")?)?;
        let player = pair(unsafe { g.native(USING, &[me[0], me[1], 0]) }?);
        let mut links = HashSet::new();
        let mut live = HashMap::new();
        // Include tow vehicles which the trainer didn't create. A trailer
        // may only be reported on the tractor's side. No unrelated deletes.
        for p in g.pool_live(Engine::VehiclePool)? {
            let id = read_u32(p + eng::ENTITY_ID).ok_or("車輛資料讀取中")?;
            if free(id) {
                continue;
            }
            if live.insert(id, p).is_some() {
                return Err("無法確認車輛編號".into());
            }
            if !in_world(p) {
                continue;
            }
            let h = g.script_ref(p)?;
            links_of(g, h, &mut links)?;
        }
        Ok(Self {
            g,
            live,
            links,
            player,
            delete,
        })
    }
    fn check(&self, car: Car) -> Result<State, String> {
        let Some(_) = current(self.g, &self.live, car)? else {
            return Ok(State::Gone);
        };
        let h = car.handle;
        if self.links.contains(&h) || h == self.player {
            return Ok(State::Protected);
        }
        // SAFETY: hash and argument count checked on this build. An unknown
        // return, absent native, or a passenger in any seat fails closed.
        unsafe {
            if self.g.native(EXISTS, &h)?[0] & 255 == 0
                || self.g.native(PASSENGERS, &h)?[0] as i32 != 0
                || !seats_clear(|seat| {
                    Ok(pair(
                        self.g.native(OCCUPANT, &[h[0], h[1], seat as u32 as u64])?,
                    ))
                })?
            {
                return Ok(State::Protected);
            }
        }
        Ok(State::Empty)
    }
}
impl World for Scene<'_> {
    fn state(&self, car: Car) -> State {
        self.check(car).unwrap_or(State::Protected)
    }
    fn remove(&self, car: Car) -> bool {
        if self.state(car) != State::Empty {
            return false;
        }
        let mut direct = HashSet::new();
        if links_of(self.g, car.handle, &mut direct).is_err() || !direct.is_empty() {
            return false;
        }
        let Ok(Some(p)) = current(self.g, &self.live, car) else {
            return false;
        };
        // SAFETY: same game-thread deletion as the title's original
        // replacement path, only on the revalidated exact unoccupied car.
        let accepted = unsafe {
            // 1.0.2.1 sets AL on enqueue and clears it on duplicate/failure.
            let delete: unsafe extern "win64" fn(usize, u32) -> u8 =
                std::mem::transmute(self.delete);
            delete(p, 0)
        };
        if accepted == 0 {
            return false;
        }
        log(&format!(
            "Fleet08 retire requested id={:08X} model={:016X}",
            car.id, car.key
        ));
        true
    }
}

// A ticket is made after model streaming, immediately before the spawn.
// It is consumed on the deferred update where the exact new vehicle appears.
// All heavy seat/link checks are reserved for eviction and explicit cleanup.
pub(super) fn prepare(g: &Game, spawn: usize) -> Result<Ticket, String> {
    let slot = mailbox(g, spawn)?;
    let limit = capacity(KEEP.load(Ordering::Relaxed), LIMIT.load(Ordering::Relaxed));
    let ticket = Ticket { slot, limit };
    if !ticket.empty() {
        return Err("另有未確認的叫車，已暫停以保護原車".into());
    }
    let mut cars = CARS.lock().unwrap_or_else(|e| e.into_inner());
    if cars.len() >= limit {
        let world = Scene::scan(g)?;
        prune(&mut cars, &world);
        if !can_fit(&cars, limit, &world) {
            return Err("已達上限，請先下車或解除掛接".into());
        }
    }
    Ok(ticket)
}
pub(super) fn finish(
    g: &Game,
    ticket: Ticket,
    ptr: usize,
    key: u64,
    prior: bool,
) -> Result<(), String> {
    let car = identity(g, ptr)?;
    let seen = read_u32(ticket.slot).ok_or("無法確認新車編號")?;
    if !same_new_car(seen, key, car, prior) {
        return Err("略過未確認的新車".into());
    }
    // SAFETY: mailbox validated the aligned, writable game data cell in
    // this loaded image. Use the exact generation, not a blind reset.
    let cell = unsafe { AtomicU32::from_ptr(ticket.slot as *mut u32) };
    if !consume(cell, car.id) {
        return Err("叫車編號已變更，未處理其他車".into());
    }
    let mut cars = CARS.lock().unwrap_or_else(|e| e.into_inner());
    if cars.contains(&car) {
        return Err("已記錄這台車".into());
    }
    // Only retire after successful completion. Recheck after the async wait:
    // someone may have boarded or hitched the oldest car in the meantime.
    let mut retired = 0;
    if cars.len() >= ticket.limit {
        if let Ok(scene) = Scene::scan(g) {
            retired = trim(&mut cars, ticket.limit - 1, &scene);
        }
    }
    cars.push(car);
    let n = cars.len();
    let line = if n > ticket.limit {
        format!("乘坐或掛接狀態改變，已保護車輛 {n} 台")
    } else if retired > 0 {
        format!("已替換 {retired} 台空車，保留 {n}/{}", ticket.limit)
    } else {
        format!("已保留載具 {n}/{}", ticket.limit)
    };
    log(&format!(
        "Fleet08 id={:08X} model={key:016X} {line}",
        car.id
    ));
    knobs::notify(line, n > ticket.limit);
    Ok(())
}
pub(super) fn clear(g: &Game) -> Result<String, String> {
    let mut cars = CARS.lock().unwrap_or_else(|e| e.into_inner());
    if cars.is_empty() {
        return Ok("本次沒有生成車輛".into());
    }
    let scene = Scene::scan(g)?;
    let n = trim(&mut cars, 0, &scene);
    Ok(format!("已清除 {n} 台，保護或待確認 {} 台", cars.len()))
}

#[cfg(test)]
const TEST_TRACTOR_MODEL: u64 = 0x3849_76e3_228f_b145;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[derive(Default)]
    struct Fake {
        occupied: HashSet<u32>,
        linked: HashSet<Handle>,
        deleted: RefCell<Vec<u32>>,
        gone: Vec<Car>,
        blocked: Option<u32>,
    }
    impl World for Fake {
        fn state(&self, c: Car) -> State {
            if self.gone.contains(&c) {
                State::Gone
            } else if self.occupied.contains(&c.id) || self.linked.contains(&c.handle) {
                State::Protected
            } else {
                State::Empty
            }
        }
        fn remove(&self, c: Car) -> bool {
            assert_eq!(self.state(c), State::Empty);
            if self.blocked == Some(c.id) {
                return false;
            }
            self.deleted.borrow_mut().push(c.id);
            true
        }
    }
    fn car(id: u32) -> Car {
        Car {
            id,
            key: 0xf3482f1c2bba4f6f,
            handle: [0x1234567800000000 + id as u64, 5],
        }
    }
    #[test]
    fn duplicate_models_twenty_and_twenty_first() {
        assert_eq!(capacity(true, MAX), 20);
        assert_eq!(capacity(false, MAX), 1);
        let mut cars = (1..=20).map(car).collect::<Vec<_>>();
        let mut scene = Fake::default();
        scene.occupied.insert(1);
        link_both(&mut scene.linked, car(2).handle, car(3).handle);
        assert!(can_fit(&cars, 20, &scene));
        assert!(scene.deleted.borrow().is_empty());
        assert_eq!(trim(&mut cars, 19, &scene), 1);
        cars.push(car(21));
        assert_eq!(cars.len(), 20);
        assert_eq!(*scene.deleted.borrow(), vec![4]);
        assert_eq!(cars[0], car(1));
        assert_eq!(cars.last(), Some(&car(21)));
    }
    #[test]
    fn paired_tractor_and_trailer_both_protected() {
        let mut a = car(3);
        a.key = TEST_TRACTOR_MODEL;
        let mut list = vec![car(1), a, car(5), car(6)];
        let mut s = Fake::default();
        link_both(&mut s.linked, a.handle, car(1).handle);
        link_both(&mut s.linked, car(90).handle, car(5).handle);
        assert_eq!(trim(&mut list, 0, &s), 1);
        assert_eq!(list, vec![car(1), a, car(5)]);
        assert_eq!(*s.deleted.borrow(), vec![6]);
        assert!(!can_fit(&list, 3, &s));
        s.linked.clear();
        assert_eq!(trim(&mut list, 0, &s), 3);
    }
    #[test]
    fn all_protected_then_unoccupied() {
        let mut cars = (1..=20).map(car).collect::<Vec<_>>();
        let mut s = Fake::default();
        s.occupied.extend(1..=20);
        assert!(!can_fit(&cars, 20, &s));
        assert_eq!(trim(&mut cars, 0, &s), 0);
        s.occupied.remove(&9);
        assert!(can_fit(&cars, 20, &s));
        s.occupied.insert(9);
        assert_eq!(trim(&mut cars, 19, &s), 0);
        assert!(s.deleted.borrow().is_empty());
    }
    #[test]
    fn never_reclaim_recycled_identity_or_unknown_vehicle() {
        let mut cars = vec![car(1), car(2), car(3)];
        let s = Fake {
            gone: vec![car(1)],
            blocked: Some(2),
            ..Default::default()
        };
        assert_eq!(trim(&mut cars, 0, &s), 1);
        assert_eq!(*s.deleted.borrow(), vec![3]);
        assert_eq!(cars, vec![car(2)]);
        let mut different = car(2);
        different.handle[1] += 1;
        assert_ne!(different, car(2));
    }
    #[test]
    fn seat_check_includes_driver_last_passenger_and_failed_read() {
        for n in -1..=14 {
            assert!(!seats_clear(|i| Ok(if i == n { [0, 1] } else { [0, 0] })).unwrap());
        }
        assert!(seats_clear(|_| Err("unknown".into())).is_err());
        assert!(seats_clear(|_| Ok([0, 0])).unwrap());
    }
    #[test]
    fn only_current_id_can_be_detached() {
        let a = car(0x17840007);
        let b = car(0x18040007);
        let token = AtomicU32::new(a.id);
        assert!(!consume(&token, b.id));
        assert_eq!(token.load(Ordering::Relaxed), a.id);
        assert!(!same_new_car(a.id, a.key, b, false));
        assert!(!same_new_car(a.id, 77, a, false));
        assert!(!same_new_car(a.id, a.key, a, true));
        assert!(same_new_car(a.id, a.key, a, false));
        assert!(consume(&token, a.id));
        assert!(free(token.load(Ordering::Relaxed)));
        assert!(!consume(&token, a.id));
        assert!(!consume(&token, INVALID));
    }
    #[test]
    fn verify_current_build_or_fail_closed() {
        let mut read = [
            0x8b, 0x0d, 0xbf, 0x14, 0xa8, 3, 0xe8, 0x5a, 0xee, 0xdb, 1, 0x48, 0x85, 0xc0, 0x74,
            0x14, 0x48, 0x89, 0xc1, 0x31, 0xd2, 0xe8, 0x5b, 0x8a, 0x9d, 0xfd, 0x81, 0x0d, 0xa1,
            0x14, 0xa8, 3, 0xff, 0xff, 1, 0,
        ];
        let mut done = [
            0x41, 0x8b, 0xb8, 0x9c, 0, 0, 0, 0x4c, 0x89, 0xc6, 0x89, 0xf9, 0x89, 0x3d, 0xb, 0x12,
            0xa8, 3,
        ];
        let check = |r: &[u8], d: &[u8]| layout(0x3011d30, 0x9ea7e0, r, d);
        assert_eq!(check(&read, &done), Some(0x6a93230));
        done[14] ^= 4;
        assert!(check(&read, &done).is_none());
        done[14] ^= 4;
        for i in [0, 2, 8, 22, 29, 33] {
            read[i] ^= 1;
            assert!(check(&read, &done).is_none());
            read[i] ^= 1;
        }
    }
}

#[cfg(test)]
#[test]
fn garage08_offline_local_image() {
    use super::nat::N;
    use leonida_sites::{engine, natives, pe};
    let Some(path) = std::env::var_os("FLEET08_IMAGE") else {
        return;
    };
    let data = std::fs::read(path).unwrap();
    let info = pe::ImageInfo::parse(&data).unwrap();
    assert_eq!(info.timestamp, 1794606036);
    assert_eq!(info.timestamp, engine::VIPER_TIMESTAMP);
    assert!(info.size_of_image < 256 * 1024 * 1024);
    let mut image = vec![0; info.size_of_image as usize];
    for s in &info.sections {
        let n = s.file_size.min(s.virtual_size) as usize;
        if n == 0 {
            continue;
        }
        let off = s.file_offset as usize;
        let rva = s.rva as usize;
        image[rva..rva + n].copy_from_slice(&data[off..off + n]);
    }
    let base = image.as_ptr() as usize;
    // Offline section reads only. Never load or execute game code.
    let handlers = unsafe { natives::find(base, &info) };
    // Verify the five optional v0.5.9 backport calls against the same
    // offline image as the fleet. No native calls are executed here.
    for n in [
        N::GET_VEHICLE_BODY_HEALTH,
        N::GET_VEHICLE_ENGINE_HEALTH,
        N::GET_VEHICLE_PETROL_TANK_HEALTH,
        N::SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME,
        N::SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME,
    ] {
        assert!(handlers.find(n.hash).is_some(), "missing {}", n.name);
    }
    for h in [TRAILER, ATTACHED, EXISTS, USING, OCCUPANT, PASSENGERS]
        .into_iter()
        .chain(LINKS)
    {
        assert!(handlers.find(h).is_some(), "missing {h:016x}");
    }
    let sites = unsafe { engine::find(base, &info) };
    assert_eq!(sites.get(Engine::VehicleDelete), Some(0x9ea7e0));
    assert!(sites.has(&[
        Engine::EntityMakeRef,
        Engine::VehiclePool,
        Engine::VehiclePlaceOnGround
    ]));
    assert_eq!(
        &image[0x4dd0bd0..0x4dd0bdc],
        &[0x89, 0xc8, 0x25, 0xff, 0xff, 1, 0, 0x3d, 0xff, 0xff, 1, 0]
    );
    let slot = layout(
        0x3011d30,
        sites.get(Engine::VehicleDelete).unwrap(),
        &image[0x3011d6b..0x3011d8f],
        &image[0x3012013..0x3012025],
    )
    .unwrap();
    assert_eq!(slot, 0x6a93230);
    assert_eq!(
        u32::from_le_bytes(image[slot..slot + 4].try_into().unwrap()),
        INVALID
    );
    assert!(info.sections.iter().any(|s| s.name == ".data"
        && s.characteristics & 0x8000_0000 != 0
        && slot >= s.rva as usize
        && slot < (s.rva + s.virtual_size) as usize));
}

#[cfg(test)]
#[test]
fn fleet08_ab_b_replay_filters_ambient_and_uses_exact_game_id() {
    use super::{Request, jobs};
    use crate::place::SpawnWatch;
    // Same form as the game's previous-vehicle cell and the pool ID field,
    // backed only by the fixture in this test process.
    let cell = AtomicU32::new(INVALID);
    let ticket = Ticket {
        slot: cell.as_ptr() as usize,
        limit: MAX,
    };
    let mut entries = Vec::new();
    let mut objects = [[0u32; 48]; 4];
    let expected = [
        0xf3482f1c2bba4f6f,
        TEST_TRACTOR_MODEL,
        0xf3482f1c2bba4f6f,
        0xf3482f1c2bba4f6f,
    ];
    for (i, id) in [
        "work.tools.muckspreader",
        "work.tools.tractor2",
        "work.tools.muckspreader",
        "work.tools.muckspreader",
    ]
    .into_iter()
    .enumerate()
    {
        let Request::Spawn(key) = jobs::request(jobs::lookup(id).unwrap()) else {
            panic!("not a base vehicle")
        };
        assert_eq!(key, expected[i]);
        assert!(ticket.empty(), "next spawn would have deleted previous car");
        let mut seen = Vec::new();
        for ptr in &objects[..i] {
            seen.push((ptr.as_ptr() as usize, [0., 1., 0.], true));
        }
        let watch = SpawnWatch {
            key,
            before: seen.iter().map(|v| v.0).collect(),
            since: 0,
            water: None,
        };
        let mut ambient = [0u32; 48];
        ambient[eng::ENTITY_ID / 4] = 0x4009a;
        seen.push((ambient.as_ptr() as usize, [0., 0.25, 0.], true));
        let generation = 0x440001 + i as u32;
        objects[i][eng::ENTITY_ID / 4] = generation;
        let ptr = objects[i].as_ptr() as usize;
        seen.push((ptr, [0., 6., 0.], true));
        assert!(!ticket.matches(ptr));
        cell.store(generation, Ordering::Release);
        seen.retain(|x| ticket.matches(x.0));
        assert_eq!(watch.pick(&seen, [0.; 3]), Some(ptr));
        let live = Car {
            id: generation,
            key,
            handle: [generation as u64, 1],
        };
        assert!(same_new_car(
            generation,
            key,
            live,
            watch.before.contains(&ptr)
        ));
        assert!(consume(&cell, generation));
        entries.push(live);
    }
    assert!(ticket.empty());
    assert_eq!(entries.len(), 4);
    assert_eq!(entries[2].key, entries[3].key);
    assert_ne!(entries[2].handle, entries[3].handle);
}
