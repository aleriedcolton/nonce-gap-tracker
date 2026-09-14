# nonce-gap-tracker

Track sequential account nonces from a JSONL transaction log and flag missing or duplicated nonces. Rust standard library only.

## Quick start

Build and run the `nonces` binary:

```sh
cargo run --bin nonces -- txs.jsonl --address 0xabc
```

Example input:

```json
{"address":"0xabc","nonce":0,"tx_hash":"0xaa"}
{"address":"0xabc","nonce":1,"tx_hash":"0xbb"}
{"address":"0xabc","nonce":3,"tx_hash":"0xcc"}
{"address":"0xabc","nonce":3,"tx_hash":"0xdd"}
```

Example output:

```text
address 0xabc observed=4 range=0..3 gaps=1 duplicates=1
gap 2..2
duplicate nonce 3 x2
```

Exit code is `1` when gaps or duplicates are found.

## Input format

One JSON object per line. Blank lines and lines starting with `#` are ignored.

Required fields:

- `address`: account address, compared case-insensitively
- `nonce`: unsigned integer

Optional field:

- `tx_hash`: string copied into the parsed record but not used for gap detection

The parser is intentionally small and accepts flat JSON objects. Nested objects and arrays are not supported.

## How it works

1. Read the whole log into memory.
2. Parse each non-empty line into a `TxRecord`.
3. Filter records by `--address`.
4. Count every nonce in a `BTreeMap`.
5. Walk from `--start` to the highest observed nonce and collect missing ranges.
6. Report nonces that appear more than once.

## Options

- `--address <0x...>`: address to inspect. Required.
- `--start <nonce>`: first expected nonce. Default `0`.
- `-h`, `--help`: print usage.

## Exit codes

- `0`: no gaps and no duplicates
- `1`: gaps or duplicates found
- `2`: usage, I/O, or parse error

## Development

```sh
cargo test
cargo check --all-targets
```

The crate has no external dependencies. The binary is a thin wrapper around `src/lib.rs`.

## Limitations

The whole log is held in memory. Very large files should be pre-filtered by address. The JSON parser does not handle escaped unicode beyond the basic string escapes used by common transaction logs.
