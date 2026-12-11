//! SAFE-8.4 (decision 547): where the radio was when the watchdog ran out. The firmware keeps four bytes in RAM the
//! start-up code doesn't clear, written as it goes: the thread task being run and its step, the interrupt executor
//! running (if any), and the Radio task's step. A hang's restart reads them back, and the readback's `restart` line
//! and the cable log name them: `at=ui.draw irq=radio radio=decoders`.
//!
//! The bytes, low to high: [`THREAD`], [`STEP`], [`IRQ`], [`RADIO`]. Each is written alone (a byte store), so a task
//! never overwrites another's byte.

/// Byte 0: the thread-mode task last marked as running (0: between polls).
pub const THREAD: usize = 0;
/// Byte 1: that task's step.
pub const STEP: usize = 1;
/// Byte 2: the interrupt executor running (0: none).
pub const IRQ: usize = 2;
/// Byte 3: the Radio task's step (0: waiting).
pub const RADIO: usize = 3;

/// The thread-mode tasks (byte 0).
pub mod task {
    pub const NONE: u8 = 0;
    pub const UI: u8 = 1;
    pub const STORAGE: u8 = 2;
    pub const LINK: u8 = 3;
    pub const GPS: u8 = 4;
}

/// The UI task's steps (byte 1 with [`task::UI`]): its pass's sections in order, then the input, `App::tick` and
/// satellite prediction. The other thread tasks use [`WAIT`] and [`WORK`].
pub mod ui {
    pub const WAIT: u8 = 0;
    /// The cable and Bluetooth ports in, the battery.
    pub const PORTS: u8 = 1;
    /// The link's requests.
    pub const LINK: u8 = 2;
    /// APRS and the decoders' events.
    pub const APRS: u8 = 3;
    /// The Radio task's commands and the store.
    pub const STORE: u8 = 4;
    pub const GPS: u8 = 5;
    /// The clock and drawing.
    pub const DRAW: u8 = 6;
    /// The lights and the next pass's time.
    pub const LIGHTS: u8 = 7;
    /// A key, the knob or an alert.
    pub const INPUT: u8 = 8;
    /// `App::tick`.
    pub const TICK: u8 = 9;
    /// Satellite pass prediction (SAT-6).
    pub const SAT: u8 = 10;
    /// SAFE-8.5: a clock switch waiting for its timer tick (`hal::clock::set_tree`).
    pub const CLOCK: u8 = 11;
    /// SAFE-8.5: a clock switch at a step: this plus the step's number (`clocktree::Step as u8`).
    pub const CLOCK_STEP: u8 = 12;
}

/// A thread task waiting, or at work (byte 1 for storage, link and GPS).
pub const WAIT: u8 = 0;
pub const WORK: u8 = 1;

/// The interrupt executors (byte 2).
pub mod irq {
    pub const NONE: u8 = 0;
    pub const RADIO: u8 = 1;
    pub const DSP: u8 = 2;
    pub const INPUT: u8 = 3;
}

/// The Radio task's steps (byte 3).
pub mod radio {
    pub const WAIT: u8 = 0;
    pub const CMD: u8 = 1;
    pub const TICK: u8 = 2;
    pub const HF: u8 = 3;
    pub const SAT: u8 = 4;
    pub const ACARS: u8 = 5;
    pub const XB: u8 = 6;
    pub const TX: u8 = 7;
    pub const SCOPE: u8 = 8;
    pub const COUNTER: u8 = 9;
    pub const TSEARCH: u8 = 10;
    /// Each chip's squelch and tone read (the tick's part 1).
    pub const SQUELCH: u8 = 11;
    /// SAME, the pager and DTMF heard.
    pub const DECODERS: u8 = 12;
    pub const SCAN: u8 = 13;
    pub const WATCH: u8 = 14;
    /// The chip to listen on, tuned.
    pub const PATH: u8 = 15;
    pub const AUDIO: u8 = 16;
    /// The snapshot, and Battery Save's changes applied.
    pub const APPLY: u8 = 17;
    /// Battery Save asleep.
    pub const SLEEP: u8 = 18;
}

const TASKS: &str = "-\0ui\0storage\0link\0gps\0";
// SAFE-8.5: from clock.autostep on, `clocktree::Step` in its declared order
const UI_STEPS: &str = "\
    wait\0ports\0link\0aprs\0store\0gps\0draw\0lights\0input\0tick\0sat\0clock.tick\0clock.autostep\0\
    clock.crystal\0clock.apb\0clock.plloff\0clock.dividers\0clock.pllconfig\0clock.lock\0clock.pll\0\
    clock.autostepoff\0";
const WORK_STEPS: &str = "wait\0work\0";
const IRQS: &str = "-\0radio\0dsp\0input\0";
const RADIO_STEPS: &str = "\
    wait\0cmd\0tick\0hf\0sat\0acars\0xb\0tx\0scope\0counter\0tsearch\0squelch\0decoders\0scan\0watch\0\
    path\0audio\0apply\0sleep\0";

/// The names are NUL-ended lists (`strtab::nth`), not tables of slices.
fn name(names: &'static str, i: u8) -> &'static str {
    crate::strtab::nth(names, i as usize).unwrap_or("?")
}

/// A UI step's name (SAFE-8.5: the readback's `clock_stuck`).
pub fn ui_step(i: u8) -> &'static str {
    name(UI_STEPS, i)
}

/// The four bytes by name: the thread task, its step, the interrupt executor and the Radio task's step ("?" for a
/// value no build writes).
pub fn names(marks: u32) -> [&'static str; 4] {
    let b = marks.to_le_bytes();
    let steps = match b[THREAD] {
        task::UI => UI_STEPS,
        task::NONE => "-\0",
        _ => WORK_STEPS,
    };
    let step = if b[THREAD] == task::NONE { "-" } else { name(steps, b[STEP]) };
    [name(TASKS, b[THREAD]), step, name(IRQS, b[IRQ]), name(RADIO_STEPS, b[RADIO])]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks(t: u8, s: u8, i: u8, r: u8) -> u32 {
        u32::from_le_bytes([t, s, i, r])
    }

    /// SAFE-8.4: each byte names its part; unknown values read "?".
    #[test]
    fn hang_marks_name_where_it_was() {
        assert_eq!(names(marks(task::UI, ui::DRAW, irq::RADIO, radio::DECODERS)), ["ui", "draw", "radio", "decoders"]);
        assert_eq!(names(marks(task::STORAGE, WORK, irq::NONE, radio::WAIT)), ["storage", "work", "-", "wait"]);
        assert_eq!(names(marks(task::NONE, 3, irq::DSP, radio::SLEEP)), ["-", "-", "dsp", "sleep"]);
        assert_eq!(names(marks(9, 9, 9, 99)), ["?", "?", "?", "?"]);
        assert_eq!(names(0), ["-", "-", "-", "wait"]);
        assert_eq!(crate::strtab::items(RADIO_STEPS).count(), radio::SLEEP as usize + 1);
        assert_eq!(crate::strtab::items(UI_STEPS).count(), ui::CLOCK_STEP as usize + 9);
        assert_eq!(names(marks(task::UI, ui::CLOCK_STEP + 1, 0, 0))[1], "clock.crystal");
    }
}
