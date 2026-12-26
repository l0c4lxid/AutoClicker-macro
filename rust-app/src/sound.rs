use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;
use std::thread;

const ANIME_START_MP3: &[u8] = include_bytes!("../../assets/sounds/anime_start.mp3");
const ANIME_STOP_MP3: &[u8] = include_bytes!("../../assets/sounds/anime_stop.mp3");
const ANIME_EMERGENCY_MP3: &[u8] = include_bytes!("../../assets/sounds/anime_emergency.mp3");

#[derive(Debug, Clone, Copy)]
pub enum SoundEvent {
    Start,
    Stop,
    Emergency,
}

struct AudioRequest {
    event: SoundEvent,
    anime_voice: bool,
    volume: f32,
}

static AUDIO_TX: OnceLock<Sender<AudioRequest>> = OnceLock::new();

fn audio_sender() -> &'static Sender<AudioRequest> {
    AUDIO_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<AudioRequest>();

        thread::spawn(move || {
            // Keep OutputStream alive for the lifetime of the app for zero-latency playback
            let stream_pair = OutputStream::try_default().ok();
            let mut active_sink: Option<Sink> = None;

            while let Ok(req) = rx.recv() {
                if !req.anime_voice {
                    play_classic_beep(req.event);
                    continue;
                }

                let bytes: &'static [u8] = match req.event {
                    SoundEvent::Start => ANIME_START_MP3,
                    SoundEvent::Stop => ANIME_STOP_MP3,
                    SoundEvent::Emergency => ANIME_EMERGENCY_MP3,
                };

                if let Some((_stream, handle)) = stream_pair.as_ref() {
                    // Stop previous sound cleanly so Start -> Stop never overlaps
                    if let Some(prev) = active_sink.take() {
                        prev.stop();
                    }

                    if let Ok(source) = Decoder::new(Cursor::new(bytes)) {
                        if let Ok(sink) = Sink::try_new(handle) {
                            sink.set_volume(req.volume.clamp(0.0, 1.0));
                            sink.append(source);
                            active_sink = Some(sink);
                            continue;
                        }
                    }
                }

                // Fallback to system beep if no audio device is available
                play_classic_beep(req.event);
            }
        });

        tx
    })
}

pub fn play_sound(event: SoundEvent, enabled: bool, anime_voice: bool, volume: f32) {
    if !enabled {
        return;
    }
    let _ = audio_sender().send(AudioRequest {
        event,
        anime_voice,
        volume,
    });
}

fn play_classic_beep(event: SoundEvent) {
    thread::spawn(move || match event {
        SoundEvent::Start => beep_sync(850, 140),
        SoundEvent::Stop => beep_sync(450, 140),
        SoundEvent::Emergency => {
            beep_sync(1000, 90);
            beep_sync(1000, 90);
            beep_sync(1000, 180);
        }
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
