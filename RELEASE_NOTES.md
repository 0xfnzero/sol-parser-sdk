# sol-parser-sdk v0.12.0

Released December 2, 2026.

## Changes

Preserve Pump block0_fee and quote_transfer_fee across execution-log parsing, inner instructions and event merging. Decode the optional block0 tail in post-complete buy events, retaining compatibility with older event layouts. block0_fee is already included in fee and must not be added again. Shred-only events do not infer execution fees.

## Migration

Upgrade Rust consumers to 0.12.0. Public event structs have new fields; initialize them or use Default. Missing fields in older JSON default to zero. This release covers Rust only; other language packages retain their published versions.

## Validation

Rust library and integration tests passed, including captured-mainnet replay and legacy/extended Pump fee layouts. Live provider subscriptions were not exercised and no transaction was broadcast.
