"""Runs the transforms that every implementation of DTL must pass, with the data copied
and with it left in place."""

import json
from pathlib import Path

import dtl

CORPUS = Path(__file__).parent / "conformance"


def from_record(data):
    """Reads what JSON cannot hold, which is marked with {"$t": ...}."""
    if isinstance(data, list):
        return [from_record(item) for item in data]
    if not isinstance(data, dict):
        return data
    match data.get("$t"):
        case "undef" | "num":
            return dtl.undefined
        case "big":
            return dtl.Value.from_json(data["v"]).data()
        case "bytes":
            return bytes(data["v"])
        case "regex":
            return "/{}/{}".format(*data["v"])
    return {key: from_record(field) for key, field in data.items()}


def agree(ours, theirs):
    """Compares as the test of the core does: numbers as float, and an undefined
    field is the same as none."""
    if isinstance(ours, dict) and isinstance(theirs, dict):
        keys = {**ours, **theirs}
        return all(agree(ours.get(key), theirs.get(key)) for key in keys)
    if isinstance(ours, list) and isinstance(theirs, list):
        return len(ours) == len(theirs) and all(map(agree, ours, theirs))
    if ours is None or ours is dtl.undefined:
        return theirs is None or theirs is dtl.undefined
    if type(ours) in (int, float) and type(theirs) in (int, float):
        return float(ours) == float(theirs)
    return type(ours) is type(theirs) and ours == theirs


def test_recorded_transforms():
    changes = {
        json.dumps(change["expression"]): change["now"]
        for change in json.loads((CORPUS / "changed.json").read_text())
    }
    engine = dtl.Engine(timezone="America/Denver")
    count, wrong = 0, []
    for line in (CORPUS / "cases.jsonl").read_text().splitlines():
        case = json.loads(line)
        transforms = case["transforms"]
        named = isinstance(transforms, dict) and transforms.get("out")
        expected = changes.get(json.dumps(named or transforms), case.get("result", "error"))
        data, transforms = from_record(case["input"]), from_record(transforms)
        for given in [data, dtl.host_control(data)]:
            count += 1
            try:
                result = engine.apply(
                    given, transforms, case.get("name"), tetchy=case.get("tetchy") is True
                )
            except dtl.Error as error:
                right = expected == "error"
                result = error
            else:
                right = expected == "varies" or agree(result, from_record(expected))
            if not right:
                wrong.append((line[-300:], result))
    assert not wrong[:5]
    assert count > 1900
