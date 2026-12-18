import unittest

import numpy as np

from spiral_plate import StandardLog


class ProfileTests(unittest.TestCase):
    def test_tables(self):
        for total, expected in [
            (50, [0.54, 1.37, 2.64, 4.57, 7.50, 12.50]),
            (100, [1.08, 2.70, 5.28, 9.10, 15, 25]),
            (200, [2.16, 5.48, 10.56, 18.28, 30, 50]),
        ]:
            for method in ("pchip", "uniform_area"):
                model = StandardLog(total, method)
                self.assertEqual(model.volume_ul(12.9, 38.1, 360), total)
                radii = [33.9, 29.7, 25.5, 21.3, 17.1, 12.9]
                actual = model.volume_ul(radii, 38.1, [[90], [180]])
                np.testing.assert_allclose(
                    actual, [expected, np.multiply(expected, 2)], rtol=0, atol=1e-12
                )

    def test_interiors(self):
        for method, midpoint in [("pchip", 11.17008511979824), ("uniform_area", 9.3)]:
            model = StandardLog(50, method)
            self.assertAlmostEqual(model.cumulative_ul(15), midpoint)
            r = np.linspace(12.9, 38.1, 1001)
            self.assertTrue(np.all(np.diff(model.cumulative_ul(r)) >= 0))
            np.testing.assert_allclose(
                model.volume_ul(12.9, r, 360) + model.volume_ul(r, 38.1, 360), 50
            )
            self.assertEqual(model.volume_ul([], [], 360).size, 0)

    def test_invalid_inputs(self):
        with self.assertRaises(ValueError):
            StandardLog(75)
        with self.assertRaises(ValueError):
            StandardLog(50, "linear")
        for args in [
            (12, 38, 90),
            (13, 39, 90),
            (20, 19, 90),
            (13, 38, [0, 361]),
            (np.nan, 38, 45),
            (13, 38, np.inf),
        ]:
            with self.assertRaises(ValueError):
                StandardLog(50).volume_ul(*args)
