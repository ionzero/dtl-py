import dtl
import pytest
from conftest import run


def test_helpers_are_chosen_by_their_first_argument(engine):
    @engine.helper("kind", "string")
    def text(*args):
        return ["text", len(args)]

    engine.register("kind", "*", lambda *args: ["other", len(args)])
    engine.register("length", "number", lambda number: "mine")
    assert text("still a function") == ["text", 1]
    assert run("kind('a' 1)", engine=engine) == ["text", 2]
    assert run("kind()", engine=engine) == ["other", 0]
    assert run("kind($missing)", engine=engine) == ["other", 1]
    assert run("[length(5) length('four')]", engine=engine) == ["mine", 4]
    with pytest.raises(dtl.UnknownHelperError):
        run("kind()")


def test_a_helper_can_be_replaced_at_any_time(engine):
    engine.register("version", "*", lambda: 1)
    assert run("version()", engine=engine) == 1

    @engine.helper("version")
    def version():
        engine.register("version", "*", lambda: 3)
        return 2

    assert run("[version() version()]", engine=engine) == [2, 2]
    assert run("version()", engine=engine) == 3


def test_helpers_see_the_context_and_can_run_transforms(engine):
    @engine.helper("user", pass_call=True)
    def user(call):
        return call.context

    @engine.helper("twice", pass_call=True)
    def twice(call, data, transform):
        return call.transform(call.transform(data, transform), transform)

    @engine.helper("nested", pass_call=True)
    def nested(call, data):
        return run("user() & twice($. '(: $. * 2 :)')", data, engine, context=call.context)

    assert run("[user() nested(3)]", engine=engine, context="jay") == ["jay", "jay12"]
    assert run("user()", engine=engine) is None
    with pytest.raises(dtl.TooDeepError):
        engine.apply(1, {"out": "(: twice($. 'out') :)"})


def test_an_exception_comes_out_as_it_is(engine):
    problem = LookupError("the database is down")

    @engine.helper("query")
    def query():
        raise problem

    @engine.helper("attempt", pass_call=True)
    def attempt(call, transform):
        try:
            return call.transform(None, transform)
        except (LookupError, dtl.Error) as error:
            return type(error).__name__

    with pytest.raises(LookupError) as caught:
        run("[1 query() query()]", engine=engine)
    assert caught.value is problem
    assert run("attempt('(: query() :)')", engine=engine) == "LookupError"
    assert run("attempt('(: 1 + :)')", engine=engine) == "ParseError"
    assert run("attempt('(: 2 :)')", engine=engine) == 2
    engine.register("odd", "*", lambda: object())
    with pytest.raises(TypeError, match="is not data"):
        run("odd()", engine=engine)


def test_a_call_ends_with_the_helper(engine):
    kept = []
    engine.register("keep", "*", lambda call: kept.append(call), pass_call=True)
    run("keep()", engine=engine)
    with pytest.raises(RuntimeError, match="is over"):
        kept[0].transform(1, "(: 1 :)")


def test_a_wrong_name_or_kind(engine):
    for name, kind in [("", "*"), ("x", "text")]:
        with pytest.raises(ValueError):
            engine.register(name, kind, print)
    with pytest.raises(TypeError):
        engine.register("x", "*", "not a function")
