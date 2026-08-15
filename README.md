# jmin-stream

`jmin-stream` is a streaming JSON minifier for export files that move between CSV dumps and downstream jobs. It removes insignificant whitespace without reordering object keys, so byte comparisons and diffs stay predictable.

## Quick start

```sh
cargo build --release
target/release/jmin export.json --out export.min.json
```

Input can also come from stdin, and output defaults to stdout:

```sh
cat export.json | target/release/jmin -
```

## Sample

Input:

```json
{
  "region": "eu-west",
  "rows": [
    { "id": 7, "name": "Ada" }
  ]
}
```

Output:

```json
{"region":"eu-west","rows":[{"id":7,"name":"Ada"}]}
```

## Flags

| Flag | Default | Description |
| --- | --- | --- |
| `--out <path>`, `-o <path>` | stdout | Write minified JSON to a file; use `-` for stdout |
| `--help`, `-h` | | Print usage and exit |
| `<input.json>` | required | Input path; use `-` for stdin |

No environment variables are read. A short byte count is written to stderr after a successful run.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | I/O error or unterminated JSON string |
| `2` | Usage error |

## Behavior

- Whitespace outside strings is removed.
- Whitespace inside strings is preserved.
- Escaped quotes and backslashes are handled.
- Object key order is never changed.
- Input and output are buffered with `BufReader` and `BufWriter`.

## Tests

```sh
cargo test
```

## Development

```sh
git clone https://github.com/929v/jmin-stream
cd jmin-stream
cargo test
```
