"""What `@engine.helper(...)` returns."""

from collections.abc import Callable
from typing import Any, TypeVar

from ._core import Engine

Function = TypeVar("Function", bound=Callable[..., Any])


def decorator(
    engine: Engine, name: str, kind: str, pass_call: bool
) -> Callable[[Function], Function]:
    def register(function: Function) -> Function:
        engine.register(name, kind, function, pass_call=pass_call)
        return function

    return register
