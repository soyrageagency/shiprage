"""Letter icon "S" for a fictional ropeyard, Sirga: one rope, bent once. Run me first."""

import os
import sys

os.chdir(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, "../..")
from draw import Sheet, dump, wire  # noqa: E402

PALETTE = dict(navy="#10243E", rope="#F2B45A", buoy="#FF5A36", sail="#F5F1E6")
THICK = 0.36
S = wire([(2, 0), (0, 0), (0, 1.25), (2, 1.25), (2, 2.5), (0, 2.5)], 0.625)

sheet = Sheet(PALETTE, "serif", "serif")
sheet.save("mark", 4, 4, sheet.at(1, 0.75, 1, sheet.strands([S], "rope", THICK, "round")), "navy")
rows = [sheet.at(x * 2.0 - 1, y * 2.5 - 1, 1, sheet.strands([S], "navy", THICK)) for x in range(8) for y in range(5)]
sheet.save("pattern", 12, 7.5, "".join(rows), "buoy")
dump("s", strand=S)
