# Exit codes

The `nonces` command uses exit codes so audit scripts can branch without parsing output.

- `0`: no gaps and no duplicates for the requested address
- `1`: at least one gap or duplicate was found
- `2`: bad arguments, unreadable input, or a JSON line that cannot be parsed

## Examples

```sh
cargo run --bin nonces -- txs.jsonl --address 0xabc
if [ $? -eq 1 ]; then
  echo "nonce findings"
fi
```
