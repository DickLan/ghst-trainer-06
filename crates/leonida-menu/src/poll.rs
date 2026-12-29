//! What is held on the host: the menu's keys (with one of this process's
//! windows in front) and the XInput pads.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetPropW, GetWindowThreadProcessId, HHOOK, MSG, PM_REMOVE,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_GETMESSAGE, WM_KEYDOWN,
};

use crate::input::{KEYS, VK_CLEAR, VK_HOME, VK_LEFT, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_RIGHT};
use crate::model::Input;

/// Whether the window in front is one of this process's.
pub fn focused() -> bool {
    let mut process = 0;
    // SAFETY: plain queries; a null window gives process 0.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
        process == GetCurrentProcessId()
    }
}

const VODKA_SETTINGS_INPUT: windows_sys::core::PCWSTR = windows_sys::core::w!("VodkaSettingsOwnsInput");

fn settings_claimed_window(window: windows_sys::Win32::Foundation::HWND) -> bool {
    // SAFETY: reads only the named property, which VODKA sets on its own window.
    unsafe { !window.is_null() && !GetPropW(window, VODKA_SETTINGS_INPUT).is_null() }
}

pub(super) fn vodka_settings_claims_input() -> bool {
    // SAFETY: a plain query of the foreground window.
    settings_claimed_window(unsafe { GetForegroundWindow() })
}

pub(super) fn settings_holds_input(claimed: bool, blocked: bool, held: bool) -> bool {
    claimed || (blocked && held)
}

/// Whether virtual key `vk` is down.
pub fn down(vk: u8) -> bool {
    // SAFETY: a plain query.
    unsafe { GetAsyncKeyState(i32::from(vk)) < 0 }
}

/// The menu's keys that are down.
pub fn held_keys(nav: &Navigation) -> impl Iterator<Item = u8> + '_ {
    KEYS.iter()
        .map(|(vk, _)| *vk)
        .chain([crate::input::VK_F5, crate::input::VK_SHIFT])
        .filter(|&vk| nav.poll_key(vk) && down(vk))
}

// GetAsyncKeyState cannot distinguish keypad navigation from the separate
// arrow cluster. Use the initial, non-repeated presses for just these keys.
fn routed(vk: u8) -> bool {
    matches!(
        vk,
        VK_LEFT | VK_CLEAR | VK_RIGHT | VK_NUMPAD4 | VK_NUMPAD5 | VK_NUMPAD6 | VK_HOME
    )
}

pub(super) fn navigation_press(vk: u8, flags: u32) -> Option<Input> {
    if !routed(vk) || flags & (1 << 30 | 1 << 31) != 0 {
        return None;
    }
    let scan = (flags >> 16) & 0xff;
    let extended = flags & (1 << 24) != 0;
    if vk == VK_HOME {
        // Num7 with Num Lock off must not toggle ordering.
        return extended.then_some(Input::Sort);
    }
    let key = match (extended, scan) {
        (false, 0x4b) => VK_NUMPAD4,
        (false, 0x4c) => VK_NUMPAD5,
        (false, 0x4d) => VK_NUMPAD6,
        (true, 0x4b) => VK_LEFT,
        (true, 0x4d) => VK_RIGHT,
        _ => vk,
    };
    KEYS.iter()
        .find(|(k, _)| *k == key)
        .map(|(_, input)| *input)
}

// Contains menu actions only, never text. Reset on close, focus change or
// shortcut capture. A short tap between samples still gets exactly one action.
static PRESSES: Mutex<(usize, VecDeque<Input>)> = Mutex::new((0, VecDeque::new()));

unsafe extern "system" fn game_message(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 && wp == PM_REMOVE as usize && lp != 0 {
        // SAFETY: WH_GETMESSAGE supplies a valid MSG for this callback only.
        let msg = unsafe { &*(lp as *const MSG) };
        if msg.message == WM_KEYDOWN
            && let Ok(vk) = u8::try_from(msg.wParam)
            && let Some(action) = navigation_press(vk, msg.lParam as u32)
        {
            let mut q = PRESSES.lock().unwrap_or_else(|e| e.into_inner());
            if q.0 != 0 && q.0 == msg.hwnd as usize && q.1.len() < 8 {
                q.1.push_back(action);
            }
        }
    }
    // SAFETY: forward every message unchanged, including negative codes.
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wp, lp) }
}

#[derive(Default)]
pub struct Navigation {
    window: usize,
    handle: HHOOK,
    reported: bool,
}

impl Navigation {
    pub fn sync(&mut self, active: bool) {
        // SAFETY: query only. The process and thread are checked before use.
        self.bind(if active {
            (unsafe { GetForegroundWindow() }) as usize
        } else {
            0
        });
    }

    fn bind(&mut self, window: usize) {
        if self.window == window {
            return;
        }
        {
            let mut q = PRESSES.lock().unwrap_or_else(|e| e.into_inner());
            q.0 = 0;
            q.1.clear();
        }
        if !self.handle.is_null() {
            // SAFETY: owned by this menu instance and removed once.
            unsafe { UnhookWindowsHookEx(self.handle) };
            self.handle = std::ptr::null_mut();
        }
        self.window = 0;
        if window == 0 {
            return;
        }
        let mut pid = 0;
        // SAFETY: never install for another process or thread id zero (global).
        unsafe {
            let tid = GetWindowThreadProcessId(window as _, &mut pid);
            if tid == 0 || pid != GetCurrentProcessId() {
                return;
            }
            self.window = window;
            self.handle =
                SetWindowsHookExW(WH_GETMESSAGE, Some(game_message), std::ptr::null_mut(), tid);
        }
        if self.handle.is_null() {
            crate::knobs::log("menu input=v3: physical navigation unavailable, using virtual keys");
        } else {
            PRESSES.lock().unwrap_or_else(|e| e.into_inner()).0 = window;
            if !self.reported {
                crate::knobs::log("menu input=v3: physical keypad navigation active");
                self.reported = true;
            }
        }
    }

    fn poll_key(&self, vk: u8) -> bool {
        self.handle.is_null() || !routed(vk)
    }

    pub fn take(&self) -> Option<Input> {
        if self.handle.is_null() {
            return None;
        }
        PRESSES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .1
            .pop_front()
    }
}

impl Drop for Navigation {
    fn drop(&mut self) {
        self.bind(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_MESSAGE, PeekMessageW, PostMessageW,
    };

    #[test]
    fn vodka_settings_claims_input_through_release() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{RemovePropW, SetPropW};
        let window = unsafe {
            CreateWindowExW(0, windows_sys::core::w!("STATIC"), std::ptr::null(), 0,
                0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), std::ptr::null_mut(),
                std::ptr::null())
        };
        assert!(!window.is_null());
        assert!(!settings_claimed_window(window));
        assert_ne!(unsafe { SetPropW(window, VODKA_SETTINGS_INPUT, window) }, 0);
        assert!(settings_holds_input(settings_claimed_window(window), false, false));
        unsafe { RemovePropW(window, VODKA_SETTINGS_INPUT); DestroyWindow(window); }
        assert!(settings_holds_input(false, true, true));
        assert!(!settings_holds_input(false, true, false));
        assert!(!settings_holds_input(false, false, true));
    }

    #[test]
    fn numlock_aliases_not_tabs_and_only_initial_press_counts() {
        assert_eq!(navigation_press(VK_HOME, 0x01470001), Some(Input::Sort));
        assert_eq!(navigation_press(VK_HOME, 0x00470001), None);
        for (vk, scan, want) in [
            (VK_NUMPAD4, 0x4b, Input::Back),
            (VK_NUMPAD5, 0x4c, Input::Select),
            (VK_NUMPAD6, 0x4d, Input::Select),
            (VK_LEFT, 0x4b, Input::Back),
            (VK_CLEAR, 0x4c, Input::Select),
            (VK_RIGHT, 0x4d, Input::Select),
            (VK_LEFT, 0x14b, Input::TabPrev),
            (VK_RIGHT, 0x14d, Input::TabNext),
        ] {
            assert_eq!(navigation_press(vk, scan << 16 | 1), Some(want));
            assert_eq!(navigation_press(vk, scan << 16 | 1 << 30), None);
            assert_eq!(navigation_press(vk, scan << 16 | 1 << 31), None);
        }
        for vk in *b"WASD456" {
            assert_eq!(navigation_press(vk, 0x4b << 16), None);
        }
        for vk in [0x21, 0x22, 0x6b, 0x6d, 0x10, 0x09, 0x67, 0x69] {
            assert!(!routed(vk));
        }
    }

    #[test]
    fn message_only_window_delivers_taps_once_and_discards_on_close() {
        // A private message queue, no focus, input synthesis or visible window.
        // SAFETY: this test creates and destroys the message-only HWND on its own thread.
        unsafe {
            let w = CreateWindowExW(
                0,
                windows_sys::w!("STATIC"),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!w.is_null());
            let mut nav = Navigation::default();
            nav.bind(w as usize);
            assert!(!nav.handle.is_null());
            for vk in [
                VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_LEFT, VK_CLEAR, VK_RIGHT,
            ] {
                assert!(!nav.poll_key(vk));
            }
            let event = |vk: u8, flags: isize| {
                assert_ne!(PostMessageW(w, WM_KEYDOWN, vk as usize, flags), 0);
                let mut msg = MSG::default();
                assert_ne!(
                    PeekMessageW(&mut msg, w, WM_KEYDOWN, WM_KEYDOWN, PM_REMOVE),
                    0
                );
                assert_eq!((msg.wParam, msg.lParam), (vk as usize, flags));
            };
            event(VK_LEFT, 0x004b0001);
            event(VK_LEFT, 0x404b0001);
            event(VK_CLEAR, 0x004c0001);
            event(VK_RIGHT, 0x004d0001);
            event(VK_RIGHT, 0x014d0001);
            event(VK_LEFT, 0x014b0001);
            for want in [
                Input::Back,
                Input::Select,
                Input::Select,
                Input::TabNext,
                Input::TabPrev,
            ] {
                assert_eq!(nav.take(), Some(want));
            }
            assert_eq!(nav.take(), None);
            event(VK_LEFT, 0x004b0001);
            nav.sync(false);
            assert!(nav.poll_key(VK_LEFT));
            nav.bind(w as usize);
            assert_eq!(nav.take(), None);
            drop(nav);
            assert_ne!(DestroyWindow(w), 0);
        }
    }
}

/// Asking XInput about an empty slot is slow: looked at again this often.
const EMPTY_RECHECK: Duration = Duration::from_secs(1);

/// The pads' buttons, all slots together.
#[derive(Default)]
pub struct Pads {
    empty_until: [Option<Instant>; 4],
}

impl Pads {
    pub fn buttons(&mut self) -> u16 {
        let mut all = 0;
        for slot in 0..4 {
            if self.empty_until[slot].is_some_and(|t| Instant::now() < t) {
                continue;
            }
            let mut state: XINPUT_STATE = XINPUT_STATE::default();
            // SAFETY: room for the state.
            if unsafe { XInputGetState(slot as u32, &mut state) } != 0 {
                self.empty_until[slot] = Some(Instant::now() + EMPTY_RECHECK);
                continue;
            }
            all |= state.Gamepad.wButtons;
        }
        all
    }
}
