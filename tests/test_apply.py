import copy
import json
import pickle
import threading
import time
from datetime import datetime, timezone
from decimal import Decimal
from warnings import catch_warnings, simplefilter

import dtl
import pytest
from conftest import run

FOREVER = "(: repeat(1000000000000 1 '(: $. + 1 :)') :)"


def test_transforms_can_be_text_or_named():
    assert dtl.apply({"price": 2.5}, "(: $price * 2 :)") == 5
    named = {"out": "(: $. -> other :)", "other": {"n": "(: $. + 1 :)"}}
    assert dtl.apply(5, named) == {"n": 6}
    assert dtl.apply(5, named, "other") == {"n": 6}
    assert dtl.apply(5, dtl.Value(named), name="other") == {"n": 6}


def test_results_can_be_json():
    assert dtl.apply_json({"z": 1, "a": [0.1, None]}, "(: $. :)") == '{"z":1,"a":[0.1,null]}'
    assert dtl.apply_json(None, "(: $missing :)") is None


@pytest.mark.parametrize(
    "expression, error",
    [
        ("1 +", dtl.ParseError),
        ("'a' =~ /(/", dtl.RegexError),
        ("nope()", dtl.UnknownHelperError),
    ],
)
def test_errors_say_what_kind_they_are(expression, error):
    with pytest.raises(error) as caught:
        run(expression)
    assert isinstance(caught.value, dtl.Error) and str(caught.value)


def test_wrong_options_are_reported():
    for options, error in [
        ({"timezone": "America/Dever"}, dtl.TimezoneError),
        ({"time_limit": 0}, ValueError),
        ({"max_value_size": -1}, ValueError),
        ({"time_limit": "1"}, TypeError),
        ({"debug": 1}, TypeError),
        ({"time_limits": 1}, TypeError),
    ]:
        with pytest.raises(error):
            dtl.Engine(**options)
        with pytest.raises(error):
            run("1", **options)


def test_options_are_for_the_engine_or_one_run():
    engine = dtl.Engine(tetchy=True, timezone="Asia/Kolkata", max_value_size=1000)
    with pytest.raises(dtl.TetchyError):
        run("$a.b", engine=engine)
    assert run("$a.b", engine=engine, tetchy=False) is dtl.undefined
    clock = "strftime('%H:%M' 0)"
    assert run(clock, engine=engine) == "05:30"
    assert run(clock, engine=engine, timezone="UTC") == "00:00"
    long = "length(repeat(2000 '' '(: $. & \"x\" :)'))"
    with pytest.raises(dtl.TooLargeError):
        run(long, engine=engine)
    assert run(long, engine=engine, max_value_size=None) == 2000


def test_limits():
    for error, options in [
        (dtl.TimeLimitError, {"time_limit": 0.02}),
        (dtl.TimeLimitError, {"time_limit": 1e-12}),
    ]:
        with pytest.raises(error):
            dtl.apply(None, FOREVER, **options)
    with pytest.raises(dtl.RegexTimeLimitError):
        run("$. =~ /(a+)+$/", "a" * 50 + "!", regex_time_limit=0.005)
    with pytest.raises(dtl.TooDeepError):
        dtl.apply(None, "(: $. -> 'out' :)", depth=3)
    assert issubclass(dtl.TooDeepError, dtl.LimitError)


def test_old_names_work_and_give_a_warning():
    old = "(: map($. '(: $index :)') :)"
    advice = "$index is deprecated, use @index: (: $index :)"
    seen = []
    engine = dtl.Engine(warn=seen.append)
    assert engine.apply([5, 6], old) == engine.apply([5, 6], old) == [0, 1]
    assert seen == [advice]
    with pytest.warns(DeprecationWarning, match="use @index") as warnings:
        assert dtl.Engine().apply([5], old) == [0]
    assert warnings[0].filename == __file__
    # A program can refuse old names.
    with catch_warnings():
        simplefilter("error")
        with pytest.raises(DeprecationWarning):
            dtl.Engine().apply([5], old)


def test_the_host_provides_time_chance_and_debugging():
    noon = datetime(2026, 7, 1, 12, tzinfo=timezone.utc).timestamp
    assert run("strftime('%F %H' now())", clock=noon, timezone="UTC") == "2026-07-01 12"
    assert run("random_bytes(3)", random=lambda n: b"\7" * n) == [7, 7, 7]
    seen = []
    run("debug('here' [1])", debug=lambda *args: seen.append(args))
    assert seen == [("here", [1])]


def test_an_exception_from_a_callback_comes_out():
    def fail(*_):
        raise KeyError("oh no")

    for expression, options in [
        ("debug('a' 1)", {"debug": fail}),
        ("now()", {"clock": fail}),
        ("random_bytes(3)", {"random": fail}),
    ]:
        with pytest.raises(KeyError, match="oh no"):
            run(expression, **options)
    with pytest.raises(KeyError):
        dtl.apply(None, FOREVER, stop=fail)
    with pytest.raises(ValueError, match="gave 1 bytes, not 3"):
        run("random_bytes(3)", random=lambda _: b"x")


def test_a_run_can_be_stopped_and_lets_other_threads_work():
    done = threading.Event()
    counted = []

    def work():
        start = time.monotonic()
        while time.monotonic() - start < 0.1:
            counted.append(1)
        done.set()

    thread = threading.Thread(target=work)
    thread.start()
    with pytest.raises(dtl.StoppedError):
        dtl.apply(None, FOREVER, stop=done.is_set)
    thread.join()
    assert len(counted) > 1000


def test_ctrl_c_stops_a_run():
    import signal

    timer = threading.Timer(0.1, signal.raise_signal, [signal.SIGINT])
    timer.start()
    with pytest.raises(KeyboardInterrupt):
        dtl.apply(None, FOREVER)
    timer.join()


def test_many_threads_can_share_an_engine(engine):
    engine.register("via", "*", lambda call, a, b: call.transform(a, b), pass_call=True)
    wrong = []

    def work(n):
        for i in range(200):
            engine.register(f"extra{n}", "*", lambda: 1)
            if run("via($n '(: $. + 1 :)')", {"n": n + i}, engine) != n + i + 1:
                wrong.append((n, i))

    threads = [threading.Thread(target=work, args=[n]) for n in range(8)]
    [thread.start() for thread in threads]
    [thread.join() for thread in threads]
    assert not wrong
    assert run("extra7()", engine=engine) == 1


def test_validate():
    report = dtl.validate({"out": "(: 1 + :)", "b": ["(: nope(uc($a)) :)"]})
    assert report.errors == [dtl.Problem("$.out", " 1 + ", "unexpected end of expression", 1, 6)]
    assert report.warnings == [dtl.Problem("$.b[0]", " nope(uc($a)) ", "unknown helper nope()")]
    assert report.helpers == ["nope", "uc"] and not report.is_valid


def test_undefined_is_one_false_thing():
    assert not dtl.undefined and dtl.undefined is not None
    assert copy.deepcopy(dtl.undefined) is dtl.undefined
    assert pickle.loads(pickle.dumps(dtl.undefined)) is dtl.undefined
    assert repr(dtl.undefined) == "dtl.undefined"


def test_values():
    value = dtl.Value({"b": Decimal("0.10"), "a": b"hi"})
    assert json.loads(value.to_json()) == {"b": 0.1, "a": "aGk="}
    assert value.data(decimal=True) == {"b": Decimal("0.1"), "a": b"hi"}
    exact = dtl.Value.from_json(b'[12345678901234567890.123456789, "\xc3\xa9"]')
    assert dtl.apply_json(exact, "(: $. :)") == '[12345678901234567890.123456789,"é"]'
    assert dtl.Value.from_json("null").data() is None
    assert dtl.Value(dtl.undefined).to_json() is None
    for text in ["{", b"\xff"]:
        with pytest.raises(ValueError):
            dtl.Value.from_json(text)
