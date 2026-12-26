use std::thread;
use std::time::Duration;

#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, mouse_event, GetAsyncKeyState, MapVirtualKeyW, SendInput, VkKeyScanW, INPUT,
    INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    MAPVK_VK_TO_VSC, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEINPUT, VK_ESCAPE,
    VK_F1, VK_F10, VK_F11, VK_F12, VK_F2, VK_F3, VK_F4, VK_F5, VK_F6, VK_F7, VK_F8, VK_F9,
    VK_MBUTTON, VK_MENU, VK_PAUSE, VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB, VK_XBUTTON1,
    VK_XBUTTON2, VK_BACK, VK_CONTROL,
};

pub fn perform_mouse_click(click_type: &str, hold_duration: Duration, use_sendinput: bool) {
    #[cfg(windows)]
    {
        let (down_flag, up_flag) = match click_type {
            "Right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
            "Middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
            _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        };

        if use_sendinput {
            let input_down = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: down_flag,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let input_up = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: up_flag,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            unsafe {
                SendInput(1, &input_down, std::mem::size_of::<INPUT>() as i32);
            }
            thread::sleep(hold_duration);
            unsafe {
                SendInput(1, &input_up, std::mem::size_of::<INPUT>() as i32);
            }
        } else {
            unsafe {
                mouse_event(down_flag, 0, 0, 0, 0);
            }
            thread::sleep(hold_duration);
            unsafe {
                mouse_event(up_flag, 0, 0, 0, 0);
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let _ = use_sendinput;
        let btn = match click_type {
            "Right" => "3",
            "Middle" => "2",
            _ => "1",
        };
        let delay_ms = hold_duration.as_millis().to_string();
        let ydotool_ok = std::process::Command::new("ydotool")
            .args(["click", btn, "--delay", &delay_ms])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if !ydotool_ok {
            let _ = std::process::Command::new("xdotool")
                .args(["mousedown", btn])
                .status();
            thread::sleep(hold_duration);
            let _ = std::process::Command::new("xdotool")
                .args(["mouseup", btn])
                .status();
        }
    }
}

pub fn perform_key_press(key_str: &str, hold_duration: Duration, use_sendinput: bool) {
    #[cfg(windows)]
    {
        let Some(vk) = key_name_to_vk(key_str) else {
            return;
        };

        if use_sendinput {
            let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16 };
            let (flags_down, flags_up) = if scan != 0 {
                (KEYEVENTF_SCANCODE, KEYEVENTF_SCANCODE | KEYEVENTF_KEYUP)
            } else {
                (0, KEYEVENTF_KEYUP)
            };

            let input_down = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: if scan != 0 { 0 } else { vk as u16 },
                        wScan: scan,
                        dwFlags: flags_down,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let input_up = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: if scan != 0 { 0 } else { vk as u16 },
                        wScan: scan,
                        dwFlags: flags_up,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            unsafe {
                SendInput(1, &input_down, std::mem::size_of::<INPUT>() as i32);
            }
            thread::sleep(hold_duration);
            unsafe {
                SendInput(1, &input_up, std::mem::size_of::<INPUT>() as i32);
            }
        } else {
            unsafe {
                keybd_event(vk as u8, 0, 0, 0);
            }
            thread::sleep(hold_duration);
            unsafe {
                keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let _ = use_sendinput;
        let mapped = match key_str.trim().to_lowercase().as_str() {
            "space" | "spasi" => "space".to_string(),
            "enter" | "return" => "Return".to_string(),
            "tab" => "Tab".to_string(),
            "backspace" => "BackSpace".to_string(),
            "esc" | "escape" => "Escape".to_string(),
            "shift" => "Shift_L".to_string(),
            "ctrl" | "control" => "Control_L".to_string(),
            "alt" => "Alt_L".to_string(),
            other => other.to_string(),
        };
        let _ = std::process::Command::new("xdotool")
            .args(["keydown", &mapped])
            .status();
        thread::sleep(hold_duration);
        let _ = std::process::Command::new("xdotool")
            .args(["keyup", &mapped])
            .status();
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (key_str, hold_duration, use_sendinput);
    }
}

#[cfg(windows)]
pub fn key_name_to_vk(key_str: &str) -> Option<i32> {
    let clean = key_str.trim().to_lowercase();
    match clean.as_str() {
        "space" | "spasi" => Some(VK_SPACE as i32),
        "enter" | "return" => Some(VK_RETURN as i32),
        "tab" => Some(VK_TAB as i32),
        "backspace" => Some(VK_BACK as i32),
        "esc" | "escape" => Some(VK_ESCAPE as i32),
        "shift" => Some(VK_SHIFT as i32),
        "ctrl" | "control" => Some(VK_CONTROL as i32),
        "alt" => Some(VK_MENU as i32),
        "pause" | "pause/break" => Some(VK_PAUSE as i32),
        "f1" => Some(VK_F1 as i32),
        "f2" => Some(VK_F2 as i32),
        "f3" => Some(VK_F3 as i32),
        "f4" => Some(VK_F4 as i32),
        "f5" => Some(VK_F5 as i32),
        "f6" => Some(VK_F6 as i32),
        "f7" => Some(VK_F7 as i32),
        "f8" => Some(VK_F8 as i32),
        "f9" => Some(VK_F9 as i32),
        "f10" => Some(VK_F10 as i32),
        "f11" => Some(VK_F11 as i32),
        "f12" => Some(VK_F12 as i32),
        _ => {
            let mut chars = clean.chars();
            if let (Some(ch), None) = (chars.next(), chars.next()) {
                let res = unsafe { VkKeyScanW(ch as u16) };
                if res == -1 {
                    None
                } else {
                    Some((res & 0xFF) as i32)
                }
            } else {
                None
            }
        }
    }
}

#[cfg(windows)]
pub fn hotkey_to_vks(hotkey: &str) -> Vec<i32> {
    match hotkey.trim() {
        "Mouse Side (X1/X2)" => vec![VK_XBUTTON1 as i32, VK_XBUTTON2 as i32],
        "Middle Mouse" => vec![VK_MBUTTON as i32],
        other => key_name_to_vk(other).into_iter().collect(),
    }
}

#[cfg(windows)]
pub fn is_vk_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
pub fn hotkey_to_vks(_hotkey: &str) -> Vec<i32> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn is_vk_down(_vk: i32) -> bool {
    false
}
