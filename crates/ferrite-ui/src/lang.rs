//! Cyndaquil: the language the UI draws in. The screens are written in English; with Portuguese on, the drawing
//! layer ([`crate::gfx`]) swaps each UI string it draws for its Portuguese from the table build.rs makes of
//! `assets/lang/pt.tsv`, kept in the slow flash: the whole string, or the string with its numbers taken out
//! ("Level 2" is "Level {}"), or each part of a "VFO · VHF". A string the table lacks draws in English. Only the
//! 12-15 px UI fonts are translated (the big fonts draw names and numbers). Long texts come from the text pack in
//! the language already (ferrite-app's `text`).
//!
//! The screens' state, the UI readback's names and the link stay English: only what is drawn changes.

#[cfg(not(any(test, feature = "std")))]
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

include!(concat!(env!("OUT_DIR"), "/lang_pt.rs"));

/// The languages, as the setting (MENU 0 7 3 4) numbers them.
pub const PT: u8 = 0;
pub const EN: u8 = 1;
/// Their names (the setting's values): English, like every string the screens hold; "Portuguese" draws as
/// "Português" in Portuguese. The terminal and the link stay ASCII.
pub const NAMES: [&str; 2] = ["Portuguese", "English"];

// The radio: one UI task, plain statics. The host: one per thread, as `cargo test` runs tests side by side in one
// process (each test its own radio and language).
#[cfg(not(any(test, feature = "std")))]
static LANG: AtomicU8 = AtomicU8::new(EN);
/// Set while a widget draws pieces of a string it translated whole ([`Raw`]).
#[cfg(not(any(test, feature = "std")))]
static RAW: AtomicBool = AtomicBool::new(false);

#[cfg(any(test, feature = "std"))]
std::thread_local! {
    static LANG_T: core::cell::Cell<u8> = const { core::cell::Cell::new(EN) };
    static RAW_T: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    static RING_T: &'static Ring = std::boxed::Box::leak(std::boxed::Box::new(Ring::new()));
}

/// The language from now on ([`PT`] or [`EN`]; anything else is English).
pub fn set(l: u8) {
    #[cfg(not(any(test, feature = "std")))]
    LANG.store(l, Relaxed);
    #[cfg(any(test, feature = "std"))]
    LANG_T.with(|c| c.set(l));
}

pub fn get() -> u8 {
    #[cfg(not(any(test, feature = "std")))]
    return LANG.load(Relaxed);
    #[cfg(any(test, feature = "std"))]
    return LANG_T.with(|c| c.get());
}

fn raw() -> bool {
    #[cfg(not(any(test, feature = "std")))]
    return RAW.load(Relaxed);
    #[cfg(any(test, feature = "std"))]
    return RAW_T.with(|c| c.get());
}

fn raw_swap(on: bool) -> bool {
    #[cfg(not(any(test, feature = "std")))]
    return RAW.swap(on, Relaxed);
    #[cfg(any(test, feature = "std"))]
    return RAW_T.with(|c| c.replace(on));
}

/// While it lives, strings draw as given: a widget drawing the pieces (lines, a cut) of a string it translated
/// whole, so a piece that happens to be a word in the table isn't translated again.
pub struct Raw(bool);

impl Raw {
    pub fn new() -> Raw {
        Raw(raw_swap(true))
    }
}

impl Default for Raw {
    fn default() -> Self {
        Raw::new()
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        raw_swap(self.0);
    }
}

/// Room for a translation put together (numbers put back, parts joined).
pub struct Buf {
    b: [u8; 128],
    n: usize,
}

impl Buf {
    pub const fn new() -> Buf {
        Buf { b: [0; 128], n: 0 }
    }

    fn push(&mut self, s: &[u8]) -> bool {
        let Some(d) = self.b.get_mut(self.n..self.n + s.len()) else { return false };
        d.copy_from_slice(s);
        self.n += s.len();
        true
    }
}

impl Default for Buf {
    fn default() -> Self {
        Buf::new()
    }
}

/// Translations [`crate::widgets::fit`] cuts, kept for the caller to draw: a ring of slots, each used once in
/// turn, so a cut string lives until 16 more are made (a screen draws what it fits at once). The UI is one task.
struct Ring(core::cell::UnsafeCell<([[u8; 128]; 16], usize)>);

// SAFETY: only the UI task draws (one thread on the radio; on the host each thread has its own ring).
unsafe impl Sync for Ring {}

impl Ring {
    const fn new() -> Ring {
        Ring(core::cell::UnsafeCell::new(([[0; 128]; 16], 0)))
    }
}

#[cfg(not(any(test, feature = "std")))]
static RING: Ring = Ring::new();

/// This thread's ring.
fn ring() -> &'static Ring {
    #[cfg(not(any(test, feature = "std")))]
    return &RING;
    #[cfg(any(test, feature = "std"))]
    return RING_T.with(|r| *r);
}

/// `t` copied into the next slot of this thread's ring ([`ring`]).
pub(crate) fn kept(t: &[u8]) -> &'static [u8] {
    // SAFETY: one task (above); the slot written is the oldest, whose string was drawn 16 cuts ago.
    unsafe {
        let cell = ring().0.get();
        let i = (*cell).1;
        (*cell).1 = (i + 1) % 16;
        let n = t.len().min(128);
        let slot = core::ptr::addr_of_mut!((*cell).0[i]) as *mut u8;
        core::ptr::copy_nonoverlapping(t.as_ptr(), slot, n);
        core::slice::from_raw_parts(slot, n)
    }
}

/// Whether `s` is a cut [`kept`] made: already in the language, so not looked up again (a Portuguese cut can be an
/// English word: "Evento" cut to "Event").
fn is_kept(s: &[u8]) -> bool {
    let start = ring().0.get() as *const u8 as usize;
    let p = s.as_ptr() as usize;
    (start..start + core::mem::size_of::<([[u8; 128]; 16], usize)>()).contains(&p)
}

/// FNV-1a, 32 bits (build.rs hashes the same way).
fn fnv(b: &[u8]) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for &c in b {
        h ^= c as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// The Portuguese for the English string hashing to `h`.
fn find(h: u32) -> Option<&'static [u8]> {
    let i = KEYS.binary_search(&h).ok()?;
    let v = VALS[i];
    let at = (v & 0xFF_FFFF) as usize;
    TEXT.get(at..at + (v >> 24) as usize)
}

/// A number's characters: digits, and a '.', ':' or ',' between digits ("1.5", "19:06").
fn number_end(s: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < s.len() && (s[j].is_ascii_digit() || matches!(s[j], b'.' | b':' | b',') && s.get(j + 1).is_some_and(u8::is_ascii_digit) && j > i) {
        j += 1;
    }
    j
}

/// Where each number is in a string (four at most), and how many.
type Numbers = ([(usize, usize); 4], usize);

/// `s` with its numbers as `{}`, hashed, and where each number is.
fn template(s: &[u8]) -> Option<(u32, Numbers)> {
    let mut h: u32 = 0x811C_9DC5;
    let mut nums = [(0, 0); 4];
    let (mut n, mut i) = (0, 0);
    let add = |c: u8, h: &mut u32| {
        *h ^= c as u32;
        *h = h.wrapping_mul(0x0100_0193);
    };
    while i < s.len() {
        if s[i].is_ascii_digit() {
            let j = number_end(s, i);
            *nums.get_mut(n)? = (i, j);
            n += 1;
            add(b'{', &mut h);
            add(b'}', &mut h);
            i = j;
        } else {
            add(s[i], &mut h);
            i += 1;
        }
    }
    (n > 0).then_some((h, (nums, n)))
}

/// One string or part: whole, then with its numbers taken out.
fn one(s: &[u8], buf: &mut Buf) -> Option<usize> {
    let start = buf.n;
    if let Some(t) = find(fnv(s)) {
        return buf.push(t).then_some(start);
    }
    let (h, (nums, n)) = template(s)?;
    let t = find(h)?;
    let (mut k, mut i) = (0, 0);
    while i < t.len() {
        if t[i..].starts_with(b"{}") && k < n {
            let (a, b) = nums[k];
            if !buf.push(&s[a..b]) {
                return None;
            }
            k += 1;
            i += 2;
        } else {
            if !buf.push(&t[i..i + 1]) {
                return None;
            }
            i += 1;
        }
    }
    Some(start)
}

/// The middle dot that separates values ("VFO · VHF").
const DOT: &[u8] = " \u{b7} ".as_bytes();

/// What `s` draws as in the current language: its Portuguese when there is one, else `s`.
pub fn tr<'a>(s: &'a [u8], buf: &'a mut Buf) -> &'a [u8] {
    if get() != PT || raw() || !s.iter().any(u8::is_ascii_alphabetic) || is_kept(s) {
        return s;
    }
    buf.n = 0;
    if one(s, buf).is_some() {
        return &buf.b[..buf.n];
    }
    // "VFO · VHF": each part on its own
    if s.windows(DOT.len()).any(|w| w == DOT) {
        buf.n = 0;
        let mut any = false;
        let mut rest = s;
        loop {
            let (part, next) = match rest.windows(DOT.len()).position(|w| w == DOT) {
                Some(p) => (&rest[..p], Some(&rest[p + DOT.len()..])),
                None => (rest, None),
            };
            let at = buf.n;
            if one(part, buf).is_some() {
                any = true;
            } else {
                buf.n = at;
                if !buf.push(part) {
                    return s;
                }
            }
            match next {
                Some(r) => {
                    if !buf.push(DOT) {
                        return s;
                    }
                    rest = r;
                }
                None => break,
            }
        }
        if any {
            return &buf.b[..buf.n];
        }
    }
    #[cfg(feature = "std")]
    missed(s);
    s
}

/// What a hint bar's key or label (KEY-9) draws as: the table's shorter hint form first (its row `hint:Cancel`,
/// where 224 px holds three pairs), else [`tr`].
pub fn hint<'a>(s: &'a [u8], buf: &'a mut Buf) -> &'a [u8] {
    within(b"hint:", s, buf)
}

/// What `s` draws as where room is short: the table's row `<at>s` first (`hint:Cancel`, `label:Scan`), else [`tr`].
pub fn within<'a>(at: &[u8], s: &'a [u8], buf: &'a mut Buf) -> &'a [u8] {
    if get() == PT && !raw() && !is_kept(s) {
        let mut h: u32 = fnv(at);
        for &c in s {
            h ^= c as u32;
            h = h.wrapping_mul(0x0100_0193);
        }
        if let Some(t) = find(h) {
            buf.n = 0;
            if buf.push(t) {
                return &buf.b[..buf.n];
            }
        }
    }
    tr(s, buf)
}

/// Strings drawn in Portuguese that the table lacks (host builds): what the simulator's Portuguese run collects
/// (`FERRITE_LANG=pt`, sim/tests/common) for assets/lang/pt.tsv.
#[cfg(feature = "std")]
static MISSES: std::sync::Mutex<std::collections::BTreeSet<std::string::String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

#[cfg(feature = "std")]
fn missed(s: &[u8]) {
    if let (Ok(t), Ok(mut m)) = (core::str::from_utf8(s), MISSES.lock()) {
        m.insert(t.into());
    }
}

/// The strings missed so far ([`MISSES`]), and none from now.
#[cfg(feature = "std")]
pub fn take_misses() -> std::vec::Vec<std::string::String> {
    MISSES.lock().map(|mut m| core::mem::take(&mut *m).into_iter().collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(s: &str) -> std::string::String {
        set(PT);
        let mut b = Buf::new();
        let r = std::string::String::from_utf8(tr(s.as_bytes(), &mut b).to_vec()).unwrap();
        set(EN);
        r
    }

    #[test]
    fn whole_numbers_and_parts() {
        assert_eq!(pt("Theme"), "Tema");
        assert_eq!(pt("Every 12 s"), "Cada 12s");
        assert_eq!(pt("On \u{b7} Theme"), "Lig. \u{b7} Tema");
        assert_eq!(pt("VFO \u{b7} VHF"), "VFO \u{b7} VHF", "nothing to translate");
        assert_eq!(pt("Unknown words"), "Unknown words");
        set(PT);
        let mut b = Buf::new();
        assert_eq!(hint(b"Hold MENU", &mut b), "Seg. MENU".as_bytes(), "the hint bar's shorter form");
        let mut b = Buf::new();
        assert_eq!(hint(b"Theme", &mut b), b"Tema", "else the usual");
        set(EN);
        set(PT);
        let cut = kept("Evento".as_bytes()).get(..5).unwrap();
        let mut b = Buf::new();
        assert_eq!(tr(cut, &mut b), b"Event", "a cut of a translation is drawn as cut, not translated again");
        set(EN);
        let _r = Raw::new();
        assert_eq!(pt("Theme"), "Theme", "raw: as given");
    }

    #[test]
    fn english_draws_as_given() {
        set(EN);
        let mut b = Buf::new();
        assert_eq!(tr(b"Theme", &mut b), b"Theme");
    }
}
