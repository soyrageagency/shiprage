"""Brand artwork as code: one device, drawn once, reused on every piece.

A device is a list of strands. A strand is a list of points and arcs:

    [P(0, 2), P(0, 0), P(1.5, 0)]        straight line
    [A(0, 0, 1, 180, 360)]               half circle, angles in degrees, y grows downwards

The same strands become SVG here and solid geometry in kit3d.py, so a sign, a pattern and a
paper clip all share the exact shape of the logo.
"""

import json
import math
import os


def P(x, y):
    return ("P", x, y)


def A(cx, cy, r, a0, a1):
    return ("A", cx, cy, r, a0, a1)


def num(v):
    return f"{v:.4f}".rstrip("0").rstrip(".") or "0"


def wire(corners, radius):
    """A polyline with every corner bent to `radius`, as one continuous strand."""
    out = [P(*corners[0])]
    for a, b, c in zip(corners, corners[1:], corners[2:]):
        u, v = (a[0] - b[0], a[1] - b[1]), (c[0] - b[0], c[1] - b[1])
        lu, lv = math.hypot(*u), math.hypot(*v)
        u, v = (u[0] / lu, u[1] / lu), (v[0] / lv, v[1] / lv)
        half = math.acos(max(-1, min(1, u[0] * v[0] + u[1] * v[1]))) / 2
        if half > 1.57:  # already straight
            out.append(P(*b))
            continue
        r = min(radius, lu / 2 * math.tan(half), lv / 2 * math.tan(half))  # never past the middle of a side
        t = r / math.tan(half)
        start, end = (b[0] + u[0] * t, b[1] + u[1] * t), (b[0] + v[0] * t, b[1] + v[1] * t)
        mid = (u[0] + v[0], u[1] + v[1])
        k = r / math.sin(half) / math.hypot(*mid)
        cx, cy = b[0] + mid[0] * k, b[1] + mid[1] * k
        a0 = math.degrees(math.atan2(start[1] - cy, start[0] - cx))
        a1 = math.degrees(math.atan2(end[1] - cy, end[0] - cx))
        a1 -= 360 * round((a1 - a0) / 360)  # the short way round
        out.append(A(cx, cy, r, a0, a1))
    return out + [P(*corners[-1])]


def path(strand):
    """SVG path data for one strand."""
    out, at = "", None
    for s in strand:
        if s[0] == "P":
            out += f"{'M' if at is None else 'L'}{num(s[1])} {num(s[2])}"
            at = s[1:]
            continue
        _, cx, cy, r, a0, a1 = s

        def on(a):
            return cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))

        first = on(a0)
        if at is None or math.dist(at, first) > 1e-5:
            out += f"{'M' if at is None else 'L'}{num(first[0])} {num(first[1])}"
        for a in [a0 + (a1 - a0) / 2, a1] if abs(a1 - a0) > 180 else [a1]:
            x, y = on(a)
            out += f"A{num(r)} {num(r)} 0 0 {int(a1 > a0)} {num(x)} {num(y)}"
        at = on(a1)
        if abs(a1 - a0) == 360:
            out += "Z"
    return out


def outline(font_file, text, slant=0, tracking=0, steps=14):
    """Letters as closed rings (cap height 1, y downwards) and the total width. Needs fontTools.

    Rings survive any renderer, can be extruded with kit3d.plate() and need no font on the
    client's computer.
    """
    from fontTools.pens.recordingPen import DecomposingRecordingPen
    from fontTools.ttLib import TTFont

    font = TTFont(font_file)
    glyphs, cmap, cap = font.getGlyphSet(), font.getBestCmap(), font["OS/2"].sCapHeight or 700
    rings, x = [], 0
    for ch in text:
        glyph = glyphs[cmap[ord(ch)]]
        pen, ring = DecomposingRecordingPen(glyphs), []
        glyph.draw(pen)
        for op, pts in pen.value:
            if op == "moveTo":
                ring = [pts[0]]
            elif op == "lineTo":
                ring.append(pts[0])
            elif op == "curveTo":
                p = (ring[-1], *pts)
                for i in range(1, steps + 1):
                    t = i / steps
                    k = ((1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t * t, t**3)
                    ring.append(tuple(sum(k[n] * p[n][axis] for n in range(4)) for axis in (0, 1)))
            elif op == "qCurveTo":
                # TrueType: implied on-curve points sit halfway between control points
                q = [ring[-1], *pts]
                for i in range(1, len(q) - 1):
                    a, b = ring[-1], q[i]
                    c = q[i + 1] if i == len(q) - 2 else tuple((q[i][n] + q[i + 1][n]) / 2 for n in (0, 1))
                    for j in range(1, steps + 1):
                        t = j / steps
                        ring.append(tuple((1 - t) ** 2 * a[n] + 2 * (1 - t) * t * b[n] + t * t * c[n] for n in (0, 1)))
            else:
                y = [1 - py / cap for _, py in ring]
                rings.append([(x + px / cap + (1 - v) * slant, v) for (px, _), v in zip(ring, y)])
        x += glyph.width / cap + tracking
    left = min(px for r in rings for px, _ in r)
    rings = [[(px - left, py) for px, py in r] for r in rings]
    return rings, max(px for r in rings for px, _ in r)


def inside(rings, x, y):
    """Even-odd test, for sampling letters on a grid."""
    hit = False
    for ring in rings:
        for (x1, y1), (x2, y2) in zip(ring, ring[1:] + ring[:1]):
            if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
                hit = not hit
    return hit


class Sheet:
    """Writes the flat artwork of a brand to art/*.svg. Colours are palette names or hex values."""

    def __init__(self, palette, display, body, folder="art"):
        self.palette, self.display, self.body, self.folder = palette, display, body, folder
        os.makedirs(folder, exist_ok=True)

    def color(self, c):
        return self.palette.get(c, c)

    def strands(self, strands, color, thickness, cap="butt"):
        d = "".join(f'<path d="{path(s)}"/>' for s in strands)
        return (
            f'<g fill="none" stroke="{self.color(color)}" stroke-width="{num(thickness)}" '
            f'stroke-linecap="{cap}" stroke-linejoin="round">{d}</g>'
        )

    def rings(self, rings, color):
        d = "".join("M" + "L".join(f"{num(x)} {num(y)}" for x, y in r) + "Z" for r in rings)
        return f'<path fill="{self.color(color)}" fill-rule="evenodd" d="{d}"/>'

    def dots(self, w, h, step, size, color):
        """Halftone. `size(x, y)` returns 0 (nothing) to 1 (dots that touch)."""
        out, row = [], 0
        while row * step * 0.866 <= h + step:
            y, x = row * step * 0.866, step / 2 if row % 2 else 0
            while x <= w + step:
                r = max(0, min(1, size(x, y))) * step * 0.56
                if r > step * 0.05:
                    out.append(f'<circle cx="{num(x)}" cy="{num(y)}" r="{num(r)}"/>')
                x += step
            row += 1
        return f'<g fill="{self.color(color)}">{"".join(out)}</g>'

    def at(self, x, y, scale, inner, rotate=0):
        return f'<g transform="translate({num(x)} {num(y)}) rotate({rotate}) scale({num(scale)})">{inner}</g>'

    def rect(self, x, y, w, h, color, radius=0):
        return (
            f'<rect x="{num(x)}" y="{num(y)}" width="{num(w)}" height="{num(h)}" rx="{num(radius)}" '
            f'fill="{self.color(color)}"/>'
        )

    def circle(self, x, y, r, color):
        return f'<circle cx="{num(x)}" cy="{num(y)}" r="{num(r)}" fill="{self.color(color)}"/>'

    def text(self, x, y, size, text, color, font=None, weight=600, anchor="start", tracking=-0.02):
        text = text.replace("&", "&amp;").replace("<", "&lt;")
        return (
            f'<text x="{num(x)}" y="{num(y)}" font-family="{font or self.display}" font-weight="{weight}" '
            f'font-size="{num(size)}" letter-spacing="{num(tracking * size)}" text-anchor="{anchor}" '
            f'fill="{self.color(color)}">{text}</text>'
        )

    def save(self, name, w, h, inner, background=None):
        ground = self.rect(0, 0, w, h, background) if background else ""
        with open(os.path.join(self.folder, name + ".svg"), "w", encoding="utf-8") as f:
            f.write(
                f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
                f'viewBox="0 0 {num(w)} {num(h)}">{ground}{inner}</svg>'
            )


def dump(name, **geometry):
    """Hands geometry (rings, strands, sizes) from the drawing script to the Blender scenes."""
    os.makedirs("art", exist_ok=True)
    with open(os.path.join("art", name + ".json"), "w", encoding="utf-8") as f:
        json.dump(geometry, f)
