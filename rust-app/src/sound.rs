use std::thread;

pub fn play_beep(freq: u32, duration_ms: u32, enabled: bool) {
    if !enabled {
        return;
    }
    thread::spawn(move || {
        beep_sync(freq, duration_ms);
    });
}

pub fn play_emergency_beep(enabled: bool) {
    if !enabled {
        return;
    }
    thread::spawn(|| {
        beep_sync(1000, 100);
        beep_sync(1000, 100);
        beep_sync(1000, 200);
    });
}

#[cfg(windows)]
fn beep_sync(freq: u32, duration_ms: u32) {
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::Beep(freq, duration_ms);
    }
}

#[cfg(not(windows))]
fn beep_sync(_freq: u32, _duration_ms: u32) {
    use std::io::Write;
    let _ = std::io::stdout().write_all(b"\x07");
    let _ = std::io::stdout().flush();
}
