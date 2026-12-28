//! Input that stays in Python (`host_control`).

use crate::encode::{encode, scalar, text_of_key};
use crate::state::State;
use dtl::values::host::{Host, Reply, Step};
use pyo3::exceptions::{PyIndexError, PyKeyError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyMapping, PySequence, PyTuple};
use std::sync::{Arc, Mutex};

/// A dict or list with at most this much in it, and no others inside, is copied
/// whole. That is faster than to be asked for each field.
const MAX_RECORD: usize = 32;

#[pyclass(module = "dtl", frozen)]
pub struct HostControl(Py<PyAny>);

#[pyfunction]
pub fn host_control(data: Py<PyAny>) -> HostControl {
    HostControl(data)
}

pub struct InPlace {
    root: Py<PyAny>,
    state: Arc<State>,
    /// The way to what was read last. The next is often near it.
    trail: Mutex<Vec<(Step, Py<PyAny>)>>,
}

impl InPlace {
    pub fn new(host: &HostControl, state: Arc<State>, py: Python) -> Self {
        InPlace { root: host.0.clone_ref(py), state, trail: Mutex::default() }
    }

    /// Asks Python something. If it raises an exception, that ends the run.
    fn ask<T>(&self, question: impl FnOnce(Python) -> PyResult<T>) -> Result<T, String> {
        let answer = Python::attach(question);
        self.state.accept(answer).ok_or_else(|| "it raised an exception".to_string())
    }

    fn find<'py>(&self, py: Python<'py>, path: &[Step]) -> PyResult<Option<Bound<'py, PyAny>>> {
        let mut trail = std::mem::take(&mut *self.trail.lock().unwrap());
        let shared = trail.iter().zip(path).take_while(|((step, _), other)| step == *other).count();
        trail.truncate(shared);
        let mut at = trail.last().map_or(&self.root, |(_, data)| data).bind(py).clone();
        for step in &path[shared..] {
            let Some(next) = step_into(&at, step)? else { return Ok(None) };
            trail.push((step.clone(), next.clone().unbind()));
            at = next;
        }
        *self.trail.lock().unwrap() = trail;
        Ok(Some(at))
    }
}

impl Host for InPlace {
    fn read(&self, path: &[Step]) -> Result<Reply, String> {
        self.ask(|py| match self.find(py, path)? {
            Some(data) => describe(&data, &self.state),
            None => Ok(Reply::Value(dtl::Value::Undefined)),
        })
    }

    fn keys(&self, path: &[Step]) -> Result<Vec<Arc<str>>, String> {
        self.ask(|py| match self.find(py, path)? {
            Some(data) => data.try_iter()?.map(|key| text_of_key(&key?)).collect(),
            None => Ok(Vec::new()),
        })
    }
}

/// Says what there is. This looks for the same types as `encode`.
fn describe(data: &Bound<PyAny>, state: &State) -> PyResult<Reply> {
    if let Some(value) = scalar(data)? {
        return Ok(Reply::Value(value));
    }
    if let Ok(fields) = data.cast::<PyDict>() {
        if !is_record(fields.len(), || fields.values().iter())? {
            return Ok(Reply::Object);
        }
    } else if let Ok(items) = data.cast::<PyList>() {
        if !is_record(items.len(), || items.iter())? {
            return Ok(Reply::Array { length: items.len() });
        }
    } else if let Ok(items) = data.cast::<PyTuple>() {
        if !is_record(items.len(), || items.iter())? {
            return Ok(Reply::Array { length: items.len() });
        }
    } else if data.cast::<PyMapping>().is_ok() {
        // Another class may do a lot of work for each field, so it is only asked
        // for those that are used.
        return Ok(Reply::Object);
    } else if let Ok(items) = data.cast::<PySequence>() {
        return Ok(Reply::Array { length: items.len()? });
    }
    encode(data, &state.format).map(Reply::Value)
}

fn is_record<'py, I: Iterator<Item = Bound<'py, PyAny>>>(
    length: usize,
    items: impl FnOnce() -> I,
) -> PyResult<bool> {
    if length > MAX_RECORD {
        return Ok(false);
    }
    for item in items() {
        if scalar(&item)?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

fn step_into<'py>(data: &Bound<'py, PyAny>, step: &Step) -> PyResult<Option<Bound<'py, PyAny>>> {
    match step {
        Step::Index(index) if data.cast::<PySequence>().is_ok() => {
            found(data.py(), data.get_item(index))
        }
        Step::Key(key) => {
            let get = |key: Bound<'py, PyAny>| match data.cast::<PyDict>() {
                Ok(fields) => fields.get_item(key),
                Err(_) if data.cast::<PyMapping>().is_ok() => found(data.py(), data.get_item(key)),
                Err(_) => Ok(None),
            };
            let py = data.py();
            match get(key.as_ref().into_pyobject(py)?.into_any())? {
                Some(field) => Ok(Some(field)),
                None => other_key(py, key)?.map_or(Ok(None), get),
            }
        }
        Step::Index(_) => Ok(None),
    }
}

/// The key that `text_of_key` writes like this, if it is not text.
fn other_key<'py>(py: Python<'py>, key: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
    Ok(match key {
        "true" | "false" => Some((key == "true").into_pyobject(py)?.to_owned().into_any()),
        "null" => Some(py.None().into_bound(py)),
        _ => match key.parse::<i64>() {
            Ok(number) => Some(number.into_pyobject(py)?.into_any()),
            Err(_) => None,
        },
    })
}

/// Nothing, if there is no such field or item.
fn found<'py>(
    py: Python<'py>,
    result: PyResult<Bound<'py, PyAny>>,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    match result {
        Ok(data) => Ok(Some(data)),
        Err(error) => {
            if error.is_instance_of::<PyKeyError>(py) || error.is_instance_of::<PyIndexError>(py) {
                Ok(None)
            } else {
                Err(error)
            }
        }
    }
}
