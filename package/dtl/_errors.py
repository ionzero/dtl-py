"""What can stop a transform.

An exception from a helper of yours, or from data given to host_control(), is not
turned into one of these. It comes out of apply() as it is.
"""


class Error(Exception):
    """Why a transform did not give a result."""


class ParseError(Error):
    """An expression is malformed."""


class RegexError(Error):
    """A regex is malformed, or PCRE2 could not match it."""


class UnknownHelperError(Error):
    """A transform used a helper that does not exist."""


class TimezoneError(Error):
    """The `timezone` option has an unknown name."""


class TetchyError(Error):
    """Tetchy mode refused a missing path or an unsuitable type."""


class StoppedError(Error):
    """The function in the `stop` option returned true."""


class LimitError(Error):
    """A transform reached one of the limits."""


class TimeLimitError(LimitError):
    """The run took longer than `time_limit`."""


class RegexTimeLimitError(LimitError):
    """One regex match took longer than `regex_time_limit`."""


class TooDeepError(LimitError):
    """Transforms or data are nested too deep."""


class TooLargeError(LimitError):
    """A transform made more data than the limits on size allow."""
