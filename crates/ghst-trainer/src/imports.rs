//! Finds a mapped 64-bit image's import address table slots for a function by name: the slots `keys.rs`
//! rewrites in victory.exe so that the title's input reads go through the trainer. Reads the image through a
//! function, so it is tested on made-up images.

/// A view of a mapped image: `len` bytes at `rva`, `None` where it does not read.
pub trait Image {
    fn bytes(&self, rva: usize, len: usize) -> Option<&[u8]>;
}

impl Image for [u8] {
    fn bytes(&self, rva: usize, len: usize) -> Option<&[u8]> {
        self.get(rva..rva.checked_add(len)?)
    }
}

fn u16_at(image: &(impl Image + ?Sized), rva: usize) -> Option<u16> {
    Some(u16::from_le_bytes(image.bytes(rva, 2)?.try_into().ok()?))
}
fn u32_at(image: &(impl Image + ?Sized), rva: usize) -> Option<u32> {
    Some(u32::from_le_bytes(image.bytes(rva, 4)?.try_into().ok()?))
}
fn u64_at(image: &(impl Image + ?Sized), rva: usize) -> Option<u64> {
    Some(u64::from_le_bytes(image.bytes(rva, 8)?.try_into().ok()?))
}

/// A NUL-terminated name at `rva` (at most 256 bytes).
fn name_at(image: &(impl Image + ?Sized), rva: usize) -> Option<&[u8]> {
    for len in [32usize, 64, 128, 256] {
        if let Some(b) = image.bytes(rva, len)
            && let Some(end) = b.iter().position(|&c| c == 0)
        {
            return Some(&b[..end]);
        }
    }
    None
}

/// The import table's slots (offsets from the image's base) of `function` imported from a DLL `dll` accepts
/// (it gets the DLL's name, lower-cased). Imports by ordinal are not looked at.
pub fn slots(
    image: &(impl Image + ?Sized),
    dll: impl Fn(&str) -> bool,
    function: &str,
) -> Vec<usize> {
    let mut found = Vec::new();
    let Some(nt) = u32_at(image, 0x3C).map(|v| v as usize) else {
        return found;
    };
    if image.bytes(nt, 4) != Some(b"PE\0\0") || u16_at(image, nt + 24) != Some(0x20B) {
        return found;
    }
    // The optional header's data directories start 112 bytes in; the import directory is the second.
    let Some(table) = u32_at(image, nt + 24 + 112 + 8).map(|v| v as usize) else {
        return found;
    };
    if table == 0 {
        return found;
    }
    for d in (0..4096).map(|i| table + i * 20) {
        let (Some(names), Some(name), Some(iat)) = (
            u32_at(image, d),
            u32_at(image, d + 12),
            u32_at(image, d + 16),
        ) else {
            break;
        };
        if name == 0 && iat == 0 {
            break;
        }
        let Some(dll_name) = name_at(image, name as usize) else {
            continue;
        };
        if !dll(&String::from_utf8_lossy(dll_name).to_ascii_lowercase()) {
            continue;
        }
        // The names come from the lookup table; without one, from the address table as it was on disk.
        let lookup = if names != 0 { names } else { iat } as usize;
        for i in 0..65536 {
            let Some(entry) = u64_at(image, lookup + i * 8) else {
                break;
            };
            if entry == 0 {
                break;
            }
            if entry & (1 << 63) != 0 {
                continue;
            }
            if name_at(image, (entry & 0x7FFF_FFFF) as usize + 2) == Some(function.as_bytes()) {
                found.push(iat as usize + i * 8);
            }
        }
    }
    found
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A made-up image with an import directory: (DLL, functions) in order; names from a lookup table when
    /// `lookup`. Gives the image and each function's slot.
    pub(crate) fn image(dlls: &[(&str, &[&str])], lookup: bool) -> (Vec<u8>, Vec<(String, usize)>) {
        let mut b = vec![0u8; 0x4000];
        let nt = 0x80;
        b[0x3C..0x40].copy_from_slice(&(nt as u32).to_le_bytes());
        b[nt..nt + 4].copy_from_slice(b"PE\0\0");
        b[nt + 24..nt + 26].copy_from_slice(&0x20Bu16.to_le_bytes());
        let table = 0x400usize;
        b[nt + 24 + 120..nt + 24 + 124].copy_from_slice(&(table as u32).to_le_bytes());
        let mut free = 0x1000usize;
        let mut slots = Vec::new();
        for (k, (dll, functions)) in dlls.iter().enumerate() {
            let d = table + k * 20;
            let name = free;
            b[name..name + dll.len()].copy_from_slice(dll.as_bytes());
            free += dll.len() + 1;
            free = free.next_multiple_of(8);
            let ilt = free;
            free += (functions.len() + 1) * 8;
            let iat = free;
            free += (functions.len() + 1) * 8;
            for (i, f) in functions.iter().enumerate() {
                let hint = free;
                b[hint + 2..hint + 2 + f.len()].copy_from_slice(f.as_bytes());
                free = (free + 2 + f.len() + 1).next_multiple_of(8);
                b[ilt + i * 8..ilt + i * 8 + 8].copy_from_slice(&(hint as u64).to_le_bytes());
                // Bound: the address table holds addresses, not names.
                b[iat + i * 8..iat + i * 8 + 8]
                    .copy_from_slice(&(0x7FF0_0000_0000u64 + i as u64).to_le_bytes());
                slots.push(((*f).to_owned(), iat + i * 8));
            }
            if !lookup {
                b.copy_within(ilt..ilt + functions.len() * 8, iat);
            }
            b[d..d + 4].copy_from_slice(&(if lookup { ilt as u32 } else { 0 }).to_le_bytes());
            b[d + 12..d + 16].copy_from_slice(&(name as u32).to_le_bytes());
            b[d + 16..d + 20].copy_from_slice(&(iat as u32).to_le_bytes());
        }
        (b, slots)
    }

    fn slot_of(slots: &[(String, usize)], f: &str) -> usize {
        slots.iter().find(|(name, _)| name == f).unwrap().1
    }

    #[test]
    fn a_function_is_found_in_the_dll_named() {
        let dlls: &[(&str, &[&str])] = &[
            ("KERNEL32.dll", &["Sleep", "GetAsyncKeyState"]),
            ("USER32.dll", &["GetForegroundWindow", "GetAsyncKeyState"]),
            ("xinput1_4.dll", &["XInputSetState", "XInputGetState"]),
        ];
        for lookup in [true, false] {
            let (b, s) = image(dlls, lookup);
            let user32 = |d: &str| d == "user32.dll";
            let keys = slots(&b[..], user32, "GetAsyncKeyState");
            // The one from user32, not kernel32's of the same name.
            assert_eq!(keys.len(), 1);
            assert_eq!(
                keys[0],
                s.iter()
                    .filter(|(f, _)| f == "GetAsyncKeyState")
                    .nth(1)
                    .unwrap()
                    .1
            );
            let pads = slots(&b[..], |d: &str| d.starts_with("xinput"), "XInputGetState");
            assert_eq!(pads, [slot_of(&s, "XInputGetState")]);
            assert!(slots(&b[..], user32, "XInputGetState").is_empty());
            assert!(
                slots(&b[..], user32, "GetAsyncKey").is_empty(),
                "whole names only"
            );
        }
    }

    #[test]
    fn what_is_not_an_image_has_no_slots() {
        assert!(slots(&[0u8; 16][..], |_: &str| true, "GetAsyncKeyState").is_empty());
        let (mut b, _) = image(&[("USER32.dll", &["GetAsyncKeyState"])], true);
        b[0x80] = b'X';
        assert!(slots(&b[..], |_: &str| true, "GetAsyncKeyState").is_empty());
        let (b, _) = image(&[], true);
        assert!(slots(&b[..], |_: &str| true, "GetAsyncKeyState").is_empty());
        // Cut short in the middle of the table: what reads is used, nothing panics.
        let (b, _) = image(&[("USER32.dll", &["GetAsyncKeyState"])], true);
        for len in [0x40, 0x81, 0x404, 0x1003, 0x1010] {
            let _ = slots(&b[..len], |_: &str| true, "GetAsyncKeyState");
        }
    }
}
