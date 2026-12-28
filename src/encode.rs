//! Copying Python data into DTL.

use crate::decode::UNDEFINED;
use crate::error::too_deep;
use crate::state::Format;
use crate::value::Value as Given;
use dtl::values::{Number, Value};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{
    PyBool, PyByteArray, PyBytes, PyDict, PyFloat, PyInt, PyList, PyMapping, PySequence, PyString,
    PyTuple, PyType,
};
use std::sync::Arc;

static DECIMAL: PyOnceLock<Py<PyType>> = PyOnceLock::new();

pub fn decimal<'py>(py: Python<'py>) -> PyResult<&'py Bound<'py, PyType>> {
    DECIMAL.import(py, "decimal", "Decimal")
}

pub fn encode(data: &Bound<PyAny>, format: &Format) -> PyResult<Value> {
    encode_at(data, format, 0)
}

fn encode_at(data: &Bound<PyAny>, format: &Format, depth: usize) -> PyResult<Value> {
    // Data that contains itself ends here too.
    if depth > dtl::MAX_DATA_DEPTH {
        return Err(too_deep(data.py()));
    }
    if let Some(value) = scalar(data)? {
        return Ok(value);
    }
    let inside = |item: Bound<PyAny>| encode_at(&item, format, depth + 1);
    if let Ok(fields) = data.cast::<PyDict>() {
        let field = |(key, value)| Ok((text_of_key(&key)?, inside(value)?));
        return fields.iter().map(field).collect::<PyResult<_>>().map(Value::Object);
    }
    if let Ok(items) = data.cast::<PyList>() {
        return items.iter().map(inside).collect::<PyResult<Vec<_>>>().map(Value::from);
    }
    if let Ok(items) = data.cast::<PyTuple>() {
        return items.iter().map(inside).collect::<PyResult<Vec<_>>>().map(Value::from);
    }
    if let Ok(value) = data.cast::<Given>() {
        return Ok(value.get().0.clone());
    }
    if let Ok(fields) = data.cast::<PyMapping>() {
        let field = |key: PyResult<Bound<PyAny>>| {
            let key = key?;
            Ok((text_of_key(&key)?, inside(fields.get_item(&key)?)?))
        };
        return fields.try_iter()?.map(field).collect::<PyResult<_>>().map(Value::Object);
    }
    if let Ok(items) = data.cast::<PySequence>() {
        let items = items.try_iter()?.map(|item| inside(item?));
        return items.collect::<PyResult<Vec<_>>>().map(Value::from);
    }
    match &format.default {
        Some(default) => inside(default.bind(data.py()).call1((data,))?),
        None => Err(PyTypeError::new_err(format!(
            "{} is not data that DTL knows. The option default= can be a function that converts it",
            data.get_type().fully_qualified_name()?
        ))),
    }
}

/// Copies anything that has nothing inside it, or gives nothing for other things.
pub fn scalar(data: &Bound<PyAny>) -> PyResult<Option<Value>> {
    Ok(Some(if let Ok(text) = data.cast::<PyString>() {
        Value::Text(text_of(text))
    } else if data.is_none() {
        Value::Null
    } else if let Ok(boolean) = data.cast::<PyBool>() {
        boolean.is_true().into()
    } else if let Ok(number) = data.cast::<PyInt>() {
        whole(number)
    } else if let Ok(number) = data.cast::<PyFloat>() {
        Number::from_f64(number.value()).into()
    } else if let Ok(bytes) = data.cast::<PyBytes>() {
        Value::bytes(bytes.as_bytes())
    } else if data.is(UNDEFINED.import(data.py(), "dtl._undefined", "undefined")?) {
        Value::Undefined
    } else if data.is_instance(decimal(data.py())?)? {
        // This is undefined for NaN and infinity.
        Number::parse(&data.str()?.to_string_lossy()).into()
    } else if let Ok(bytes) = data.cast::<PyByteArray>() {
        Value::bytes(bytes.to_vec())
    } else {
        return Ok(None);
    }))
}

fn whole(number: &Bound<PyInt>) -> Value {
    if let Ok(number) = number.extract::<i64>() {
        return number.into();
    }
    // Python refuses to write numbers with thousands of digits, which are also
    // more than DTL has.
    let text = number.py().get_type::<PyInt>().call_method1("__repr__", (number,));
    text.ok().and_then(|text| Number::parse(&text.extract::<String>().ok()?)).into()
}

fn text_of(text: &Bound<PyString>) -> Arc<str> {
    // Half of a surrogate pair is not text anywhere else, and is replaced.
    text.to_string_lossy().into()
}

/// The keys of a dict that JSON can have, much as `json.dumps()` writes them.
pub fn text_of_key(key: &Bound<PyAny>) -> PyResult<Arc<str>> {
    match scalar(key)? {
        Some(Value::Text(text)) => Ok(text),
        Some(Value::Number(number)) => Ok(number.to_string().into()),
        Some(Value::Boolean(value)) => Ok(value.to_string().into()),
        Some(Value::Null) => Ok("null".into()),
        _ => {
            let kind = key.get_type().fully_qualified_name()?;
            Err(PyTypeError::new_err(format!("the keys of an object must be text, not {kind}")))
        }
    }
}
