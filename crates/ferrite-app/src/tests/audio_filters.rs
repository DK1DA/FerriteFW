//! 0 8 8 6 to 0 8 8 9, the BK4829's voice filters (SND-15, ferrite#377): on by default; a change tells the Radio
//! task; stored at the record's end. The CTCSS/DCS rule is the chip's (`ferrite_radio::chip`).

use super::*;
use ferrite_core::msg::AudioFilters;

/// SND-15: every filter on by default, as stock; start-up sends them; each change sends all four.
#[test]
fn snd_15_a_change_tells_the_radio() {
    let mut t = T::new();
    t.app.radio.tx_built = true;
    assert_eq!(t.app.set.audio_filters(), AudioFilters::STOCK, "on by default");
    let mut a = App::new(crate::tests::set(), crate::tests::alert());
    let mut start = Vec::new();
    while let Some(c) = a.pop_cmd() {
        start.push(c);
    }
    assert!(start.contains(&RadioCmd::AudioFilters(AudioFilters::STOCK)), "sent at start-up");
    let off = |n: u8| AudioFilters { tx_hpf: n < 1, preemph: n < 2, rx_hpf: n < 3, deemph: n < 4 };
    for n in 1..=4u8 {
        t.cmds();
        assert!(crate::screens::groups::change(&mut t.app, &[8, 8, 5 + n], 1));
        assert!(t.cmds().contains(&RadioCmd::AudioFilters(off(n))), "0 8 8 {}", 5 + n);
    }
    let mut b = ferrite_ui::text::Buf::<24>::new();
    crate::screens::groups::wired(&t.app, &Device::default(), &[8, 8, 9], &mut b);
    assert_eq!(b.as_bytes(), b"Off");
}
