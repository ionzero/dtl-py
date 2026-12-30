# DTL for Python

[Website](https://getdtl.org) | [The language](https://github.com/ionzero/dtl) |
[Helpers](https://github.com/ionzero/dtl/blob/master/docs/helpers.md) |
[Bug reports](https://github.com/ionzero/dtl/issues) |
[Live help (Discord)](https://discord.gg/ECA4H3PuAE)

DTL, short for Data Transformation Language, turns data into other data. You describe the
output that you want, and DTL makes it from the input. It is ideal for structured data from
databases, APIs and files, whether you need simple JSON templating or intricate data
restructuring.

A transform looks like the output, with expressions between happy tags, `(:` and `:)`:

```python
import dtl

order = {
    "first_name": "Ada",
    "last_name": "Lovelace",
    "items": [{"name": "tea", "price": 3}, {"name": "teapot", "price": 120}],
}

transforms = {
    "out": {
        "name": "(: $first_name & ' ' & $last_name :)",
        "large_items": "(: grep($items '(: $item.price > 100 :)') :)",
        "total": "(: reduce($items '(: $memo + $item.price :)' 0) :)",
    }
}

dtl.apply(order, transforms)
# {'name': 'Ada Lovelace',
#  'large_items': [{'name': 'teapot', 'price': 120}],
#  'total': 123}
```

Transforms are data. You can keep them in a file or a database, and the same transform gives
the same result in each language that has a DTL package.
[Learn DTL in ten minutes](https://github.com/ionzero/dtl#learn-dtl-in-ten-minutes) shows you
the language.

## Install DTL

```sh
pip install dtl-py
```

The name of the package is `dtl-py`, because `dtl` on PyPI is a different project. In a program,
use `import dtl`.

You must have Python 3.11 or later. We test the package on Linux with Python 3.11, 3.12 and
3.13.

## The functions

| Function | Result |
| --- | --- |
| `dtl.apply(data, transform, name=None, **options)` | The output, as Python data |
| `dtl.apply_json(data, transform, name=None, **options)` | The output, as JSON text with all digits |
| `dtl.validate(transform)` | The errors in a transform. DTL does not run it |
| `dtl.Engine(**options)` | An engine with its own helpers and options |
| `dtl.Value(data)` | Data that DTL can use many times and converts only once |
| `dtl.host_control(data)` | Data that stays in Python. DTL copies only the parts that it uses |

`name` is the transform to start with. If you do not give a name, DTL starts with `out`.

### Options

Give these options to `dtl.Engine()` for all runs, or to `apply()` for one run.

| Option | Default | Function |
| --- | --- | --- |
| `timezone` | That of the computer | The time zone for dates, for example `America/Denver` |
| `time_limit` | No limit | Stops a run after this number of seconds |
| `regex_time_limit` | 0.1 | Stops one regex match after this number of seconds |
| `max_value_size` | 50 million | The largest text or bytes value, in bytes |
| `max_total_size` | 250 million | The largest amount of data in a run, in bytes |
| `depth` | 50 | How many transforms can be in each other |
| `tetchy` | `False` | Raises an exception when DTL cannot use a value |
| `decimal` | `False` | Gives numbers that are not whole as `Decimal` |
| `default` | None | A function that converts other types, for example `str` |
| `context` | None | Data for your helpers |

`help(dtl.Engine)` shows the full documentation.

**If you do not know who wrote a transform, set `time_limit`.**

## Add your own helpers

A helper is a function that expressions can use. Give the name of the helper, and the type of
its first argument:

```python
engine = dtl.Engine(timezone="America/Denver", time_limit=1.0)
prices = {"tea": 3, "coffee": 4}

@engine.helper("price_of", "string")
def price_of(name):
    return prices.get(name, dtl.undefined)

engine.apply({"item": "tea", "count": 2}, "(: price_of($item) * $count :)")   # 6
```

The types are `string`, `number`, `boolean`, `bytes`, `array`, `object`, `regex` and
`undefined`. If you do not give a type, the helper is for all types.

## Know your data

- **Data that is not there** gives `dtl.undefined`. It is false, and it is not an error. `None`
  is `null` in DTL.
- **Exceptions:** An incorrect expression, or a limit, raises a `dtl.Error`. If your helper
  raises an exception, `apply()` raises the same exception.
- **Results are always a copy.** You can change a result, and the input stays the same.
- **Numbers** are exact in DTL. A whole number becomes an `int`. Other numbers become a `float`,
  or a `Decimal` if you use `decimal=True`.
- **Other types**, for example dates, raise a `TypeError`. Use the option `default` to convert
  them.
- **Threads:** Other threads continue while a transform runs. With asyncio, use
  `await asyncio.to_thread(engine.apply, data, transform)`.
- **Ctrl-C** stops a transform.
- **Warnings:** Use of deprecated features like `$index` and `$all` give a `DeprecationWarning`. 
  Use `@index` and `@all`. To get the warnings in your program, use the option `warn`.

## Speed

This table shows the time for 100,000 rows of four fields on a small server.

| Transform | A usual call | With `host_control` | With `dtl.Value` |
| --- | --- | --- | --- |
| Get one field of the last row | 130 ms | 0.005 ms | |
| Examine one field of each row | 220 ms | 410 ms | 90 ms |

- Use `host_control()` if the data is large and the transform uses only a small part of it.
- Use `dtl.Value` if you use the same data or the same transforms many times.
- A small transform takes approximately 2 microseconds.

## Get help

If you want help, or if you have an idea, talk with us on the
[DTL Discord](https://discord.gg/ECA4H3PuAE). If you find a bug, please open an
[issue](https://github.com/ionzero/dtl/issues). If you want to change this package, read
[Development](https://github.com/ionzero/dtl-py/blob/master/docs/development.md).

## License

LGPL 2.1 or later. See [LICENSE](https://github.com/ionzero/dtl-py/blob/master/LICENSE).
