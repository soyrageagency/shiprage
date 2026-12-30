"""python -m unittest studio/test_draw.py"""

import math
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from draw import A, P, inside, path, wire  # noqa: E402


class Wire(unittest.TestCase):
    def test_right_angle_becomes_a_quarter_turn(self):
        start, arc, end = wire([(0, 0), (4, 0), (4, 4)], 1)
        self.assertEqual((start, end), (P(0, 0), P(4, 4)))
        for got, want in zip(arc[1:], (3, 1, 1, -90, 0)):
            self.assertAlmostEqual(got, want)

    def test_radius_never_passes_the_middle_of_a_side(self):
        arc = wire([(0, 0), (1, 0), (1, 9)], 5)[1]
        self.assertAlmostEqual(arc[3], 0.5)

    def test_straight_corner_stays_a_point(self):
        self.assertEqual(wire([(0, 0), (1, 0), (2, 0)], 1), [P(0, 0), P(1, 0), P(2, 0)])

    def test_turns_the_short_way(self):
        for corners in ([(0, 0), (4, 0), (0, 1)], [(0, 1), (4, 0), (0, 0)], [(0, 0), (-4, 0), (-4, -4)]):
            arc = wire(corners, 0.4)[1]
            self.assertLess(abs(arc[5] - arc[4]), 180)


class Path(unittest.TestCase):
    def test_full_circle_is_closed_with_two_arcs(self):
        d = path([A(0, 0, 1, 0, 360)])
        self.assertEqual(d.count("A"), 2)
        self.assertTrue(d.endswith("Z"))

    def test_joins_a_line_to_an_arc_without_a_jump(self):
        self.assertEqual(path([P(0, 1), A(1, 1, 1, 180, 270)]), "M0 1A1 1 0 0 1 1 0")


class Inside(unittest.TestCase):
    def test_counter_is_outside(self):
        def ring(r):
            return [(r * math.cos(a / 10), r * math.sin(a / 10)) for a in range(63)]

        letter_o = [ring(2), ring(1)]
        self.assertTrue(inside(letter_o, 1.5, 0))
        self.assertFalse(inside(letter_o, 0, 0))


if __name__ == "__main__":
    unittest.main()
