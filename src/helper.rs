//! Helpers written in Python.

use crate::decode::decode;
use crate::encode::encode;
use crate::state::State;
use dtl::values::{Kind, Value};
use dtl::{Context, Error, Helper};
use pyo3::exceptions::{PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use std::cell::Cell;
use std::sync::Arc;

/// Null as a first argument counts as undefined.
const KINDS: [Kind; 8] = [
    Kind::Undefined,
    Kind::Boolean,
    Kind::Number,
    Kind::Text,
    Kind::Bytes,
    Kind::Array,
    Kind::Object,
    Kind::Regex,
];

/// Makes a helper that calls a Python function for one kind of first argument.
pub fn make(
    py: Python,
    name: &str,
    kind: &str,
    function: Py<PyAny>,
    pass_call: bool,
) -> PyResult<Helper> {
    if name.is_empty() {
        return Err(PyValueError::new_err("a helper needs a name"));
    }
    if !function.bind(py).is_callable() {
        return Err(PyTypeError::new_err("a helper must be a function"));
    }
    let known = KINDS.into_iter().find(|known| known.to_string() == kind);
    if known.is_none() && kind != "*" {
        let kinds = KINDS.map(|kind| format!("{:?}", kind.to_string())).join(", ");
        let problem = format!("there is no kind {kind:?}. It can be {kinds} or \"*\"");
        return Err(PyValueError::new_err(problem));
    }
    let owner = name.to_string();
    let body = move |context: &Context, args: &[Value]| {
        let state: &Arc<State> =
            context.host_data().and_then(|data| data.downcast_ref()).expect("every run has it");
        let result = Python::attach(|py| {
            let answer = call(py, &function, pass_call, context, state, args)?;
            encode(&answer, &state.format)
        });
        state.accept(result).ok_or_else(|| {
            let message = "it raised an exception".to_string();
            Error::Helper { name: owner.clone(), message }
        })
    };
    let helper = Helper::new(&[name]);
    Ok(match known {
        Some(kind) => helper.on(kind, body),
        None => helper.on_any(body),
    })
}

fn call<'py>(
    py: Python<'py>,
    function: &Py<PyAny>,
    pass_call: bool,
    context: &Context,
    state: &Arc<State>,
    args: &[Value],
) -> PyResult<Bound<'py, PyAny>> {
    let mut values = Vec::with_capacity(args.len() + 1);
    let mut call = None;
    if pass_call {
        // `Leave` ends this before the context does.
        let hidden: *const Context<'static> = std::ptr::from_ref(context).cast();
        let made = Bound::new(py, Call { context: Cell::new(Some(hidden)), state: state.clone() })?;
        values.push(made.clone().into_any());
        call = Some(made);
    }
    struct Leave<'py>(Option<Bound<'py, Call>>);
    impl Drop for Leave<'_> {
        fn drop(&mut self) {
            if let Some(call) = &self.0 {
                call.borrow().context.set(None);
            }
        }
    }
    let _leave = Leave(call);
    for arg in &args[..context.argument_count()] {
        values.push(decode(py, arg, &state.format)?);
    }
    function.bind(py).call1(PyTuple::new(py, values)?)
}

/// One use of a helper, while it lasts.
#[pyclass(module = "dtl", unsendable)]
pub struct Call {
    context: Cell<Option<*const Context<'static>>>,
    state: Arc<State>,
}

/// Lets the context be used without the GIL. It stays in the same thread.
struct Here<'c>(&'c Context<'c>);
unsafe impl Send for Here<'_> {}

impl Here<'_> {
    fn transform(self, input: Value, transform: &Value) -> Result<Value, Error> {
        self.0.transform(input, transform)
    }
}

#[pymethods]
impl Call {
    #[getter]
    fn context(&self, py: Python) -> Py<PyAny> {
        self.state.context.as_ref().map_or_else(|| py.None(), |context| context.clone_ref(py))
    }

    fn transform<'py>(
        &self,
        py: Python<'py>,
        input: &Bound<PyAny>,
        transform: &Bound<PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let Some(context) = self.context.get() else {
            return Err(PyRuntimeError::new_err("the call of the helper is over"));
        };
        // The helper is still running, so its context is there.
        let here = Here(unsafe { &*context });
        let format = &self.state.format;
        let (input, transform) = (encode(input, format)?, encode(transform, format)?);
        match py.detach(|| here.transform(input, &transform)) {
            Ok(result) => decode(py, &result, format),
            Err(error) => Err(self.state.exception(py, &error)),
        }
    }
}
