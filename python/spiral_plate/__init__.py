"""Evaluate calibrated WASP profiles with scalar or broadcastable NumPy inputs."""

import json
from importlib.resources import files
from typing import Literal

import numpy as np
from numpy.typing import ArrayLike, NDArray

_DATA = json.loads(
    files(__package__).joinpath("profiles.json").read_text(encoding="utf-8")
)
_RADII = np.asarray(_DATA["radii_mm"])
CALIBRATION_REVISION: int = _DATA["calibration_revision"]
_Result = float | NDArray[np.float64]


def _result(value: NDArray[np.float64] | np.float64) -> _Result:
    return float(value) if value.ndim == 0 else value


class StandardLog:
    """Whitley WASP Touch standard 90 mm logarithmic profile."""

    def __init__(
        self,
        total_ul: Literal[50, 100, 200],
        method: Literal["pchip", "uniform_area"] = "pchip",
    ) -> None:
        if total_ul not in (50, 100, 200):
            raise ValueError("total_ul must be 50, 100 or 200")
        if method not in ("pchip", "uniform_area"):
            raise ValueError("method must be 'pchip' or 'uniform_area'")
        data = _DATA["profiles"][str(int(total_ul))]
        self.source: str = data["source"]
        self._values = np.asarray(data["cumulative_ul"])
        self._coefficients = np.asarray(data[method]).T

    def cumulative_ul(self, radius_mm: ArrayLike) -> _Result:
        """Full-circle cumulative µL at one or more radii in mm."""
        r = np.asarray(radius_mm, dtype=np.float64)
        if not np.all((_RADII[0] <= r) & (r <= _RADII[-1])):
            raise ValueError("radius outside calibrated range")
        i = np.maximum(0, np.searchsorted(_RADII, r) - 1)
        t = (r - _RADII[i]) / (_RADII[i + 1] - _RADII[i])
        a, b, c, d = self._coefficients[:, i]
        value = a + t * (b + t * (c + t * d))
        high = self._values[i + 1]
        # Use the exact calibration value at every upper boundary.
        return _result(np.where(r == _RADII[i + 1], high, np.clip(value, a, high)))

    def volume_ul(
        self, inner_mm: ArrayLike, outer_mm: ArrayLike, span_deg: ArrayLike
    ) -> _Result:
        """Volume in µL. Inputs broadcast together and any invalid sector raises ValueError."""
        inner, outer, span = np.broadcast_arrays(
            *(np.asarray(x, dtype=np.float64) for x in (inner_mm, outer_mm, span_deg))
        )
        if np.any(inner > outer):
            raise ValueError("inner radius exceeds outer radius")
        if not np.all((0 <= span) & (span <= 360)):
            raise ValueError("span must be between 0 and 360 degrees")
        delta = self.cumulative_ul(outer) - self.cumulative_ul(inner)
        return _result(np.maximum(0.0, delta) * (span / 360.0))
