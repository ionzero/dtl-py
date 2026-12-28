//! `dtl.Value`: data that has already been given to DTL.

use crate::decode::decode;
use crate::encode::encode;
use crate::state::Format;
use dtl::values::{from_json, to_json};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyType;

#[pyclass(module = "dtl", frozen)]
pub struct Value(pub dtl::Value);

#[pymethods]
impl Value {
    #[new]
    #[pyo3(signature = (data, *, default=None))]
    fn new(data: &Bound<PyAny>, default: Option<Py<PyAny>>) -> PyResult<Self> {
        encode(data, &Format { default, ..Format::default() }).map(Value)
    }

    #[classmethod]
    fn from_json(_class: &Bound<PyType>, text: &Bound<PyAny>) -> PyResult<Self> {
        let json = match text.extract::<&[u8]>() {
            Ok(bytes) => serde_json::from_slice(bytes),
            Err(_) => serde_json::from_str(&text.extract::<std::borrow::Cow<str>>()?),
        };
        match json {
            Ok(json) => Ok(Value(from_json(json))),
            Err(problem) => Err(PyValueError::new_err(format!("malformed JSON: {problem}"))),
        }
    }

    fn to_json(&self) -> Option<String> {
        json(&self.0)
    }

    #[pyo3(signature = (*, decimal=false))]
    fn data<'py>(&self, py: Python<'py>, decimal: bool) -> PyResult<Bound<'py, PyAny>> {
        decode(py, &self.0, &Format { decimal, ..Format::default() })
    }
}

/// Nothing for undefined, which JSON does not have.
pub fn json(value: &dtl::Value) -> Option<String> {
    to_json(value).map(|json| json.to_string())
}
