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

## The versions of the dependencies

`Cargo.lock` has the exact version of each Rust package. It must be in the repository. If
it is missing or incomplete, the release does not build, and `publish.sh` refuses to publish.

Use the same versions as `dtl`. After the dependencies of `dtl` change:

1. Copy its lock file: `cp ../dtl/Cargo.lock Cargo.lock`.
2. Run `./develop.sh ../dtl`. This removes what is not necessary, and adds what is missing.
3. Examine the changes in the lock file, and commit it.

## Release a version

All packages of DTL are released together. The `dtl` repository has the instructions, in
`docs/development.md`, and the scripts `set-version.py` and `publish.sh`.

A tag in this repository only makes a draft on the Releases page. GitHub cannot publish the
package on PyPI. A person does that with `publish.sh`.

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
