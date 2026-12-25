//! Python module `pyrmatharchgeom._native_pyo3`: the error classes of the ctypes layer
//! (`pyrmatharchgeom._errors`) and the map from a core [`Error`] to those classes.
//!
//! The classes have the names, bases, attributes and `kind_value` numbers of the ctypes layer. A
//! core error gets the status code that the C library gives for it: the kind plus
//! `256 * (position + 1)` when the input name belongs to a parameter.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_arch_geom::{Error, pitch};

mod keep;

/// The full name of this module.
const MODULE: &str = "pyrmatharchgeom._native_pyo3";
/// Status of an invalid input.
const INVALID_INPUT: i32 = 1;
/// Status of a result that is not finite.
const NOT_FINITE: i32 = 2;
/// Status of an error variant unknown to this version.
const UNKNOWN_ERROR: i32 = 5;
/// The attributes that the C detail sets only through its `set` bits; the core gives none.
const DETAIL_FIELDS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The extra built-in base of a class after `ArchGeomError`.
#[derive(Clone, Copy, Debug)]
enum Extra {
    None,
    Value,
    Arithmetic,
}

/// Name, extra base, `kind_value` and doc string of each subclass, as in `_errors.py`.
const CLASSES: [(&str, Extra, i32, &str); 5] = [
    (
        "InvalidInputError",
        Extra::Value,
        1,
        "An input is invalid (kind 1).",
    ),
    (
        "NotFiniteError",
        Extra::Arithmetic,
        2,
        "A result is not finite (kind 2).",
    ),
    (
        "NullPointerError",
        Extra::None,
        3,
        "A pointer is null (kind 3).",
    ),
    (
        "PanicError",
        Extra::None,
        4,
        "The library caught a panic (kind 4).",
    ),
    (
        "UnknownError",
        Extra::None,
        5,
        "An error unknown to this version (kind 5).",
    ),
];

/// Makes one class with the built-in `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    kind_value: i32,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("kind_value", kind_value)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The class name of a status, as `_errors.check` chooses it.
fn class_name(kind: i32) -> &'static str {
    CLASSES
        .iter()
        .find(|class| class.2 == kind)
        .map_or("UnknownError", |class| class.0)
}

/// The kind name of a status, as `rm_archgeom_error_kind_name` gives it.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        1 => "invalid_input",
        2 => "not_finite",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// The Python exception of a non-zero status with the field name and reason of the detail.
fn status_error(
    m: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let py = m.py();
    let kind = status & 255;
    let name = kind_name(kind);
    let class = m.getattr(class_name(kind))?;
    let error = class.call1((format!("{name}: {field}: {reason}"),))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", name)?;
    error.setattr("name", field)?;
    error.setattr("reason", reason)?;
    let position = (status >= 256).then_some((status >> 8) - 1);
    error.setattr("position", position)?;
    for detail in DETAIL_FIELDS {
        error.setattr(detail, py.None())?;
    }
    Ok(PyErr::from_value(error))
}

/// The status that the C library gives for a core error; `params` lists the core input names
/// of each parameter, and the first match is the position.
fn error_status(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => params
            .iter()
            .position(|names| names.contains(name))
            .and_then(|p| i32::try_from(p).ok())
            .and_then(|p| p.checked_add(1))
            .and_then(|p| p.checked_mul(256))
            .and_then(|p| p.checked_add(INVALID_INPUT))
            .unwrap_or(INVALID_INPUT),
        Error::NotFinite => NOT_FINITE,
        _ => UNKNOWN_ERROR,
    }
}

/// The Python exception of a core error, with the class that the ctypes layer raises for the
/// same C status.
fn core_error(m: &Bound<'_, PyModule>, e: &Error, params: &[&[&str]]) -> PyErr {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        _ => ("", ""),
    };
    status_error(m, error_status(e, params), field, reason).unwrap_or_else(|error| error)
}

/// Raises the error class of a non-zero status, as `pyrmatharchgeom._errors.check` does.
#[pyfunction]
#[pyo3(pass_module)]
fn check_status(m: &Bound<'_, PyModule>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(status_error(m, status, field, reason)?)
}

/// Raises the error of a real core call: `"invalid_input"` (`pitch_angle(-1, 1)`) or
/// `"not_finite"` (`rafter_length(1e308, 1e308)`); any other case returns `None`.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_core_error(m: &Bound<'_, PyModule>, case: &str) -> PyResult<()> {
    let (result, params): (Result<f64, Error>, &[&[&str]]) = match case {
        "invalid_input" => (pitch::pitch_angle(-1.0, 1.0), &[&["rise"], &["run"]]),
        "not_finite" => (pitch::rafter_length(1e308, 1e308), &[&["run"], &["pitch"]]),
        _ => return Ok(()),
    };
    result.map(|_| ()).map_err(|e| core_error(m, &e, params))
}

/// One scalar function of the core in the f64 and f32 forms. The GIL is released around the
/// core call (pure math, no Python callback); an error gets the class and status that the
/// ctypes layer raises, with each parameter name as the input name of its position.
macro_rules! scalar_fn {
    ($doc:literal, $name:ident, $name_f32:ident, $core:path, ($($a:ident),*)) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(m: &Bound<'_, PyModule>, $($a: f64),*) -> PyResult<f64> {
            m.py()
                .detach(|| $core($($a),*))
                .map_err(|e| core_error(m, &e, &[$(&[stringify!($a)]),*]))
        }

        #[doc = $doc]
        #[doc = " Single precision."]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name_f32(m: &Bound<'_, PyModule>, $($a: f32),*) -> PyResult<f32> {
            m.py()
                .detach(|| $core($($a),*))
                .map_err(|e| core_error(m, &e, &[$(&[stringify!($a)]),*]))
        }
    };
}

// Source module `pitch` (src/pitch.rs).
scalar_fn!(
    "The angle of a slope, in radians.",
    pitch_angle,
    pitch_angle_f32,
    pitch::pitch_angle,
    (rise, run)
);
scalar_fn!(
    "The pitch from an angle in radians.",
    pitch_from_angle,
    pitch_from_angle_f32,
    pitch::pitch_from_angle,
    (angle)
);
scalar_fn!(
    "The dimensionless slope factor.",
    slope_factor,
    slope_factor_f32,
    pitch::slope_factor,
    (pitch)
);
scalar_fn!(
    "The rafter length, in length units.",
    rafter_length,
    rafter_length_f32,
    pitch::rafter_length,
    (run, pitch)
);

/// The module `pyrmatharchgeom._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = make_class(
        py,
        "ArchGeomError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        0,
        "A call failed; the attributes carry the C code and detail of that call.",
    )?;
    m.add("ArchGeomError", &base)?;
    for (name, extra, kind_value, doc) in CLASSES {
        let bases = match extra {
            Extra::None => PyTuple::new(py, [&base])?,
            Extra::Value => PyTuple::new(py, [&base, py.get_type::<PyValueError>().as_any()])?,
            Extra::Arithmetic => {
                PyTuple::new(py, [&base, py.get_type::<PyArithmeticError>().as_any()])?
            }
        };
        m.add(name, make_class(py, name, &bases, kind_value, doc)?)?;
    }
    m.add_function(wrap_pyfunction!(check_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    for function in [
        wrap_pyfunction!(pitch_angle, m)?,
        wrap_pyfunction!(pitch_angle_f32, m)?,
        wrap_pyfunction!(pitch_from_angle, m)?,
        wrap_pyfunction!(pitch_from_angle_f32, m)?,
        wrap_pyfunction!(slope_factor, m)?,
        wrap_pyfunction!(slope_factor_f32, m)?,
        wrap_pyfunction!(rafter_length, m)?,
        wrap_pyfunction!(rafter_length_f32, m)?,
    ] {
        m.add_function(function)?;
    }
    Ok(())
}
