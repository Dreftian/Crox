#[derive(Debug, Clone, Copy)]
pub enum AudioCue {
    Enable,
    Disable,
    Increase,
    Decrease,
    Execute,
    Error,
}

/// Synthesizes crisp non-blocking audio cues on a background thread using Win32 `Beep`,
/// tuned to Wand's 4 pack characters (Boopie, Melodic, Percussive, Retro).
pub fn play_cue(pack: &str, cue: AudioCue, enabled: bool) {
    if !enabled {
        return;
    }
    let (freq, dur): (u32, u32) = match (pack, cue) {
        ("Melodic", AudioCue::Enable) => (659, 65),
        ("Melodic", AudioCue::Disable) => (392, 65),
        ("Melodic", AudioCue::Increase) => (784, 45),
        ("Melodic", AudioCue::Decrease) => (523, 45),
        ("Melodic", AudioCue::Execute) => (880, 80),
        ("Melodic", AudioCue::Error) => (220, 120),
        ("Percussive", AudioCue::Enable) => (420, 35),
        ("Percussive", AudioCue::Disable) => (240, 35),
        ("Percussive", AudioCue::Execute) => (580, 45),
        ("Percussive", AudioCue::Error) => (160, 90),
        ("Retro", AudioCue::Enable) => (1046, 55),
        ("Retro", AudioCue::Disable) => (330, 65),
        ("Retro", AudioCue::Execute) => (1318, 70),
        ("Retro", AudioCue::Error) => (185, 130),
        (_, AudioCue::Enable) => (740, 50),
        (_, AudioCue::Disable) => (440, 50),
        (_, AudioCue::Increase) => (820, 35),
        (_, AudioCue::Decrease) => (560, 35),
        (_, AudioCue::Execute) => (940, 65),
        (_, AudioCue::Error) => (200, 110),
    };
    #[cfg(windows)]
    {
        extern "system" {
            fn Beep(dwFreq: u32, dwDuration: u32) -> i32;
        }
        std::thread::spawn(move || unsafe {
            Beep(freq, dur);
        });
    }
    #[cfg(not(windows))]
    let _ = (freq, dur);
}