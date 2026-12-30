"""The letter icon as an object: a rope on an enamel tile, over its own pattern."""

import json

from kit3d import *

PAL.update(navy="#10243E", rope="#F2B45A", buoy="#FF5A36", sail="#F5F1E6")


def tile():
    studio("#FFF6EA", 0.45)
    slab(12, 7.5, 0.1, art("pattern", 0.6), loc=(0, 0.6, 0))
    slab(3.7, 3.7, 0.5, mat("navy", 0.2, 1), radius=0.85, bevel=0.07)
    with open(os.path.join(HERE, "art", "s.json"), encoding="utf-8") as f:
        strand = json.load(f)["strand"]
    rope = mat("rope", 0.6, bump=0.4)
    tube(strand, 0.21, rope, loc=(-1, -0.42, 1.25))
    for x, z in ((1, 1.25), (-1, -1.25)):  # whipped ends
        sphere(0.215, mat("buoy", 0.4, 0.6), (x, -0.42, z))
    sun((58, 0, -38), 3.6, 1.5)
    softbox((-6, -8, 6), (0, 0, 0), (3, 6), 520)
    camera((0, -16, 0), (0, 0, 0), 62, fstop=0)


shoot(dict(tile=tile))
