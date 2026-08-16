# nonce-gap-tracker

Track sequential account nonces from a JSONL transaction log and flag missing or duplicated nonces.

cargo run --bin nonces -- txs.jsonl --address 0xabc
