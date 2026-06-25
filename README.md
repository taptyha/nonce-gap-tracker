# nonce-gap-tracker

Tracks account nonces from a JSONL transaction log. It is meant for small local archives where you want to see missing nonces without running a node.

## What it does

- Reads one JSON object per line with `address` and `nonce` fields.
- Compares addresses case-insensitively, so `0xABC` and `0xabc` are the same account.
- Reports the first and last nonce for the selected address.
- Flags gaps and duplicate nonces inside that range.
- Exits with code 1 when the report is not clean.

## Usage

```
cargo build --release
target/release/nonces txs.jsonl --address 0xabc
```

Example output:

```
address 0xabc
range 0..=5
observed 5
duplicates 2
gaps 1, 4
```

Input lines are flat JSON objects:

```
{"address":"0xabc","nonce":1}
```

Blank lines are ignored. Lines for other addresses are skipped.

## Limits

- Missing nonces are based on the lowest and highest nonce seen for the address.
- Very large gaps can produce a long output line.
- The tool reads through a buffered reader and does not stream results.

## Tests

```
cargo test
```
