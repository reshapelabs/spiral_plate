import unittest
from typing import Literal

import numpy as np

import spiral_plate
from spiral_plate import wasp


Method = Literal["pchip", "uniform_area"]


class ProfileTests(unittest.TestCase):
    def test_legacy_imports(self):
        self.assertIs(spiral_plate.StandardLog, wasp.StandardLog)
        self.assertIs(spiral_plate.Selection, wasp.Selection)
        self.assertEqual(spiral_plate.CALIBRATION_REVISION, wasp.CALIBRATION_REVISION)
        self.assertEqual(spiral_plate.COUNTING_REVISION, wasp.COUNTING_REVISION)

    def test_tables(self):
        cases: list[tuple[Literal[50, 100, 200], list[float]]] = [
            (50, [0.54, 1.37, 2.64, 4.57, 7.50, 12.50]),
            (100, [1.08, 2.70, 5.28, 9.10, 15, 25]),
            (200, [2.16, 5.48, 10.56, 18.28, 30, 50]),
        ]
        methods: tuple[Method, ...] = ("pchip", "uniform_area")
        for total, expected in cases:
            for method in methods:
                model = wasp.StandardLog(total, method)
                self.assertEqual(model.volume_ul(12.9, 38.1, 360), total)
                radii = [33.9, 29.7, 25.5, 21.3, 17.1, 12.9]
                actual = model.volume_ul(radii, 38.1, [[90], [180]])
                np.testing.assert_allclose(
                    actual,
                    np.stack([expected, np.multiply(expected, 2)]),
                    rtol=0,
                    atol=1e-12,
                )

    def test_interiors(self):
        midpoints: list[tuple[Method, float]] = [
            ("pchip", 11.17008511979824),
            ("uniform_area", 9.3),
        ]
        for method, midpoint in midpoints:
            model = wasp.StandardLog(50, method)
            self.assertAlmostEqual(model.cumulative_ul(15), midpoint)
            r = np.linspace(12.9, 38.1, 1001)
            self.assertTrue(np.all(np.diff(model.cumulative_ul(r)) >= 0))
            np.testing.assert_allclose(
                model.volume_ul(12.9, r, 360) + model.volume_ul(r, 38.1, 360), 50
            )
            empty = model.volume_ul([], [], 360)
            assert isinstance(empty, np.ndarray)
            self.assertEqual(empty.size, 0)

    def test_invalid_inputs(self):
        self.assertRaises(ValueError, wasp.StandardLog, 75)
        self.assertRaises(ValueError, wasp.StandardLog, 50, "linear")
        for args in [
            (12, 38, 90),
            (13, 39, 90),
            (20, 19, 90),
            (13, 38, [0, 361]),
            (np.nan, 38, 45),
            (13, 38, np.inf),
        ]:
            with self.assertRaises(ValueError):
                wasp.StandardLog(50).volume_ul(*args)

    def test_strided_and_scalar(self):
        model = wasp.StandardLog(total_ul=50)
        self.assertEqual(model.source, "S02401")
        self.assertIsInstance(model.volume_ul(13, 36, 90), float)
        radii = np.array([[13, 17, 20], [19, 22, 25]]).T[::-1]
        np.testing.assert_allclose(
            model.volume_ul(radii, 38.1, 360), 50 - model.cumulative_ul(radii)
        )

    def test_selected_indices(self):
        model = wasp.StandardLog(total_ul=50)
        points = np.array(
            [[-35, 1]] * 19 + [[-31, 1]] * 3 + [[35, -1]] * 20 + [[0, 20]]
        )
        result = model.select(points)
        self.assertEqual(result.region, "3b")
        self.assertEqual(result.count, 42)
        self.assertEqual(result.indices, list(range(42)))
        self.assertEqual(result.band_counts[0], [19, 3, 0, 0, 0, 0])
        self.assertAlmostEqual(result.volume_ul, 1.37)
        self.assertEqual(model.select(points, start_second=True).region, "3c")
        self.assertEqual(model.select([]).count, 0)
        for invalid in [[[np.nan, 1]], [1, 2], [[0, 1, 2]]]:
            with self.assertRaises(ValueError):
                model.select(invalid)
