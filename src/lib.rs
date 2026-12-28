//! The Python package. `package/dtl/_core.pyi` describes everything in it; the
//! comments here are only about how it is made.
//!
//! This translates between Python and DTL, and contains no DTL rules. The GIL is
//! released while a transform runs, and taken back when it needs Python.

mod decode;
mod encode;
mod engine;
mod error;
mod helper;
mod host;
mod options;
mod state;
mod value;

use pyo3::pymodule;

#[pymodule]
mod _core {
    #[pymodule_export]
    use crate::engine::Engine;
    #[pymodule_export]
    use crate::helper::Call;
    #[pymodule_export]
    use crate::host::{host_control, HostControl};
    #[pymodule_export]
    use crate::value::Value;

    use pyo3::prelude::*;

    #[pymodule_init]
    fn init(module: &Bound<PyModule>) -> PyResult<()> {
        module.add("__version__", env!("CARGO_PKG_VERSION"))
    }
}
