use numpy::{IntoPyArray, PyArray1, PyReadonlyArrayDyn};
use pyo3::{exceptions::PyValueError, prelude::*};
use spiral_plate::{
    Error, Interpolation, Profile,
    counting::COUNTING_REVISION,
    wasp::{CALIBRATION_REVISION, StandardLog},
};

type SelectionFields = (&'static str, [[usize; 6]; 2], Vec<usize>, f64);

fn invalid(e: Error) -> PyErr {
    PyValueError::new_err(e.to_string())
}

#[pyclass(frozen, module = "spiral_plate._native")]
struct Model {
    setting: StandardLog,
    profile: Profile,
}

#[pymethods]
impl Model {
    #[new]
    fn new(total_ul: f64, method: &str) -> PyResult<Self> {
        let setting = match total_ul {
            50. => StandardLog::Ul50,
            100. => StandardLog::Ul100,
            200. => StandardLog::Ul200,
            _ => return Err(PyValueError::new_err("total_ul must be 50, 100 or 200")),
        };
        let method = match method {
            "pchip" => Interpolation::Pchip,
            "uniform_area" => Interpolation::UniformArea,
            _ => return Err(PyValueError::new_err("unknown interpolation method")),
        };
        Ok(Self {
            setting,
            profile: setting.profile(method).map_err(invalid)?,
        })
    }

    #[getter]
    fn source(&self) -> &'static str {
        self.setting.source()
    }

    fn cumulative<'py>(
        &self,
        py: Python<'py>,
        r: PyReadonlyArrayDyn<'py, f64>,
    ) -> PyResult<Bound<'py, PyArray1<f64>>> {
        let values = r
            .as_array()
            .iter()
            .map(|&x| self.profile.cumulative_ul(x))
            .collect::<Result<Vec<_>, _>>()
            .map_err(invalid)?;
        Ok(values.into_pyarray(py))
    }

    fn volume<'py>(
        &self,
        py: Python<'py>,
        inner: PyReadonlyArrayDyn<'py, f64>,
        outer: PyReadonlyArrayDyn<'py, f64>,
        span: PyReadonlyArrayDyn<'py, f64>,
    ) -> PyResult<Bound<'py, PyArray1<f64>>> {
        let (a, b, s) = (inner.as_array(), outer.as_array(), span.as_array());
        if a.shape() != b.shape() || b.shape() != s.shape() {
            return Err(PyValueError::new_err("inconsistent shapes"));
        }
        let values = a
            .iter()
            .zip(b.iter())
            .zip(s.iter())
            .map(|((&x, &y), &z)| self.profile.volume_ul(x, y, z))
            .collect::<Result<Vec<_>, _>>()
            .map_err(invalid)?;
        Ok(values.into_pyarray(py))
    }

    fn select(
        &self,
        points: numpy::PyReadonlyArray2<'_, f64>,
        rotation_deg: f64,
        start_second: bool,
    ) -> PyResult<SelectionFields> {
        let rows = points.as_array();
        if rows.ncols() != 2 {
            return Err(PyValueError::new_err("centroids_mm must have shape (N, 2)"));
        }
        let points: Vec<_> = rows
            .rows()
            .into_iter()
            .map(|row| [row[0], row[1]])
            .collect();
        let result = self
            .setting
            .select(&points, rotation_deg, start_second)
            .map_err(invalid)?;
        Ok((
            result.region,
            result.band_counts,
            result.indices,
            result.volume_ul,
        ))
    }
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Model>()?;
    m.add("CALIBRATION_REVISION", CALIBRATION_REVISION)?;
    m.add("COUNTING_REVISION", COUNTING_REVISION)?;
    Ok(())
}
