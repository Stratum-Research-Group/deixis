#!/usr/bin/env python3
"""Build the Deixis lockup from the mark and the two font weights.

Geometry is fixed in a 1376x768 reference space so the mark, the rule and the
type keep their relationship at any output scale.

    python3 scripts/build_logo.py

Writes assets/brand/deixis-lockup.png: black artwork on a solid white plate,
so the same file reads correctly in both GitHub themes.
"""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"

SCALE = 2                     # output scale; 2 for retina

RULE_X, RULE_W = 627.0, 10.0
RULE_T, RULE_B = 185.0, 583.0
MARK_W, MARK_GAP = 341.0, 53.0
TEXT_INK_X = 688.0

CAP_S_RATIO = 0.504           # SRG cap height / Deixis cap height
GAP_RATIO = 0.340             # Deixis baseline -> Stratum ink top, / Deixis cap
LEAD_RATIO = 0.604            # baseline to baseline in the SRG block, / Deixis cap
FILL = 0.90                   # text block height / rule height
PAD = 60.0

FONT_BOLD = ASSETS / "fonts" / "SpaceGrotesk-Bold.ttf"
FONT_REG = ASSETS / "fonts" / "SpaceGrotesk-Regular.ttf"
MARK = ASSETS / "deixis_mark.png"


def cap_ratio(path):
    f = ImageFont.truetype(str(path), 1000)
    bb = f.getbbox("H", anchor="la")
    return (bb[3] - bb[1]) / 1000.0


def block_metrics(cap_d):
    sz_d = cap_d / cap_ratio(FONT_BOLD)
    sz_s = (cap_d * CAP_S_RATIO) / cap_ratio(FONT_REG)
    f_d = ImageFont.truetype(str(FONT_BOLD), int(round(sz_d)))
    f_s = ImageFont.truetype(str(FONT_REG), int(round(sz_s)))
    bb_d = f_d.getbbox("Deixis", anchor="la")
    base_d = bb_d[3]
    top, bot = bb_d[1], base_d
    gap, lead = cap_d * GAP_RATIO, cap_d * LEAD_RATIO
    for i, t in enumerate(["Stratum", "Research", "Group"]):
        bb = f_s.getbbox(t, anchor="la")
        y = base_d + gap - bb[1] + i * lead
        top, bot = min(top, y + bb[1]), max(bot, y + bb[3])
    return bot - top, sz_d, sz_s


def build(ink, out, plate=None):
    s = SCALE
    target = (RULE_B - RULE_T) * FILL
    lo, hi = 40.0, 200.0
    for _ in range(40):
        mid = (lo + hi) / 2
        if block_metrics(mid)[0] < target:
            lo = mid
        else:
            hi = mid
    cap_d = (lo + hi) / 2
    _, sz_d, sz_s = block_metrics(cap_d)

    f_d = ImageFont.truetype(str(FONT_BOLD), int(round(sz_d * s)))
    f_s = ImageFont.truetype(str(FONT_REG), int(round(sz_s * s)))
    gap_s, lead_s = cap_d * GAP_RATIO * s, cap_d * LEAD_RATIO * s

    bb_d = f_d.getbbox("Deixis", anchor="la")
    base_d = bb_d[3]
    items = [(f_d, "Deixis", -bb_d[0], 0.0)]
    for i, t in enumerate(["Stratum", "Research", "Group"]):
        bb = f_s.getbbox(t, anchor="la")
        items.append((f_s, t, -bb[0], base_d + gap_s - bb[1] + i * lead_s))

    xs0 = ys0 = 10 ** 9
    xs1 = ys1 = -10 ** 9
    for f, t, dx, ya in items:
        bb = f.getbbox(t, anchor="la")
        xs0, xs1 = min(xs0, dx + bb[0]), max(xs1, dx + bb[2])
        ys0, ys1 = min(ys0, ya + bb[1]), max(ys1, ya + bb[3])

    block = Image.new("RGBA", (int(xs1 - xs0) + 2, int(ys1 - ys0) + 2), (0, 0, 0, 0))
    bd = ImageDraw.Draw(block)
    for f, t, dx, ya in items:
        bd.text((dx - xs0 + 1, ya - ys0 + 1), t, font=f, fill=ink + (255,), anchor="la")
    block = block.crop(block.getbbox())

    canvas = Image.new("RGBA", (int((TEXT_INK_X + 520 + PAD) * s), int((RULE_B + PAD * 2) * s)), (0, 0, 0, 0))
    d = ImageDraw.Draw(canvas)

    mk = Image.open(MARK).convert("RGBA").crop(Image.open(MARK).convert("RGBA").getbbox())
    sc = (MARK_W * s) / mk.width
    mk = mk.resize((int(round(mk.width * sc)), int(round(mk.height * sc))), Image.LANCZOS)
    a = np.array(mk)
    a[..., 0], a[..., 1], a[..., 2] = ink
    mk = Image.fromarray(a, "RGBA")

    rule_cy = (RULE_T + RULE_B) / 2.0
    canvas.alpha_composite(mk, (int(round((RULE_X - MARK_GAP) * s)) - mk.width,
                                int(round(rule_cy * s)) - mk.height // 2))
    d.rectangle([RULE_X * s, RULE_T * s, (RULE_X + RULE_W) * s - 1, RULE_B * s], fill=ink + (255,))

    canvas.alpha_composite(block, (int(round(TEXT_INK_X * s)),
                                   int(round(rule_cy * s - block.height / 2))))

    bb = canvas.getbbox()
    pad = int(round(PAD * s))
    out_img = Image.new("RGBA", (bb[2] - bb[0] + 2 * pad, bb[3] - bb[1] + 2 * pad), (0, 0, 0, 0))
    out_img.alpha_composite(canvas.crop(bb), (pad, pad))
    if plate is not None:
        flat = Image.new("RGBA", out_img.size, plate + (255,))
        flat.alpha_composite(out_img)
        out_img = flat.convert("RGB")
    out_img.save(out)
    print(f"{out.name}: {out_img.size[0]}x{out_img.size[1]}")


if __name__ == "__main__":
    build((0, 0, 0), ASSETS / "brand" / "deixis-lockup.png", plate=(255, 255, 255))
