# sol-parser-sdk v0.13.0

December 14, 2026.

## Changes

Add native Meteora Alpha Vault `EscrowDeposit` events through gRPC and RPC program logs and Anchor event CPIs. Expose `Protocol::MeteoraAlphaVault` and `EventType::MeteoraAlphaVaultEscrowDeposit`, with vault, escrow, owner, executed amount, cumulative vault deposit and transaction metadata. SOL wrapping and deposit instruction budgets are not counted as executed deposits. Pair matching log/CPI occurrences without dropping repeated deposits. Failed transactions emit no events.

The parsing hot path performs no RPC calls. ShredStream cannot observe execution events and does not infer a confirmed deposit from `max_amount`.

## Migration

Upgrade Rust consumers to 0.13.0 and solana-streamer-sdk consumers to 8.0.0. Add the new variant to exhaustive `Protocol`/discriminator-protocol matches. Existing enum ordinals are preserved by appending new variants. Resolve the vault's deposit mint and decimals separately; `amount` uses raw token units, not necessarily lamports.

This release covers Rust parser and streamer only. Other language SDKs do not yet expose this event and retain their published versions. The trade SDK retains its existing 0.12.0 parser adapter pin; upgrading that optional adapter across the 0.x compatibility boundary is outside this release.

## Validation

Library tests, Alpha Vault synthetic wire regression tests, default/zero-copy backend checks and the subscription example are validated before publication. Test cases cover log/CPI deduplication, repeated deposits, partial logs, malformed payloads, wrong programs, filters and failed transactions. No live mainnet Alpha Vault deposit was captured or broadcast for this release.

---

# sol-parser-sdk v0.12.0

Released December 2, 2026.

## Changes

Preserve Pump block0_fee and quote_transfer_fee across execution-log parsing, inner instructions and event merging. Decode the optional block0 tail in post-complete buy events, retaining compatibility with older event layouts. block0_fee is already included in fee and must not be added again. Shred-only events do not infer execution fees.

## Migration

Upgrade Rust consumers to 0.12.0. Public event structs have new fields; initialize them or use Default. Missing fields in older JSON default to zero. This release covers Rust only; other language packages retain their published versions.

## Validation

Rust library and integration tests passed, including captured-mainnet replay and legacy/extended Pump fee layouts. Live provider subscriptions were not exercised and no transaction was broadcast.
