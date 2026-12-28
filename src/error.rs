//! Turning what stops a transform into a Python exception.

use dtl::Error;
use pyo3::prelude::*;

/// Makes an exception of the class with this name in `_errors.py`.
pub fn exception(py: Python, class: &str, message: String) -> PyErr {
    let make = || py.import("dtl._errors")?.getattr(class)?.call1((message,));
    make().map_or_else(|error| error, PyErr::from_value)
}

pub fn from_core(py: Python, error: &Error) -> PyErr {
    let class = match error {
        Error::Parse { .. } => "ParseError",
        Error::Regex { .. } | Error::RegexFailed { .. } => "RegexError",
        Error::UnknownHelper(_) => "UnknownHelperError",
        Error::UnknownTimezone(_) => "TimezoneError",
        Error::Unusable(_) | Error::MissingPath { .. } => "TetchyError",
        Error::Stopped => "StoppedError",
        Error::TimeLimit { .. } => "TimeLimitError",
        Error::RegexTimeLimit { .. } => "RegexTimeLimitError",
        Error::TooDeep { .. } => "TooDeepError",
        Error::TooLarge { .. } | Error::RangeTooLong { .. } => "TooLargeError",
        // These come from Python, and `State` has the exception behind them.
        Error::Helper { .. } | Error::Host { .. } => "Error",
    };
    exception(py, class, error.to_string())
}

pub fn too_deep(py: Python) -> PyErr {
    from_core(py, &Error::TooDeep { limit: dtl::MAX_DATA_DEPTH })
}
