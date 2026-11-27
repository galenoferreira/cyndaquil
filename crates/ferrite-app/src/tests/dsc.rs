//! Marine DSC (0 4 6): the decoder's turn after APRS, and a call into the event log, the toast and, for a
//! distress alert, the alert screen.

use super::*;
use crate::data::{Pos, Src};
use crate::screens::alert::KINDS;
use ferrite_core::msg::DecoderKind;

/// Man overboard at 51°30' N 0°07' W, 12:34 UTC, from MMSI 235012340 (ITU-R M.493 format 112).
const DISTRESS: [u8; 17] = [112, 112, 23, 50, 12, 34, 0, 110, 15, 13, 0, 0, 7, 12, 34, 100, 127];
/// An individual routine call to 366123450 from 235012340, working channel 72.
const ROUTINE: [u8; 19] = [120, 120, 36, 61, 23, 45, 0, 100, 23, 50, 12, 34, 0, 100, 126, 90, 0, 72, 117];
/// A distress relay by 366123450 for 235012340's alert (man overboard, position unknown).
const RELAY: [u8; 25] = [116, 116, 112, 36, 61, 23, 45, 0, 112, 23, 50, 12, 34, 0, 110, 99, 99, 99, 99, 99, 88, 88, 100, 127, 127];

fn on() -> T {
    let t = T::new();
    t.app.set.dsc_rx = true;
    t
}

#[test]
fn off_by_default_and_off_in_low_power() {
    let mut t = T::new();
    assert!(!t.app.set.dsc_rx, "0 4 6 off by default");
    assert!(!t.app.dsc_wanted());
    t.app.set.dsc_rx = true;
    assert!(t.app.dsc_wanted());
    t.app.lpm |= crate::lpm::LPM_ON; // Low Power Mode on
    assert!(!t.app.dsc_wanted(), "PWR-24: no decoders in Low Power Mode");
    assert_eq!(t.app.decoder_kind(false), DecoderKind::Off);
}

#[test]
fn aprs_keeps_the_decoder_first() {
    let t = T::new();
    assert_eq!(t.app.decoder_kind(false), DecoderKind::Off);
    assert_eq!(t.app.decoder_kind(true), DecoderKind::Afsk);
    t.app.set.dsc_rx = true;
    assert_eq!(t.app.decoder_kind(false), DecoderKind::Dsc);
    assert_eq!(t.app.decoder_kind(true), DecoderKind::Afsk, "APRS first (DEC-18)");
}

#[test]
fn a_routine_call_is_logged_without_an_alert() {
    let mut t = on();
    let e = t.app.dsc_hit(&ROUTINE, 1, 15_652_500).expect("a record");
    assert_eq!((e.src, e.id, e.x, e.slot, e.freq), (Src::Dsc, 235_012_340, 0, 1, 15_652_500));
    assert!(e.unread && e.pos.is_none());
    assert_eq!(e.text.as_bytes(), b"Call to 366123450, ch 72");
    assert!(!matches!(t.app.screen(), Screen::Alert(_)));
}

#[test]
fn a_distress_alert_raises_the_alert_screen() {
    let mut t = on();
    let e = t.app.dsc_hit(&DISTRESS, 0, 15_652_500).expect("a record");
    assert_eq!((e.id, e.x), (235_012_340, 3), "the vessel in distress, category distress");
    assert_eq!(e.text.as_bytes(), b"Distress: person overboard");
    // 51°30' N, 0°07' W in degrees x 1e7.
    assert_eq!(e.pos, Some(Pos { lat: 515_000_000, lon: -1_166_666 }));
    t.wait(100);
    assert!(matches!(t.app.screen(), Screen::Alert(_)));
    let a = *t.app.alert_info;
    assert_eq!(KINDS[a.kind as usize], "DSC DISTRESS");
    assert_eq!(a.event.as_bytes(), b"Person overboard");
    assert_eq!(a.areas.as_bytes(), b"51 30N 000 07W");
    assert_eq!(a.from.as_bytes(), b"MMSI 235012340");
    assert_eq!(a.issued, 12 * 60 + 34, "the position's UTC time");
    assert_eq!((a.slot, a.freq), (0, 15_652_500));
}

#[test]
fn a_relay_names_the_vessel_in_distress() {
    let mut t = on();
    let e = t.app.dsc_hit(&RELAY, 2, 15_652_500).expect("a record");
    assert_eq!((e.id, e.x), (235_012_340, 3));
    assert_eq!(e.text.as_bytes(), b"Relay: person overboard");
    assert!(e.pos.is_none(), "position unknown");
    t.wait(100);
    assert!(matches!(t.app.screen(), Screen::Alert(_)));
    assert_eq!(t.app.alert_info.areas.as_bytes(), b"Position unknown");
}

#[test]
fn nothing_when_off_or_garbled() {
    let mut t = T::new();
    assert!(t.app.dsc_hit(&DISTRESS, 0, 15_652_500).is_none(), "0 4 6 off");
    let mut t = on();
    assert!(t.app.dsc_hit(&[120, 120, 36, 61, 117], 0, 15_652_500).is_none(), "too short");
    assert!(!matches!(t.app.screen(), Screen::Alert(_)));
}