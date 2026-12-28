# DTL for Python

Runs DTL transforms in Python programs, with the DTL core.

```python
import dtl

dtl.apply({"price": 2.5, "quantity": 4}, "(: $price * $quantity :)")   # 10

engine = dtl.Engine(timezone="America/Denver", time_limit=1.0)

@engine.helper("price_of", "string")
def price_of(name):
    return prices.get(name, dtl.undefined)

engine.apply(order, "(: price_of($item) * $quantity :)")
```

`help(dtl)` starts the documentation. `package/dtl/_core.pyi` describes every option
and method, for people and for editors.

## Using it

```sh
pip install dtl-py
```

The package is called `dtl-py`, because `dtl` on PyPI is another project. Programs still
say `import dtl`. It works with Python 3.11 and later, and has been tested on Linux with
glibc on x86-64, with Python 3.11, 3.12 and 3.13. Others have not been tried.

## Developing and releasing

Everything about the language is in [ionzero/dtl](https://github.com/ionzero/dtl), as are
the issues. This package needs Rust, a C compiler and `pip install maturin pytest mypy`.
To build it with a copy of that repository, and so to try a change to the core:

```sh
./develop.sh ../dtl && pytest
```

A release has the version of the DTL inside it. When that version of `dtl-rs` is on
crates.io, change both versions in `Cargo.toml`, run `develop.sh` for the shared tests, and
tag it, such as `v7.0.0`. `.github/workflows/release.yml` then builds the wheels, one for
each platform and all versions of Python, and puts them on PyPI. Commit `Cargo.lock` from
the first release on. There are only wheels, and no source package, because `.cargo/config.toml` makes sure that all have the same PCRE2.

## Good to know

- **Numbers**: a whole number comes back as `int`, and any other as `float`. With
  `decimal=True` it is a `Decimal` with every digit instead. DTL itself is always exact.
- **Missing data** gives `dtl.undefined`, which is false and is not an error. `None` is
  null, but a path to null gives undefined.
- **Other types**, such as dates, raise `TypeError`, as in `json.dumps()`. The option
  `default=` can be a function that converts them, such as `default=str`.
- **Exceptions** in a helper come out of `apply()` as they are.
- **Threads**: other threads work while a transform runs. Ctrl-C stops it. With
  asyncio, use `await asyncio.to_thread(engine.apply, data, transform)`, and a
  `time_limit` or `stop=event.is_set` to end it early.
- **Large data**: `dtl.host_control(data)` leaves it in Python, and only copies what is
  used. Your own `Mapping` or `Sequence` class can get each part when it is needed.

## Speed

100,000 rows of four fields, on a small server with two cores:

| | Copied in | `host_control` |
| --- | --- | --- |
| One field of the last row | 130 ms | 0.005 ms |
| Test one field of every row | 220 ms | 410 ms |

A `dtl.Value` is only copied once: with one, the second line takes 90 ms. A small
transform takes about 2 microseconds.

## Source files

| File | Job |
| --- | --- |
| `package/dtl/__init__.py` | What `import dtl` gives |
| `package/dtl/_core.pyi` | The types and documentation of the Rust part |
| `package/dtl/_errors.py`, `_report.py`, `_undefined.py`, `_decorator.py` | The parts that are simpler in Python |
| `src/engine.rs`, `options.rs` | Running and checking transforms, and the options |
| `src/state.rs` | One run: exceptions, and when to stop |
| `src/encode.rs`, `decode.rs` | Python data to DTL and back |
| `src/value.rs`, `helper.rs`, `host.rs` | `Value`, helpers, and data that stays in Python |
| `src/error.rs` | Errors of the core as exceptions |

This uses the Rust crate `dtl` directly, and not the C interface.
`tests/test_conformance.py` runs the transforms that every implementation of DTL must
pass, with the data copied and with it left in place.
