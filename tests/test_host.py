from collections.abc import Mapping, Sequence

import dtl
import pytest
from conftest import run


class Rows(Sequence):
    """A million rows that are never built."""

    def __init__(self, reads, fail_at=None):
        self.reads, self.fail_at = reads, fail_at

    def __len__(self):
        return 1_000_000

    def __getitem__(self, index):
        self.reads.append(index)
        if index == self.fail_at:
            raise ConnectionError("the connection was lost")
        return {"id": index}


class Table(Mapping):
    def __init__(self, **parts):
        self.parts = parts

    def __getitem__(self, key):
        return self.parts[key]

    def __iter__(self):
        return iter(self.parts)

    def __len__(self):
        return len(self.parts)


@pytest.mark.parametrize(
    "expression, expected, reads",
    [
        ("length($rows)", 1_000_000, 0),
        ("$rows[-1].id + $rows[-1].id", 1_999_998, 1),
        ("first($rows '(: $item.id > 2 :)')", {"id": 3}, 4),
        ("keys($.)", ["rows"], 0),
        ("$nothing.at.all", dtl.undefined, 0),
        ("$rows.name", dtl.undefined, 0),
        ("$rows.1000000", dtl.undefined, 0),
    ],
)
def test_only_what_is_used_is_read(expression, expected, reads):
    read = []
    data = dtl.host_control(Table(rows=Rows(read)))
    assert run(expression, data) == expected
    assert len(read) == reads


def test_an_exception_while_reading_comes_out():
    data = dtl.host_control({"rows": Rows([], fail_at=5)})
    with pytest.raises(ConnectionError, match="was lost"):
        run("$rows.5.id || 'none'", data)
    assert run("$rows.4.id", data) == 4


def test_large_data_can_be_read_in_place():
    people = [{"name": f"User {n}", "tags": [n, [n]]} for n in range(1000)]
    data = {"people": people, 5: "five", False: "no"}
    for given in [data, dtl.host_control(data)]:
        assert run("$people.999.tags.1.0", given) == 999
        assert run("length(grep($people '(: $item.tags.0 < 10 :)'))", given) == 10
        assert run("[$.5 $.false $.6]", given) == ["five", "no", dtl.undefined]
        assert run("$.", given)["people"] == people
