"""Runs transforms written in DTL, the Data Transformation Language.

    import dtl

    dtl.apply({"price": 2.5, "quantity": 4}, "(: $price * $quantity :)")   # 10

An Engine has its own helpers and settings:

    engine = dtl.Engine(timezone="America/Denver", time_limit=1.0)

    @engine.helper("price_of", "string")
    def price_of(name):
        return prices.get(name, dtl.undefined)

    engine.apply(order, "(: price_of($item) * $quantity :)")

Data goes in and comes out as ordinary Python data. Results are always a complete
copy. Data that is not there is `dtl.undefined`, which is not an error.
"""

from ._core import Call, Engine, Value, __version__, host_control
from ._errors import (
    Error,
    LimitError,
    ParseError,
    RegexError,
    RegexTimeLimitError,
    StoppedError,
    TetchyError,
    TimeLimitError,
    TimezoneError,
    TooDeepError,
    TooLargeError,
    UnknownHelperError,
)
from ._report import Problem, Report
from ._undefined import undefined

_engine = Engine()

apply = _engine.apply
apply_json = _engine.apply_json
validate = _engine.validate

__all__ = [
    "Call",
    "Engine",
    "Error",
    "LimitError",
    "ParseError",
    "Problem",
    "RegexError",
    "RegexTimeLimitError",
    "Report",
    "StoppedError",
    "TetchyError",
    "TimeLimitError",
    "TimezoneError",
    "TooDeepError",
    "TooLargeError",
    "UnknownHelperError",
    "Value",
    "apply",
    "apply_json",
    "host_control",
    "undefined",
    "validate",
]
