"""The value for data that is not there."""

from typing import Any, Self


class Undefined:
    """What DTL gives for data that is not there. It is false, and differs from
    None, which is DTL's null. There is only one, so `is` can test for it."""

    __slots__ = ()
    _only: "Undefined | None" = None

    def __new__(cls) -> Self:
        if cls._only is None:
            cls._only = super().__new__(cls)
        return cls._only  # type: ignore[return-value]

    def __repr__(self) -> str:
        return "dtl.undefined"

    def __bool__(self) -> bool:
        return False

    def __reduce__(self) -> tuple[Any, ...]:
        # A copy, also one that was pickled, is the same one.
        return (Undefined, ())


undefined = Undefined()
