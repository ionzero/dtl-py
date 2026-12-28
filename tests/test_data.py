import math
from collections import OrderedDict, UserDict, UserList, defaultdict, namedtuple
from datetime import date
from decimal import Decimal
from enum import Enum, IntEnum
from types import MappingProxyType

import dtl
import pytest
from conftest import run


class Color(str, Enum):
    RED = "red"


class Size(IntEnum):
    BIG = 3


Point = namedtuple("Point", "x y")

CONVERSIONS = [
    (None, None),
    (dtl.undefined, dtl.undefined),
    (True, True),
    (7, 7),
    (-(2**63), -(2**63)),
    (2**200, 2**200),
    (-(10**999), -(10**999)),
    (10**5000, dtl.undefined),
    (0.1, 0.1),
    (4.0, 4),
    (1e300, int(Decimal("1e300"))),
    (math.nan, dtl.undefined),
    (-math.inf, dtl.undefined),
    (Decimal("1.50"), 1.5),
    (Decimal("1E+3"), 1000),
    (Decimal("NaN"), dtl.undefined),
    ("héllo\0😀", "héllo\0😀"),
    ("", ""),
    (b"\0\xff", b"\0\xff"),
    (bytearray(b"ab"), b"ab"),
    (Color.RED, "red"),
    (Size.BIG, 3),
    ((1, [2]), [1, [2]]),
    (Point(1, 2), [1, 2]),
    ([], []),
    ({}, {}),
    ([dtl.undefined, None], [dtl.undefined, None]),
    ({"b": 1, "a": {"c": None}}, {"b": 1, "a": {"c": None}}),
    ({1: "a", True: "b", None: "c"}, {"1": "b", "null": "c"}),
    (OrderedDict(z=1), {"z": 1}),
    (UserDict(z=[1]), {"z": [1]}),
    (MappingProxyType({"z": 1}), {"z": 1}),
    (UserList([1, 2]), [1, 2]),
    (range(3), [0, 1, 2]),
    (dtl.Value([1]), [1]),
]


def same(ours, expected):
    return repr(ours) == repr(expected)


@pytest.mark.parametrize("given, expected", CONVERSIONS, ids=lambda data: type(data).__name__)
def test_data_comes_back_as_it_went(given, expected):
    assert same(dtl.Value(given).data(), expected)
    if expected is None:
        expected = dtl.undefined  # A path to null gives undefined.
    for data in [given, dtl.host_control(given)]:
        assert same(run("$.", data), expected)
    inside = {"at": [given, [[1]]]}
    for data in [inside, dtl.host_control(inside)]:
        assert same(run("$at.0", data), expected)


def test_half_a_surrogate_pair_is_replaced():
    assert "\ufffd" in run("$.", "a\ud800b")


def test_numbers_are_exact():
    assert run("0.1 + 0.2") == 0.3
    assert run("$. + 0.1", Decimal("12345678901234567890"), decimal=True) == Decimal(
        "12345678901234567890.1"
    )
    assert type(run("2 * 2", decimal=True)) is int
    assert type(run("1 / 4")) is float


def test_objects_keep_their_order():
    data = {"c": 1, "a": 2, "b": 3}
    for data in [data, dtl.host_control(data)]:
        assert run("join(keys($.) '')", data) == "cab"
        assert list(run("$.", data)) == ["c", "a", "b"]


def test_what_is_not_data_needs_a_function():
    day = date(2026, 7, 1)
    for data in [day, [day], {"a": {1, 2}}, {(1, 2): 3}, {b"k": 1}, object]:
        for given in [data, dtl.host_control(data)]:
            with pytest.raises(TypeError):
                run("$.", given)
        with pytest.raises(TypeError):
            dtl.Value(data)
    with pytest.raises(TypeError, match="datetime.date is not data"):
        run("$.", day)
    for given in [[day], dtl.host_control([day])]:
        assert run("$.0", given, default=str) == "2026-07-01"
    assert dtl.Value(day, default=str).data() == "2026-07-01"
    with pytest.raises(dtl.TooDeepError):
        run("$.", day, default=lambda data: [data])


def test_data_inside_itself_is_too_deep():
    loop = {}
    loop["loop"] = loop
    for data in [loop, dtl.host_control(loop)]:
        with pytest.raises(dtl.TooDeepError):
            run("$.", data)
    assert run("typeof($loop.loop.loop)", dtl.host_control(loop)) == "object"


def test_host_control_does_not_change_the_data():
    data = {"counts": defaultdict(list, a=[1])}
    assert run("[$counts.b $counts.a]", dtl.host_control(data)) == [dtl.undefined, [1]]
    assert list(data["counts"]) == ["a"]
