import dtl
import pytest


@pytest.fixture
def engine():
    return dtl.Engine()


def run(expression, data=None, engine=dtl, **options):
    return engine.apply(data, f"(: {expression} :)", **options)
