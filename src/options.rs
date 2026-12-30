//! Reading the options, which `Engine()` and `apply()` both take as keywords.

use crate::state::{Format, State};
use dtl::values::Value;
use dtl::Settings;
use pyo3::exceptions::{PyDeprecationWarning, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};
use std::ffi::CString;
use std::sync::Arc;
use std::time::Duration;

#[derive(Default)]
pub struct Choices {
    pub settings: Settings,
    pub timezone: Option<String>,
    pub format: Format,
    pub debug: Option<Py<PyAny>>,
    pub warn: Option<Py<PyAny>>,
    pub clock: Option<Py<PyAny>>,
    pub random: Option<Py<PyAny>>,
    pub context: Option<Py<PyAny>>,
    pub stop: Option<Py<PyAny>>,
}

impl Choices {
    /// Reads options on top of these.
    pub fn read(&mut self, options: &Bound<PyDict>) -> PyResult<()> {
        for (name, value) in options {
            let name: Bound<PyString> = name.cast_into()?;
            self.set(&name.to_string_lossy(), &value)?;
        }
        Ok(())
    }

    fn set(&mut self, name: &str, value: &Bound<PyAny>) -> PyResult<()> {
        let settings = &mut self.settings;
        match name {
            "tetchy" => settings.tetchy = value.is_truthy()?,
            "depth" => settings.depth = value.extract()?,
            "time_limit" => settings.time_limit = seconds(name, value)?,
            "regex_time_limit" => settings.regex_time_limit = seconds(name, value)?,
            "max_value_size" => settings.max_value_size = size(name, value)?,
            "max_total_size" => settings.max_total_size = size(name, value)?,
            "host_cache_size" => settings.host_cache_size = value.extract()?,
            "timezone" => self.timezone = value.extract()?,
            "decimal" => self.format.decimal = value.is_truthy()?,
            "default" => self.format.default = function(name, value)?,
            "debug" => self.debug = function(name, value)?,
            "warn" => self.warn = function(name, value)?,
            "clock" => self.clock = function(name, value)?,
            "random" => self.random = function(name, value)?,
            "stop" => self.stop = function(name, value)?,
            "context" => self.context = Some(value.clone().unbind()),
            _ => return Err(PyTypeError::new_err(format!("there is no option {name:?}"))),
        }
        Ok(())
    }

    /// A copy, to add the options of one run to.
    pub fn copy(&self, py: Python) -> Self {
        let copy = |function: &Option<Py<PyAny>>| function.as_ref().map(|f| f.clone_ref(py));
        Choices {
            settings: self.settings,
            timezone: self.timezone.clone(),
            format: Format { decimal: self.format.decimal, default: copy(&self.format.default) },
            debug: copy(&self.debug),
            warn: copy(&self.warn),
            clock: copy(&self.clock),
            random: copy(&self.random),
            context: copy(&self.context),
            stop: copy(&self.stop),
        }
    }

    /// Calls `run` with these options in the form the core uses. This is without
    /// the GIL.
    pub fn with<T>(&self, state: &Arc<State>, run: impl FnOnce(&dtl::Options) -> T) -> T {
        let usual = dtl::Options::default();
        let debug = |label: &str, value: &Value| {
            if let Some(debug) = &self.debug {
                state.accept(Python::attach(|py| {
                    debug.call1(py, (label, crate::decode::decode(py, value, &state.format)?))
                }));
            }
        };
        let warn = |advice: &str| {
            state.accept(Python::attach(|py| match &self.warn {
                Some(warn) => warn.call1(py, (advice,)).map(|_| ()),
                None => warn_as_python_does(py, advice),
            }));
        };
        let clock = || match &self.clock {
            Some(clock) => {
                let seconds = Python::attach(|py| clock.call0(py)?.extract::<f64>(py));
                (state.accept(seconds).unwrap_or_default() * 1000.0).floor() as i64
            }
            None => (usual.clock)(),
        };
        let random = |buffer: &mut [u8]| match &self.random {
            Some(random) => {
                let bytes = Python::attach(|py| random.call1(py, (buffer.len(),))?.extract(py));
                state.accept(bytes.and_then(|bytes: Vec<u8>| fill(buffer, &bytes)));
            }
            None => (usual.random)(buffer),
        };
        run(&dtl::Options {
            settings: Some(self.settings),
            timezone: self.timezone.as_deref(),
            stop: &state.watch(),
            data: Some(state),
            debug: &debug,
            warn: &warn,
            clock: &clock,
            random: &random,
        })
    }
}

/// A person can hide these warnings, or make them errors, with the `warnings` module.
fn warn_as_python_does(py: Python, advice: &str) -> PyResult<()> {
    let category = py.get_type::<PyDeprecationWarning>();
    let advice = CString::new(advice.replace('\0', " ")).expect("there is no zero in it now");
    PyErr::warn(py, &category, &advice, 1)
}

fn fill(buffer: &mut [u8], bytes: &[u8]) -> PyResult<()> {
    if bytes.len() != buffer.len() {
        let problem = format!("random() gave {} bytes, not {}", bytes.len(), buffer.len());
        return Err(PyValueError::new_err(problem));
    }
    buffer.copy_from_slice(bytes);
    Ok(())
}

fn function(name: &str, value: &Bound<PyAny>) -> PyResult<Option<Py<PyAny>>> {
    if value.is_none() {
        return Ok(None);
    }
    if !value.is_callable() {
        return Err(PyTypeError::new_err(format!("{name} must be a function")));
    }
    Ok(Some(value.clone().unbind()))
}

/// Reads a limit. `None` is no limit, and so 0 has no sensible meaning.
fn limit<T>(name: &str, value: &Bound<PyAny>, convert: impl Fn(f64) -> T) -> PyResult<Option<T>> {
    if value.is_none() {
        return Ok(None);
    }
    let number: f64 = value.extract()?;
    if number > 0.0 {
        return Ok(Some(convert(number)));
    }
    let problem = format!("{name} must be more than 0, or None for no limit");
    Err(PyValueError::new_err(problem))
}

fn seconds(name: &str, value: &Bound<PyAny>) -> PyResult<Option<Duration>> {
    // Too long to count is as good as no limit.
    let duration = |number| Duration::try_from_secs_f64(number).unwrap_or(Duration::MAX);
    limit(name, value, duration)
}

fn size(name: &str, value: &Bound<PyAny>) -> PyResult<Option<usize>> {
    limit(name, value, |number| (number as usize).max(1))
}
