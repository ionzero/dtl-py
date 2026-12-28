//! Copying DTL values out to Python.

use crate::encode::decimal;
use crate::state::Format;
use dtl::values::{Number, Value};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString};

pub static UNDEFINED: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

pub fn decode<'py>(py: Python<'py>, value: &Value, format: &Format) -> PyResult<Bound<'py, PyAny>> {
    Ok(match value {
        Value::Undefined => UNDEFINED.import(py, "dtl._undefined", "undefined")?.clone(),
        Value::Null => py.None().into_bound(py),
        Value::Boolean(value) => PyBool::new(py, *value).to_owned().into_any(),
        Value::Number(number) => decode_number(py, number, format)?,
        Value::Text(text) => PyString::new(py, text).into_any(),
        Value::Bytes(bytes) => PyBytes::new(py, bytes).into_any(),
        Value::Array(items) => {
            let list = PyList::empty(py);
            for item in items.iter() {
                list.append(decode(py, &item, format)?)?;
            }
            list.into_any()
        }
        Value::Object(fields) => {
            let dict = PyDict::new(py);
            for (key, field) in fields.iter() {
                dict.set_item(&*key, decode(py, &field, format)?)?;
            }
            dict.into_any()
        }
        Value::Regex(regex) => {
            PyString::new(py, &format!("/{}/{}", regex.pattern, regex.flags)).into_any()
        }
    })
}

fn decode_number<'py>(
    py: Python<'py>,
    number: &Number,
    format: &Format,
) -> PyResult<Bound<'py, PyAny>> {
    if number.is_whole() {
        if let Some(number) = number.to_i64() {
            return Ok(number.into_pyobject(py)?.into_any());
        }
        return py.get_type::<PyInt>().call1((number.to_string(),));
    }
    if format.decimal {
        return decimal(py)?.call1((number.to_string(),));
    }
    Ok(PyFloat::new(py, number.to_f64()).into_any())
}
