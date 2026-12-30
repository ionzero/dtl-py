# Development

This page is for people who work on `dtl-py`. The language and the issues are in
[ionzero/dtl](https://github.com/ionzero/dtl). The
[rules for the code](https://github.com/ionzero/dtl/blob/master/docs/development.md#rules-for-the-code)
are also there.

## Build and test

1. Install Rust and a C compiler.
2. Make a virtual environment, and start it.
3. Install the tools: `pip install maturin pytest mypy`.
4. Put the `dtl` repository in the same folder as this repository.
5. Build the package, install it and test it: `./develop.sh ../dtl && pytest`.

## Release a version

Before you start, make sure that the version of `dtl-rs` is on crates.io.

1. Change the two versions in `Cargo.toml`.
2. Run `./develop.sh ../dtl`. This also gets the newest shared tests.
3. Commit the changes. After the first release, also commit `Cargo.lock`.
4. Tag the commit, for example `v7.0.0`. GitHub then builds the wheels and publishes them on PyPI.

There is one wheel for each platform, and it operates with all versions of Python. There is no
source package. If users build the package, they can get a different PCRE2, and a regex can
then have a different result.

## Files

| File | Function |
| --- | --- |
| `package/dtl/__init__.py` | All that `import dtl` gives |
| `package/dtl/_core.pyi` | The types and the documentation of the Rust part |
| `package/dtl/_errors.py`, `_report.py`, `_undefined.py`, `_decorator.py` | The parts that are easier in Python |
| `src/engine.rs`, `options.rs` | Run and check transforms, and read the options |
| `src/state.rs` | One run: its exceptions, and when it must stop |
| `src/encode.rs`, `decode.rs` | Change Python data to DTL data, and DTL data to Python data |
| `src/value.rs`, `helper.rs`, `host.rs` | `Value`, helpers, and data that stays in Python |
| `src/error.rs` | Changes the errors of the core to exceptions |

This package uses the Rust crate `dtl` directly, and not the C interface.
`tests/test_conformance.py` runs the transforms that all DTL packages must pass. It runs them
with a copy of the data, and with the data in Python.
