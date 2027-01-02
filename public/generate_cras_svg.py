#!/usr/bin/env python3
"""Generate an SVG of the Jean CRAS "Bicolore" ruler-protractor.

The protractor is made of TWO SEMICIRCLES that overlap to form the lens:
  * black semicircle: centre on the bottom edge of the ruler, arc on the upper half
  * red   semicircle: centre on the top edge of the ruler,    arc on the lower half
Usage: python generate_cras_svg.py [output.svg]
"""

import math
import sys

# ---------------------------------------------------------------- geometry
W, H = 2576, 950
LEFT, RIGHT = 160, 2425  # ruler body
TOP, BOT = 200, 695  # ruler top / bottom edges
MID_X, MID_Y = 1295, 448  # middle of the ruler
R_OUT = 497  # outer radius of each semicircle (= BOT-TOP)
# ring radii (from each semicircle's centre)
R_TICK_OUT = R_OUT  # outer scale: ticks hang inward from here
R_TICK_IN = 470
R_LBL_OUT = 441  # outer-scale label radius
R_INNER_TOP = 418  # inner-scale outer arc
R_LBL_IN = 402  # inner-scale label radius
R_INNER_TICK = 372  # inner-scale tick baseline (ticks go outward)
KB, KR = "#111", "#a3262a"  # black / red inks
C_BLACK = (MID_X, BOT)  # centre of black semicircle
C_RED = (MID_X, TOP)  # centre of red semicircle

out = []
add = out.append


def f(v):
    return f"{v:.1f}"


def polar(c, r, deg):
    """Point at radius r, angle deg (maths convention, CCW from east, y up)."""
    a = math.radians(deg)
    return c[0] + r * math.cos(a), c[1] - r * math.sin(a)


def line(x1, y1, x2, y2, col=KB, w=1.0):
    add(
        f'<line x1="{f(x1)}" y1="{f(y1)}" x2="{f(x2)}" y2="{f(y2)}" stroke="{col}" stroke-width="{w}"/>'
    )


def arc(c, r, a0, a1, col=KB, w=1.3):
    """Arc from angle a0 to a1 (degrees, CCW positive), drawn as an SVG path."""
    x0, y0 = polar(c, r, a0)
    x1, y1 = polar(c, r, a1)
    large = 1 if abs(a1 - a0) > 180 else 0
    sweep = 0 if a1 > a0 else 1  # y axis points down in SVG
    add(
        f'<path d="M{f(x0)} {f(y0)} A{r} {r} 0 {large} {sweep} {f(x1)} {f(y1)}" fill="none" stroke="{col}" stroke-width="{w}"/>'
    )


def text(x, y, s, size=20, col=KB, rot=0, anchor="middle", family=None, extra=""):
    fam = f' font-family="{family}"' if family else ""
    tr = f' transform="rotate({f(rot)} {f(x)} {f(y)})"' if rot else ""
    add(
        f'<text x="{f(x)}" y="{f(y)}" font-size="{size}" fill="{col}" text-anchor="{anchor}" '
        f'dominant-baseline="central"{fam}{tr} {extra}>{s}</text>'
    )


# ------------------------------------------------------- semicircle protractor
def semicircle(c, angles, col, outer_val, inner_val, flip):
    """
    c          centre of the semicircle
    angles     (start, end) in degrees, 180 deg wide (0..180 for black, 180..360 for red)
    outer_val  f(angle)-> label for the outer scale
    inner_val  f(angle)-> label for the inner scale
    flip       True for the red one (text upside-down, as printed)
    """
    a0, a1 = angles
    arc(c, R_TICK_OUT, a0, a1, col=KB)
    arc(c, R_TICK_IN, a0, a1, col=KB, w=0.8)
    arc(c, R_INNER_TOP, a0, a1, col=KB, w=0.8)
    arc(c, R_INNER_TICK, a0, a1, col=KB)
    # tick marks: 1 degree steps on both scales
    for d in range(a0, a1 + 1):
        long10, mid5 = d % 10 == 0, d % 5 == 0
        L = 27 if long10 else 18 if mid5 else 11
        x1, y1 = polar(c, R_TICK_OUT, d)
        x2, y2 = polar(c, R_TICK_OUT - L, d)
        line(x1, y1, x2, y2, col, 1.0)
        L = 16 if long10 else 11 if mid5 else 6
        x1, y1 = polar(c, R_INNER_TICK, d)
        x2, y2 = polar(c, R_INNER_TICK + L, d)
        line(x1, y1, x2, y2, col, 1.0)
    # labels every 10 degrees
    for d in range(a0 + 10, a1, 10):
        rot = 90 - d
        x, y = polar(c, R_LBL_OUT, d)
        text(x, y, outer_val(d), 21, col, rot)
    # end values of each scale, on the ruler's vertical edges
    for d in (a0, a1):
        x, y = polar(c, R_LBL_OUT, d)
        text(x, y, outer_val(d), 21, col, 90 - d)
    # labels every 10 degrees, written along the radius (perpendicular to the arcs);
    # the two end labels are nudged so that the ruler edge does not cut them
    # inner scale, written along the radius
    for d in range(a0, a1 + 1, 10):
        a = d
        if d in (a0, a1):
            nudge = math.degrees(math.asin((0.36 * 18 + 2) / R_LBL_IN))
            a = d + nudge if d == a0 else d - nudge

        rot = -a
        if flip:
            if d > 270:      # red 190 to 270: keep turned
                rot += 180
        elif d >= 90:        # left half of the black scale
            rot += 180

        x, y = polar(c, R_LBL_IN, a)
        text(x, y, inner_val(d), 18, col, rot)
    # radial rule marks at the "zero" axes
    line(
        *polar(c, R_INNER_TICK, (a0 + a1) / 2),
        *polar(c, R_TICK_OUT, (a0 + a1) / 2),
        col,
        1.0,
    )


def build():
    # add(
    #     f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{LEFT - 10} {TOP-60} {RIGHT - LEFT + 20} {TOP}" width="{W}" height="{H}" '
    #     f'font-family="Helvetica, Arial, sans-serif">'
    # )
    heigth = BOT - TOP + 90
    width = RIGHT - LEFT + 20
    add(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{LEFT - 10} {TOP - 45} {width} {heigth}" width="{width}" height="{heigth}" '
        f'font-family="Helvetica, Arial, sans-serif">'
    )
    # add(f'<rect width="{W}" height="{H}" fill="#fff"/>')
    # clip everything protractor-related to the ruler body
    add(
        f'<defs><clipPath id="body"><rect x="{LEFT}" y="{TOP}" width="{RIGHT - LEFT}" height="{BOT - TOP}"/></clipPath></defs>'
    )

    # ruler body
    add(
        f'<rect x="{LEFT}" y="{TOP}" width="{RIGHT - LEFT}" height="{BOT - TOP}" fill="none" stroke="{KB}" stroke-width="1.4"/>'
    )
    line(LEFT, MID_Y, RIGHT, MID_Y, KB, 1.2)
    for x in (248, 2335, 775, 798, 1790, 1813):
        line(x, TOP, x, BOT, KB, 1.2)
    line(MID_X, TOP, MID_X, BOT, KB, 1.0)

    # --- the two semicircles (clipped to the ruler)
    add('<g clip-path="url(#body)">')
    # black: angle = standard maths angle; outer: 0 right .. 180 left; inner: 90 at both ends, 0/180 at top
    semicircle(
        C_BLACK,
        (0, 180),
        KB,
        outer_val=lambda d: d,
        inner_val=lambda d: d - 90 if d >= 90 else d + 90,
        flip=False,
    )
    # red: angles 180..360 ; outer: 180 left, 270 bottom, 360 right ; inner: 360/180 at the bottom
    semicircle(
        C_RED,
        (180, 360),
        KR,
        outer_val=lambda d: d,
        inner_val=lambda d: d + 90 if d <= 270 else d - 90,
        flip=True,
    )
    add("</g>")
    # small centre marks
    for center, c in ((C_BLACK, KB), (C_RED, KR)):
        add(
            f'<circle cx="{center[0]}" cy="{center[1]}" r="9" fill="none" stroke="{c}" stroke-width="1.2"/>'
        )

    # --- sight arrow (pointing right) with its two captions
    ax = 1070
    ay = 405
    ay2 = ay + 15
    by = 490
    by2 = by - 15
    arrow_txt = f"M{ax} {ay} L1119 {ay2} L1120 {ay2} L1448 {ay2} L1448 {ay} L1572 {ay + (by - ay) / 2} L1448 {by} L1448 {by2} L1120 {by2} L1119 {by2} L{ax} 495 Z"
    add(f'<path d="{arrow_txt}" fill="none" stroke="{KB}" stroke-width="1.3"/>')
    text(1300, 436, "VERS LA ROUTE OU LE POINT RELEVÉ", 10, col=KR)
    text(1300, 461, "VERS LA ROUTE OU LE POINT RELEVÉ", 10, rot=180)

    # --- left / right printed texts
    text(525, 275, "Règle-Rapporteur Jean CRAS", 26, family="Georgia, serif")
    text(531, 324, "BICOLORE", 34, KR, family="Georgia, serif")
    add(
        f'<text font-size="17" font-family="Georgia, serif" fill="{KB}" transform="translate(792 680) rotate(-90)">'
        f"Placer le Centre le plus Sud sur un méridien ou un parallèle.</text>"
    )
    add(
        f'<text font-size="17" font-family="Georgia, serif" fill="{KB}" transform="translate(1800 236) rotate(90)">'
        f"Utiliser les chiffres qui se présentent droits pour l’œil.</text>"
    )
    add(
        f'<text x="2275" y="681" font-size="14" text-anchor="end" fill="{KB}" '
        f'transform="rotate(180 2080 681)">Milles marins - Échelle 1/1.000.000° Scale Nautical</text>'
    )

    # --- top ruler: 0..35 cm
    x0, x35 = 250, 2335
    pc = (x35 - x0) / 35
    for i in range(351):
        x = x0 + i * pc / 10
        L = 22 if i % 10 == 0 else 15 if i % 5 == 0 else 9
        line(x, 196 - L, x, 196)
    for i in range(36):
        text(x0 + i * pc, 188, str(i), 15)
    # --- bottom ruler: 0..190 nautical miles (right to left, upside-down figures)
    pn = (x35 - 243) / 190
    for i in range(191):
        x = x35 - i * pn
        L = 24 if i % 10 == 0 else 16 if i % 5 == 0 else 10
        line(x, 698, x, 698 + L)
    for i in range(0, 191, 10):
        x = x35 - i * pn
        text(x, 705, str(i), 17, rot=180)
    add("</svg>")


if __name__ == "__main__":
    build()
    path = sys.argv[1] if len(sys.argv) > 1 else "cras.svg"
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(out))
    print("wrote", path)
    print(f"resvg {path} cras.png")
