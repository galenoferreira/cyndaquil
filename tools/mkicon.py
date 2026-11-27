"""Cyndaquil's boot icon: an original emblem (a navy badge with a cream band, a flame rising from it, radio waves
either side) as a 112 px, 16-colour indexed image for the boot screen: crates/ferrite-ui/src/icon.rs.

    .venv/bin/python tools/mkicon.py [PREVIEW.png]     (needs Pillow; output is committed)

Index 0 is the screen's background, 1 and 2 the badge's edge blended a third and two thirds onto it (worked out
when drawn, so the icon sits on any theme); 3 to 15 are fixed colours.
"""
import os
import sys

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "crates", "ferrite-ui", "src", "icon.rs")
SIZE, K = 112, 4  # drawn at 4x, then reduced
NAVY = (0x26, 0x3A, 0x5E)
CREAM = (0xF4, 0xE3, 0xA7)
FIXED = [
    NAVY, CREAM, (0x1B, 0x29, 0x45),  # 3 navy, 4 cream, 5 navy shade
    (0xE8, 0x4A, 0x1E), (0xF2, 0x6B, 0x2B), (0xF7, 0x93, 0x31),  # 6-8 flame: red, orange, amber
    (0xFF, 0xC9, 0x3C), (0xFF, 0xE8, 0x8A),  # 9-10 flame: yellow, core
    (0x8C, 0xA6, 0xC8), (0x5C, 0x76, 0x9E),  # 11-12 waves, light and dim
    (0xD9, 0xC3, 0x86), (0x9E, 0x4A, 0x2C), (0xC7, 0xD3, 0xE6),  # 13 cream shade, 14 ember, 15 highlight
]


def flame(d, cx, base, h, w, fill, lean=0.0):
    """A flame tongue: rounded at the base, bulging, then a curved point at the tip, leaning `lean` (a fraction of
    its height, + right)."""
    left, right = [], []
    for k in range(0, 61):
        t = k / 60
        hw = w / 2 * (1 - t) ** 0.9 * (1 + 1.1 * t * (1 - t))
        off = lean * h * t * t
        y = base - h * t
        left.append((cx - hw + off, y))
        right.append((cx + hw + off, y))
    # a round bottom under the base line
    bottom = [(cx + w / 2 * __import__("math").cos(a / 20 * 3.14159), base + w * 0.32 * __import__("math").sin(a / 20 * 3.14159)) for a in range(0, 21)]
    pts = right[::-1][:-1] + left + []
    d.polygon([(x * K, y * K) for x, y in left[::-1] + bottom + right], fill=fill)


def draw():
    im = Image.new("RGBA", (SIZE * K, SIZE * K), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    cx, cy, r = 56, 70, 34
    # radio waves either side of the badge
    for k, (rr, c) in enumerate(((44, FIXED[8]), (52, FIXED[9]))):
        box = [(cx - rr) * K, (cy - rr) * K, (cx + rr) * K, (cy + rr) * K]
        d.arc(box, 200, 250, fill=c + (255,), width=3 * K)
        d.arc(box, 290, 340, fill=c + (255,), width=3 * K)
    # the flame behind the badge's top: three tongues, outer to inner
    flame(d, 36, 60, 38, 24, FIXED[3] + (255,), -0.35)
    flame(d, 76, 60, 40, 24, FIXED[3] + (255,), 0.35)
    flame(d, 56, 60, 58, 44, FIXED[3] + (255,), 0.06)
    flame(d, 38, 60, 28, 16, FIXED[4] + (255,), -0.35)
    flame(d, 74, 60, 30, 16, FIXED[4] + (255,), 0.35)
    flame(d, 56, 60, 48, 32, FIXED[4] + (255,), 0.06)
    flame(d, 56, 60, 36, 22, FIXED[6] + (255,), 0.04)
    flame(d, 56, 60, 20, 11, FIXED[7] + (255,), 0.02)
    # the badge: navy, a cream band across its lower part, a darker rim
    d.ellipse([(cx - r) * K, (cy - r) * K, (cx + r) * K, (cy + r) * K], fill=FIXED[2] + (255,))
    d.ellipse([(cx - r + 3) * K, (cy - r + 3) * K, (cx + r - 3) * K, (cy + r - 3) * K], fill=NAVY + (255,))
    band = Image.new("L", im.size, 0)
    ImageDraw.Draw(band).ellipse([(cx - r + 3) * K, (cy - r + 3) * K, (cx + r - 3) * K, (cy + r - 3) * K], fill=255)
    ImageDraw.Draw(band).rectangle([0, 0, SIZE * K, (cy + 8) * K], fill=0)
    im.paste(CREAM + (255,), mask=band)
    # a small flame on the badge, over the band's edge
    flame(d, 56, 86, 24, 16, FIXED[4] + (255,), 0.05)
    flame(d, 56, 86, 15, 9, FIXED[6] + (255,), 0.03)
    small = im.resize((SIZE, SIZE), Image.LANCZOS)
    # 6 px down: the flames' tips clear the top rows (the boot screen's owner card line sits there)
    out = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    out.paste(small.crop((0, 0, SIZE, SIZE - 6)), (0, 6))
    return out


def quantise(im):
    """Each pixel to its palette index: transparent to 0, partly covered badge edge to 1 or 2, else the nearest
    fixed colour (3-15)."""
    out = []
    for y in range(SIZE):
        for x in range(SIZE):
            r, g, b, a = im.getpixel((x, y))
            if a < 40:
                out.append(0)
            elif a < 130:
                out.append(1)
            elif a < 215:
                out.append(2)
            else:
                out.append(3 + min(range(len(FIXED)), key=lambda i: sum((p - q) ** 2 for p, q in zip((r, g, b), FIXED[i]))))
    return out


def rgb565(c):
    return ((c[0] >> 3) << 11) | ((c[1] >> 2) << 5) | (c[2] >> 3)

DRAW_RS = """
use crate::gfx::blend;
use crate::panel::Panel;

/// Draws the icon at (x, y) on `bg`, at `alpha` (0 none, 15 full): every pixel of its square once, a row at a time.
#[inline(never)]
pub fn draw(lcd: &mut dyn Panel, x: i32, y: i32, bg: u16, alpha: u8) {
    let mut lut = PALETTE;
    lut[0] = bg;
    lut[1] = blend(bg, EDGE, 5);
    lut[2] = blend(bg, EDGE, 10);
    if alpha < 15 {
        for c in lut.iter_mut() {
            *c = blend(bg, *c, alpha);
        }
    }
    lcd.window(x, y, x + SIZE - 1, y + SIZE - 1);
    let mut line = [0u16; SIZE as usize];
    for row in PIXELS.as_chunks::<{ SIZE as usize / 2 }>().0 {
        for (k, &b) in row.iter().enumerate() {
            line[2 * k] = lut[(b >> 4) as usize];
            line[2 * k + 1] = lut[(b & 15) as usize];
        }
        lcd.push_buf(&line);
    }
}
"""


def main():
    im = draw()
    idx = quantise(im)
    packed = [idx[i] << 4 | idx[i + 1] for i in range(0, len(idx), 2)]
    rs = ["//! Cyndaquil's boot icon (generated by tools/mkicon.py; don't edit): 112 x 112, 4 bits a pixel, two to a",
          "//! byte (left pixel high). Index 0 is the background, 1 and 2 the edge blended onto it; [`PALETTE`] has the rest.",
          "",
          f"pub const SIZE: i32 = {SIZE};",
          "/// The fixed colours, by index (0 to 2 are worked out when drawn).",
          "#[cfg_attr(target_os = \"none\", link_section = \".slow_rodata\")] // the boot screen only\npub static PALETTE: [u16; 16] = [0, 0, 0, " + ", ".join(f"0x{rgb565(c):04X}" for c in FIXED) + "];",
          "/// The badge's colour, which the edge indices 1 and 2 blend onto the background.",
          f"pub const EDGE: u16 = 0x{rgb565(FIXED[2]):04X};",
          "#[cfg_attr(target_os = \"none\", link_section = \".slow_rodata\")] // the boot screen only: 6 KB kept out of fast flash",
          f"pub static PIXELS: [u8; {len(packed)}] = ["]
    for i in range(0, len(packed), 24):
        rs.append("    " + ", ".join(str(v) for v in packed[i:i + 24]) + ",")
    rs.append("];")
    open(OUT, "w").write("\n".join(rs) + "\n" + DRAW_RS)
    if len(sys.argv) > 1:
        pal = [(0x0B, 0x0E, 0x14), None, None] + FIXED
        edge = FIXED[2]
        pal[1] = tuple((2 * a + b) // 3 for a, b in zip(pal[0], edge))
        pal[2] = tuple((a + 2 * b) // 3 for a, b in zip(pal[0], edge))
        prev = Image.new("RGB", (SIZE, SIZE))
        prev.putdata([pal[i] for i in idx])
        prev.resize((SIZE * 4, SIZE * 4), Image.NEAREST).save(sys.argv[1])
    print(f"{OUT}: {len(packed)} bytes")


main()
