//! Keeps the keys and pad buttons the open menu uses from the title. VIctory reads the keyboard for the title
//! with `GetAsyncKeyState` and pads with `XInputGetState` (`crates/victory-hle/src/modules/gameinput.rs`), both
//! through victory.exe's import table; this rewrites those two slots to functions here, which ask the real
//! ones and then hide what `leonida_menu::withheld_key` and `withheld_pad` name. The DLL's own imports are not
//! changed: the menu's thread still sees the real keys.

/// What the title is told of `vk`: nothing while the menu keeps it.
pub fn key_state(vk: i32, real: i16, withheld: impl Fn(u8) -> bool) -> i16 {
    match u8::try_from(vk) {
        Ok(vk) if withheld(vk) => 0,
        _ => real,
    }
}

/// The pad buttons the title is told of: the menu's taken out.
pub fn pad_buttons(real: u16, withheld: u16) -> u16 {
    real & !withheld
}

/// Whether a DLL name is one XInput is imported from.
pub fn is_xinput(dll: &str) -> bool {
    dll.starts_with("xinput")
}

#[cfg(windows)]
pub use imp::install;

#[cfg(windows)]
mod imp {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
    use windows_sys::Win32::UI::Input::XboxController::XINPUT_STATE;

    use crate::imports::{self, Image};
    use crate::log::line as log;

    type GetAsyncKeyState = unsafe extern "system" fn(i32) -> i16;
    type XInputGetState = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;

    static REAL_KEY: AtomicUsize = AtomicUsize::new(0);
    static REAL_PAD: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "system" fn key(vk: i32) -> i16 {
        // SAFETY: the function the slot held before (set before the slot was rewritten).
        let real = unsafe {
            std::mem::transmute::<usize, GetAsyncKeyState>(REAL_KEY.load(Ordering::Acquire))(vk)
        };
        super::key_state(vk, real, leonida_menu::withheld_key)
    }

    unsafe extern "system" fn pad(slot: u32, state: *mut XINPUT_STATE) -> u32 {
        // SAFETY: as above; the caller's arguments passed on.
        let result = unsafe {
            std::mem::transmute::<usize, XInputGetState>(REAL_PAD.load(Ordering::Acquire))(
                slot, state,
            )
        };
        if result == 0 && !state.is_null() {
            // SAFETY: the state the real function just filled.
            unsafe {
                let buttons = &mut (*state).Gamepad.wButtons;
                *buttons = super::pad_buttons(*buttons, leonida_menu::withheld_pad());
            }
        }
        result
    }

    /// The process's executable, as mapped.
    struct Mapped {
        base: usize,
        size: usize,
    }

    impl Image for Mapped {
        fn bytes(&self, rva: usize, len: usize) -> Option<&[u8]> {
            (rva.checked_add(len)? <= self.size)
                // SAFETY: inside the executable's mapped image, whose headers gave the size; it stays mapped.
                .then(|| unsafe { std::slice::from_raw_parts((self.base + rva) as *const u8, len) })
        }
    }

    /// Points `slot` at `to`; what it held, `None` when it could not be written.
    ///
    /// # Safety
    /// `slot` is an import address table slot of the mapped executable.
    unsafe fn swap(slot: usize, to: usize) -> Option<usize> {
        let mut old = 0;
        // SAFETY: changing the protection of the eight bytes of the slot only, restored below.
        if unsafe { VirtualProtect(slot as *const _, 8, PAGE_READWRITE, &mut old) } == 0 {
            return None;
        }
        // SAFETY: an aligned slot of the table, now writable.
        let was = unsafe {
            (slot as *const AtomicUsize)
                .as_ref()?
                .swap(to, Ordering::AcqRel)
        };
        let mut ignored = 0;
        // SAFETY: as above.
        unsafe { VirtualProtect(slot as *const _, 8, old, &mut ignored) };
        Some(was)
    }

    /// Rewrites victory.exe's `user32!GetAsyncKeyState` and `xinput*!XInputGetState` slots; logs what it did.
    pub fn install() {
        // SAFETY: the process's executable; null asks for it.
        let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
        // SAFETY: the executable's first page, its headers, mapped while the process runs.
        let headers = unsafe {
            std::slice::from_raw_parts(base as *const u8, leonida_sites::pe::HEADERS_LEN)
        };
        let Some(info) = leonida_sites::pe::ImageInfo::parse(headers) else {
            log("keys: the executable's headers do not read; the title still sees the menu's keys");
            return;
        };
        let image = Mapped {
            base,
            size: info.size_of_image as usize,
        };
        for (what, dll, function, ours, real) in [
            (
                "keyboard",
                (|d: &str| d == "user32.dll") as fn(&str) -> bool,
                "GetAsyncKeyState",
                key as GetAsyncKeyState as usize,
                &REAL_KEY,
            ),
            (
                "pads",
                super::is_xinput as fn(&str) -> bool,
                "XInputGetState",
                pad as XInputGetState as usize,
                &REAL_PAD,
            ),
        ] {
            let slots = imports::slots(&image, dll, function);
            if slots.is_empty() {
                log(&format!(
                    "keys: the host program imports no {function}; the title still sees the menu's {what} input"
                ));
                continue;
            }
            let mut done = 0;
            for rva in &slots {
                let slot = base + rva;
                // SAFETY: a slot of the executable's import table, bound before any of our code ran.
                let now = unsafe { (slot as *const usize).read_volatile() };
                // The first slot's function is the real one; a slot that holds another is left alone.
                let first = real
                    .compare_exchange(0, now, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok();
                // SAFETY: as above.
                if (first || real.load(Ordering::Acquire) == now)
                    && unsafe { swap(slot, ours) }.is_some()
                {
                    done += 1;
                }
            }
            log(&format!(
                "keys: {done} of {} {function} imports of the host program go through the trainer",
                slots.len()
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_withheld_key_reads_as_up() {
        let menu = |vk: u8| vk == 0x26 || vk == 0x0D;
        assert_eq!(key_state(0x26, i16::MIN, menu), 0);
        assert_eq!(key_state(0x0D, 1, menu), 0);
        assert_eq!(key_state(0x41, i16::MIN, menu), i16::MIN, "other keys pass");
        assert_eq!(
            key_state(0x26, i16::MIN, |_| false),
            i16::MIN,
            "nothing kept while closed"
        );
        // Not a virtual key: passed on as it is.
        assert_eq!(key_state(0x126, 5, |_| true), 5);
        assert_eq!(key_state(-1, 5, |_| true), 5);
    }

    #[test]
    fn the_menus_pad_buttons_are_taken_out() {
        let menu = leonida_menu::input::PAD_MENU;
        let a_and_x = leonida_menu::input::PAD_A | 0x4000;
        assert_eq!(pad_buttons(a_and_x, menu), 0x4000);
        assert_eq!(pad_buttons(a_and_x, 0), a_and_x);
        assert_eq!(pad_buttons(0xFFFF, menu) & menu, 0);
        assert!(
            is_xinput("xinput1_4.dll") && is_xinput("xinput9_1_0.dll") && !is_xinput("user32.dll")
        );
    }

    /// The menu's state machine as the hooks see it: open, the keys it uses are kept until they are let go
    /// after it closes; the title then sees them again.
    #[test]
    fn keys_are_kept_while_open_and_until_let_go() {
        use leonida_menu::input::{VK_DOWN, VK_F4, VK_RETURN, Withheld, withheld};
        let mut w = Withheld::default();
        let mask = w.update(false, |_| false);
        assert_eq!(
            key_state(i32::from(VK_DOWN), i16::MIN, |vk| withheld(mask, vk)),
            i16::MIN
        );
        let mask = w.update(true, |_| false);
        for vk in [VK_DOWN, VK_RETURN, VK_F4] {
            assert_eq!(
                key_state(i32::from(vk), i16::MIN, |k| withheld(mask, k)),
                0,
                "{vk:#x}"
            );
        }
        assert_eq!(
            key_state(0x57, i16::MIN, |k| withheld(mask, k)),
            i16::MIN,
            "W still moves"
        );
        // Closed with Enter still held: kept until let go.
        let mask = w.update(false, |vk| vk == VK_RETURN);
        assert_eq!(
            key_state(i32::from(VK_RETURN), i16::MIN, |k| withheld(mask, k)),
            0
        );
        let mask = w.update(false, |_| false);
        assert_eq!(
            key_state(i32::from(VK_RETURN), i16::MIN, |k| withheld(mask, k)),
            i16::MIN
        );
    }
}
