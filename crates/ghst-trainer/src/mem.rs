//! Reads and writes of the own process that fail instead of faulting where nothing is mapped.
//!
//! Modified 2026-11-30 for leonida-trainer: the `mem` module of ProjectLeonida/mandy 17d47959,
//! d3d12/apps/leonida/src/player.rs (GPL-3.0-or-later), as a file of its own; the rest of that file is not used.

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn ReadProcessMemory(
        process: isize,
        address: usize,
        buffer: *mut u8,
        size: usize,
        read: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        process: isize,
        address: usize,
        buffer: *const u8,
        size: usize,
        written: *mut usize,
    ) -> i32;
}

/// Fills `out` from `address`; false when any part is not readable.
pub fn read(address: usize, out: &mut [u8]) -> bool {
    let mut got = 0usize;
    // SAFETY: a read of the own process into a buffer of `out.len()` bytes.
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            address,
            out.as_mut_ptr(),
            out.len(),
            &mut got,
        )
    };
    ok != 0 && got == out.len()
}

pub fn read_vec(address: usize, len: usize) -> Option<Vec<u8>> {
    let mut data = vec![0u8; len];
    read(address, &mut data).then_some(data)
}

pub fn read_u64(address: usize) -> Option<u64> {
    let mut b = [0u8; 8];
    read(address, &mut b).then(|| u64::from_le_bytes(b))
}

/// Writes `data` at `address`; false when any part is not writable.
pub fn write(address: usize, data: &[u8]) -> bool {
    let mut put = 0usize;
    // SAFETY: a write into the own process from a buffer of `data.len()` bytes.
    let ok = unsafe {
        WriteProcessMemory(
            GetCurrentProcess(),
            address,
            data.as_ptr(),
            data.len(),
            &mut put,
        )
    };
    ok != 0 && put == data.len()
}
