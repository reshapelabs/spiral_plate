"""NumPy interface to the Rust spiral_plate library."""

from dataclasses import dataclass
from typing import Literal, overload

import numpy as np
from numpy.typing import ArrayLike, NDArray

from ._native import CALIBRATION_REVISION, COUNTING_REVISION, Model

__all__ = ["StandardLog", "Selection", "CALIBRATION_REVISION", "COUNTING_REVISION"]
_Result = float | NDArray[np.float64]


def _result(values: NDArray[np.float64], shape: tuple[int, ...]) -> _Result:
    return values.reshape(shape) if shape else values.item()


@dataclass(frozen=True, slots=True)
class Selection:
    """Selected region, individual band counts by side, input row indices and volume."""

    region: str
    band_counts: list[list[int]]
    indices: list[int]
    volume_ul: float

    @property
    def count(self) -> int:
        return len(self.indices)


class StandardLog:
    """Whitley WASP Touch standard 90 mm logarithmic profile."""

    def __init__(
        self,
        total_ul: Literal[50, 100, 200],
        method: Literal["pchip", "uniform_area"] = "pchip",
    ) -> None:
        self._model = Model(total_ul, method)

    @property
    def source(self) -> str:
        return self._model.source

    @overload
    def cumulative_ul(self, radius_mm: float) -> float: ...

    @overload
    def cumulative_ul(self, radius_mm: ArrayLike) -> _Result: ...

    def cumulative_ul(self, radius_mm: ArrayLike) -> _Result:
        """Full-circle cumulative µL at one or more radii in mm."""
        r = np.asarray(radius_mm, dtype=np.float64)
        return _result(self._model.cumulative(r), r.shape)

    @overload
    def volume_ul(self, inner_mm: float, outer_mm: float, span_deg: float) -> float: ...

    @overload
    def volume_ul(
        self, inner_mm: ArrayLike, outer_mm: ArrayLike, span_deg: ArrayLike
    ) -> _Result: ...

    def volume_ul(
        self, inner_mm: ArrayLike, outer_mm: ArrayLike, span_deg: ArrayLike
    ) -> _Result:
        """Volume in µL. Inputs broadcast together and any invalid sector raises ValueError."""
        args = np.broadcast_arrays(
            *(np.asarray(x, dtype=np.float64) for x in (inner_mm, outer_mm, span_deg))
        )
        return _result(self._model.volume(*args), args[0].shape)

    def select(
        self,
        centroids_mm: ArrayLike,
        *,
        rotation_deg: float = 0.0,
        start_second: bool = False,
    ) -> Selection:
        """Select rows of an (N, 2) array of centered (x, y) coordinates in mm, y down."""
        points = np.asarray(centroids_mm, dtype=np.float64)
        if points.shape == (0,):
            points = points.reshape(0, 2)
        if points.ndim != 2:
            raise ValueError("centroids_mm must have shape (N, 2)")
        return Selection(*self._model.select(points, rotation_deg, start_second))
