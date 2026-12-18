import numpy as np
from numpy.typing import NDArray

CALIBRATION_REVISION: int
COUNTING_REVISION: int

class Model:
    def __init__(self, total_ul: float, method: str) -> None: ...
    @property
    def source(self) -> str: ...
    def cumulative(self, r: NDArray[np.float64]) -> NDArray[np.float64]: ...
    def volume(
        self,
        inner: NDArray[np.float64],
        outer: NDArray[np.float64],
        span: NDArray[np.float64],
    ) -> NDArray[np.float64]: ...
    def select(
        self, points: NDArray[np.float64], rotation_deg: float, start_second: bool
    ) -> tuple[str, list[list[int]], list[int], float]: ...
