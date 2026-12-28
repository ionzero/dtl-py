"""What validate() finds."""

from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class Problem:
    path: str
    """Where the expression is, such as `$.out.total`."""
    expression: str
    message: str
    line: int | None = None
    """Where in the expression, from 1. None if this is about all of it."""
    column: int | None = None


@dataclass(frozen=True)
class Report:
    errors: list[Problem]
    """What makes the transform invalid: malformed expressions and regexes."""
    warnings: list[Problem]
    """What may matter when it runs, such as a helper that this engine lacks."""
    helpers: list[str]
    """The names of all the helpers that the transform calls."""

    @property
    def is_valid(self) -> bool:
        return not self.errors


def make_report(found: dict[str, Any]) -> Report:
    """Makes a Report from what the core says."""

    def problem(entry: dict[str, Any]) -> Problem:
        about = entry["problem"]
        if isinstance(about, str):
            return Problem(entry["path"], entry["expression"], about)
        place = about["line"], about["column"]
        return Problem(entry["path"], entry["expression"], about["message"], *place)

    errors, warnings = ([problem(entry) for entry in found[kind]] for kind in ("errors", "warnings"))
    return Report(errors, warnings, found["helpers"])
