//! Marine DSC (0 4 6; roadmap 6c): when the DSP task's decoder runs DSC, and what a decoded call becomes: an
//! event log record (INBOX-6, shown as "Marine DSC"), a toast, and for a distress alert the alert screen
//! ("DSC DISTRESS"). Shared by the firmware's UI task and the simulators.

use crate::data::{Event, Pos, Src};
use crate::screens::alert::AlertInfo;
use crate::App;
use ferrite_core::freq::Freq10;
use ferrite_core::msg::DecoderKind;
use ferrite_core::udsc::message::{self as m, Address, Message, Position};
use ferrite_ui::text::Buf;
use ufmt::uwrite;

/// The alert screen's kind for a DSC distress ([`crate::screens::alert::KINDS`]).
const KIND_DSC: u8 = 1;

impl App {
    /// The DSC decoder is wanted: 0 4 6 on, never in Low Power Mode (PWR-24).
    pub fn dsc_wanted(&self) -> bool {
        self.set.dsc_rx && !self.low_power()
    }

    /// What the DSP task's one decoder should run: APRS's AFSK when APRS wants it (it keeps the slot first, as
    /// with the pager, DEC-18), else DSC when wanted, else nothing.
    pub fn decoder_kind(&self, aprs_decode: bool) -> DecoderKind {
        if aprs_decode {
            DecoderKind::Afsk
        } else if self.dsc_wanted() {
            DecoderKind::Dsc
        } else {
            DecoderKind::Off
        }
    }

    /// A call the DSC decoder heard (its symbols, format specifier to EOS) on `slot` at `freq`: a toast (with
    /// Popups on), the alert screen for a distress alert or a relay or acknowledgement of one, and the event log
    /// record to keep. None when DSC is off or the call doesn't parse.
    pub fn dsc_hit(&mut self, symbols: &[u8], slot: u8, freq: Freq10) -> Option<Event> {
        if !self.set.dsc_rx {
            return None;
        }
        let msg = Message::parse(symbols)?;
        let mut text = Buf::<64>::new();
        let (id, pos) = match msg.distress {
            Some(d) => {
                text.push(match (msg.format, msg.tc1) {
                    (m::DISTRESS, _) => b"Distress: ".as_slice(),
                    (_, Some(m::DISTRESS_ACK)) => b"Acknowledged: ",
                    _ => b"Relay: ",
                });
                lower(nature(d.nature), &mut text);
                (d.mmsi, d.position)
            }
            None => {
                match msg.address {
                    Address::Mmsi(to) if msg.format == m::GROUP => _ = uwrite!(text, "Group call {}", to),
                    Address::Mmsi(to) => _ = uwrite!(text, "Call to {}", to),
                    Address::Area { .. } => text.push(b"Area call"),
                    Address::All => text.push(b"All ships"),
                }
                if let Some(ch) = msg.channel {
                    let _ = uwrite!(text, ", ch {}", ch);
                }
                (msg.self_id, msg.position)
            }
        };
        let category = match msg.category {
            m::SAFETY => 1,
            m::URGENCY => 2,
            m::DISTRESS => 3,
            _ => 0,
        };
        let mut head = Buf::<20>::new();
        let _ = uwrite!(head, "DSC {}", id);
        if let Some(d) = msg.distress.filter(|_| category == 3) {
            let mut a = AlertInfo::NONE;
            a.kind = KIND_DSC;
            a.event.set(nature(d.nature).as_bytes());
            let mut at = Buf::<20>::new();
            match d.position {
                Some(p) => position_text(p, &mut at),
                None => at.push(b"Position unknown"),
            }
            a.areas.set(at.as_bytes());
            a.from.set(mmsi_text(id).as_bytes());
            if let Some((h, mi)) = d.utc {
                a.issued = h as u16 * 60 + mi as u16;
            }
            (a.slot, a.freq) = (slot, freq);
            self.raise_alert(&a);
        } else {
            self.notify_decode(head.as_bytes(), text.as_bytes());
        }
        Some(Event { src: Src::Dsc, ago_s: 0, freq, slot, unread: true, id, x: category, y: 0, pos: pos.map(degrees), name: Buf::new(), text })
    }
}

/// Nature of distress (ITU-R M.493 table), capitalised.
fn nature(n: u8) -> &'static str {
    match n {
        100 => "Fire, explosion",
        101 => "Flooding",
        102 => "Collision",
        103 => "Grounding",
        104 => "Listing, capsizing",
        105 => "Sinking",
        106 => "Disabled and adrift",
        108 => "Abandoning ship",
        109 => "Piracy",
        110 => "Person overboard",
        112 => "EPIRB",
        _ => "Undesignated",
    }
}

/// `s` with its first letter lower case, after "Distress: ".
fn lower(s: &str, b: &mut Buf<64>) {
    let s = s.as_bytes();
    if let Some((&c, rest)) = s.split_first() {
        b.push(&[c.to_ascii_lowercase()]);
        b.push(rest);
    }
}

/// "MMSI 235012340".
fn mmsi_text(id: u32) -> Buf<20> {
    let mut b = Buf::new();
    let _ = uwrite!(b, "MMSI {}", id);
    b
}

/// "51 30N 000 07W": degrees and minutes as DSC sends them.
fn position_text(p: Position, b: &mut Buf<20>) {
    let (la, lo) = (p.lat_min.unsigned_abs(), p.lon_min.unsigned_abs());
    let _ = uwrite!(b, "{} {}{} {} {}{}", ferrite_ui::text::Zero(la / 60, 2), ferrite_ui::text::Zero(la % 60, 2), if p.lat_min < 0 { "S" } else { "N" }, ferrite_ui::text::Zero(lo / 60, 3), ferrite_ui::text::Zero(lo % 60, 2), if p.lon_min < 0 { "W" } else { "E" });
}

/// Whole minutes to the log's degrees x 1e7.
fn degrees(p: Position) -> Pos {
    Pos { lat: (p.lat_min as i64 * 10_000_000 / 60) as i32, lon: (p.lon_min as i64 * 10_000_000 / 60) as i32 }
}
