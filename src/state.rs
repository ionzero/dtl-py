//! What one run shares with the Python code that it calls.

use crate::options::Choices;
use dtl::Error;
use pyo3::prelude::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often a run looks for Ctrl-C, and calls the `stop` option.
const PAUSE: Duration = Duration::from_millis(20);

/// How data goes to Python and back.
#[derive(Default)]
pub struct Format {
    /// Give numbers that are not whole as `Decimal`.
    pub decimal: bool,
    /// Turns other things into data, as for `json.dumps()`.
    pub default: Option<Py<PyAny>>,
}

pub struct State {
    pub format: Format,
    /// What the `context` option was given.
    pub context: Option<Py<PyAny>>,
    stop: Option<Py<PyAny>>,
    /// The first exception that Python code raised.
    raised: Mutex<Option<PyErr>>,
}

impl State {
    pub fn new(choices: &mut Choices) -> Arc<Self> {
        Arc::new(State {
            format: std::mem::take(&mut choices.format),
            context: choices.context.take(),
            stop: choices.stop.take(),
            raised: Mutex::new(None),
        })
    }

    /// Remembers an exception. The run stops, and then the exception goes on.
    pub fn raise(&self, error: PyErr) {
        self.raised.lock().unwrap().get_or_insert(error);
    }

    pub fn has_raised(&self) -> bool {
        self.raised.lock().unwrap().is_some()
    }

    /// Uses what Python code gives, or remembers what it raised.
    pub fn accept<T>(&self, result: PyResult<T>) -> Option<T> {
        result.map_err(|error| self.raise(error)).ok()
    }

    /// The exception for a run that did not finish.
    pub fn exception(&self, py: Python, error: &Error) -> PyErr {
        let raised = self.raised.lock().unwrap().take();
        raised.unwrap_or_else(|| crate::error::from_core(py, error))
    }

    /// Makes the function that tells the core whether to stop.
    pub fn watch(&self) -> impl Fn() -> bool + Sync + '_ {
        let next = Mutex::new(Instant::now() + PAUSE);
        move || {
            if self.has_raised() {
                return true;
            }
            if Instant::now() < *next.lock().unwrap() {
                return false;
            }
            let stops = Python::attach(|py| self.accept(self.is_stopped(py)));
            *next.lock().unwrap() = Instant::now() + PAUSE;
            stops.unwrap_or(true)
        }
    }

    fn is_stopped(&self, py: Python) -> PyResult<bool> {
        // This runs signal handlers, if this is the main thread. The one for
        // Ctrl-C raises KeyboardInterrupt.
        py.check_signals()?;
        self.stop.as_ref().map_or(Ok(false), |stop| stop.bind(py).call0()?.is_truthy())
    }
}
