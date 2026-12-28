//! `dtl.Engine`: running and checking transforms.

use crate::decode::decode;
use crate::encode::encode;
use crate::host::{HostControl, InPlace};
use crate::options::Choices;
use crate::state::State;
use crate::{error, helper, value};
use dtl::values::{to_json, Value};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};
use std::sync::{Arc, Mutex};

#[pyclass(module = "dtl", frozen)]
pub struct Engine {
    /// A run holds on to the engine it started with. Adding a helper while there
    /// are runs makes a new one, and leaves theirs as it was.
    core: Mutex<Arc<dtl::Engine>>,
    choices: Choices,
}

#[pymethods]
impl Engine {
    #[new]
    #[pyo3(signature = (**options))]
    fn new(py: Python, options: Option<&Bound<PyDict>>) -> PyResult<Self> {
        let mut choices = Choices::default();
        options.map_or(Ok(()), |options| choices.read(options))?;
        let mut core = dtl::Engine::new();
        if let Some(timezone) = &choices.timezone {
            // This finds a mistake in the name now, and not at the first run.
            core.set_timezone(timezone).map_err(|problem| error::from_core(py, &problem))?;
        }
        Ok(Engine { core: Mutex::new(Arc::new(core)), choices })
    }

    #[pyo3(signature = (data, transform, name=None, **options))]
    fn apply<'py>(
        &self,
        py: Python<'py>,
        data: &Bound<PyAny>,
        transform: &Bound<PyAny>,
        name: Option<&str>,
        options: Option<&Bound<PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (result, state) = self.run(py, data, transform, name, options)?;
        decode(py, &result, &state.format)
    }

    #[pyo3(signature = (data, transform, name=None, **options))]
    fn apply_json(
        &self,
        py: Python,
        data: &Bound<PyAny>,
        transform: &Bound<PyAny>,
        name: Option<&str>,
        options: Option<&Bound<PyDict>>,
    ) -> PyResult<Option<String>> {
        let (result, _) = self.run(py, data, transform, name, options)?;
        Ok(py.detach(|| value::json(&result)))
    }

    #[pyo3(signature = (name, kind, function, *, pass_call=false))]
    fn register(
        &self,
        py: Python,
        name: &str,
        kind: &str,
        function: Py<PyAny>,
        pass_call: bool,
    ) -> PyResult<()> {
        let helper = helper::make(py, name, kind, function, pass_call)?;
        Arc::make_mut(&mut self.core.lock().unwrap()).register(helper);
        Ok(())
    }

    #[pyo3(signature = (name, kind="*", *, pass_call=false))]
    fn helper<'py>(
        this: &Bound<'py, Self>,
        name: &Bound<'py, PyString>,
        kind: &str,
        pass_call: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let decorator = this.py().import("dtl._decorator")?.getattr("decorator")?;
        decorator.call1((this, name, kind, pass_call))
    }

    fn validate<'py>(
        &self,
        py: Python<'py>,
        transform: &Bound<PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let transform = encode(transform, &self.choices.format)?;
        let core = self.core();
        let report = py.detach(|| {
            let report = core.validate(&to_json(&transform).unwrap_or_default());
            dtl::values::from_json(serde_json::to_value(report).unwrap_or_default())
        });
        let report = decode(py, &report, &self.choices.format)?;
        py.import("dtl._report")?.getattr("make_report")?.call1((report,))
    }
}

impl Engine {
    fn core(&self) -> Arc<dtl::Engine> {
        self.core.lock().unwrap().clone()
    }

    fn run(
        &self,
        py: Python,
        data: &Bound<PyAny>,
        transform: &Bound<PyAny>,
        name: Option<&str>,
        options: Option<&Bound<PyDict>>,
    ) -> PyResult<(Value, Arc<State>)> {
        let mut choices = self.choices.copy(py);
        options.map_or(Ok(()), |options| choices.read(options))?;
        let state = State::new(&mut choices);
        let transform = encode(transform, &state.format)?;
        let core = self.core();
        let result = if let Ok(host) = data.cast::<HostControl>() {
            let host = Arc::new(InPlace::new(host.get(), state.clone(), py));
            py.detach(|| {
                choices.with(&state, |options| core.apply_host(host, &transform, name, options))
            })
        } else {
            let data = encode(data, &state.format)?;
            py.detach(|| {
                choices.with(&state, |options| core.apply(&data, &transform, name, options))
            })
        };
        match result {
            Ok(result) if !state.has_raised() => Ok((result, state)),
            Ok(_) => Err(state.exception(py, &dtl::Error::Stopped)),
            Err(problem) => Err(state.exception(py, &problem)),
        }
    }
}
