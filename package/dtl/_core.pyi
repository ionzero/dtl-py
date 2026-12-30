"""The part of the package that is made in Rust."""

from collections.abc import Callable, Mapping, Sequence
from typing import Any, TypedDict, TypeVar, Unpack, final, type_check_only

from ._report import Report

__version__: str

_Function = TypeVar("_Function", bound=Callable[..., Any])

@type_check_only
class Options(TypedDict, total=False):
    """What Engine() uses for every run, and apply() for one."""

    timezone: str | None
    """For dates that do not say, such as America/Denver. By default the server's."""
    tetchy: bool
    """Makes missing paths and unsuitable types an error, to find mistakes."""

    time_limit: float | None
    """Seconds that a run can take. No limit by default."""
    regex_time_limit: float | None
    """Seconds that one regex match can take. 0.1 by default; None is no limit."""
    max_value_size: int | None
    """Bytes in any one value. 50 million by default; None is no limit."""
    max_total_size: int | None
    """Bytes in everything a run holds. 250 million by default; None is no limit."""
    depth: int
    """How many transforms can run inside each other. 50 by default."""
    host_cache_size: int
    """Bytes to remember of what host_control() data gave. 16 million by default."""

    decimal: bool
    """Gives numbers that are not whole as Decimal, with every digit, and not as
    float. Decimal is always accepted."""
    default: Callable[[Any], Any] | None
    """Converts other things to data, as for json.dumps()."""

    context: Any
    """Anything of yours that helpers need for this run: `call.context`."""
    stop: Callable[[], object] | None
    """Called about 50 times a second. The run stops when this returns true."""
    debug: Callable[[str, Any], object] | None
    """Receives the label and value of debug(), which otherwise go nowhere."""
    warn: Callable[[str], object] | None
    """Receives advice about transforms that work, but use something that a later version
    will not have, such as $index. Without this, it is a DeprecationWarning."""
    clock: Callable[[], float] | None
    """The time that transforms see, as from time.time()."""
    random: Callable[[int], bytes] | None
    """The random bytes that transforms use, as from os.urandom()."""

@final
class Engine:
    """Runs transforms. Any number of threads can use one at once, and other
    threads can run while a transform does. An engine remembers the expressions it
    has parsed, so keep it rather than making another."""

    def __new__(cls, **options: Unpack[Options]) -> Engine: ...
    def apply(
        self, data: Any, transform: Any, name: str | None = None, **options: Unpack[Options]
    ) -> Any:
        """Runs a transform on data, and returns a complete copy of the result.

        The transform is text, such as "(: $price * 2 :)", or a dict of named
        transforms. A dict starts at "out", or at `name`.

        Data can be None, dtl.undefined, bool, int, float, Decimal, str, bytes,
        dicts, lists, tuples, and other mappings and sequences. Results have the
        same types: int for a whole number and otherwise float, list, and dict.

        Missing data and unsuitable types are not errors. They give dtl.undefined.
        A dtl.Error means that an expression is malformed, or that a limit was
        reached. An exception from a helper comes out as it is.
        """

    def apply_json(
        self, data: Any, transform: Any, name: str | None = None, **options: Unpack[Options]
    ) -> str | None:
        """As apply(), with the result as JSON text. Bytes become base64. None
        means undefined, which JSON does not have."""

    def helper(
        self, name: str, kind: str = "*", *, pass_call: bool = False
    ) -> Callable[[_Function], _Function]:
        """Makes a function a helper that transforms can call.

            @engine.helper("shout", "string")
            def shout(text):
                return text.upper() + "!"

        `kind` is the type of first argument this is for, as typeof() names it:
        "string", "number", "array", "object", "boolean", "bytes", "regex" or
        "undefined", which is also for null; or "*" for all that have no function of
        their own. Use this again with the same name for other kinds. A built-in helper of the same
        name and kind is replaced.

        The function gets the arguments of the call. Give those that can be left out
        a default. With `pass_call`, a
        `Call` comes first.
        """

    def register(
        self, name: str, kind: str, function: Callable[..., Any], *, pass_call: bool = False
    ) -> None:
        """The same as helper(), for a function that already exists."""

    def validate(self, transform: Any) -> Report:
        """Checks a transform without running it."""

@final
class Value:
    """Data that has already been copied to DTL. Use one for a library of transforms,
    or for data that many transforms use. It can be given wherever data can, by many
    threads at once, and never changes."""

    def __new__(cls, data: Any, *, default: Callable[[Any], Any] | None = None) -> Value: ...
    @classmethod
    def from_json(cls, text: str | bytes) -> Value:
        """Reads JSON, and keeps every digit of its numbers. Raises ValueError if it
        is malformed."""

    def to_json(self) -> str | None:
        """The data as JSON text, or None if it is undefined."""

    def data(self, *, decimal: bool = False) -> Any:
        """Copies the data out again."""

@final
class Call:
    """One use of a helper that has `pass_call`. It ends when the helper returns."""

    @property
    def context(self) -> Any:
        """What the `context` option was given for this run."""

    def transform(self, input: Any, transform: Any) -> Any:
        """Runs a transform that was given to the helper, as map() does: expression
        text, or the name of another transform."""

@final
class HostControl: ...

def host_control(data: Mapping[str, Any] | Sequence[Any]) -> HostControl:
    """Leaves data where it is, and copies only what a transform uses. Give the
    result to apply() as its data. It suits large data of which little is used.

    Besides dicts and lists this can be any class with the methods of
    collections.abc.Mapping or Sequence, which can then get each part when it is
    asked for, for example from a database.

    The data must not change during the run. The same part can be asked for more than
    once."""
