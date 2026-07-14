# Safe Oracle Price Validation Engine

Anchor + Rust program for validating whether oracle price data is safe enough for
a prediction-market trade.

## Security Note

This assignment accepts `price`, `confidence_interval`, `timestamp`, and
`trade_size` as instruction data. That is useful for demonstrating the validation
engine, but it is not a production-secure oracle integration.

In production, the program must read price values from an authenticated oracle
account, verify the oracle program owner, verify the expected feed ID, and then
extract price, confidence, and publish time from that account. A caller-supplied
price can be fabricated.

## Toolchain

- Anchor CLI: `1.0.2`
- Anchor Rust crate: `=1.0.2`
- Solana CLI used locally: `3.1.14`
- Rust toolchain pinned by `rust-toolchain.toml`

The Anchor dependency is exact-pinned to avoid IDL/client drift.

## Program Instructions

### `initialize_market_config`

Creates the `MarketConfig` PDA and stores the initial risk limits.

Inputs:

- `max_confidence_bps`
- `max_oracle_age_seconds`
- `max_trade_size`

The admin is not passed as arbitrary instruction data. It is taken from the
signing `admin` account.

### `validate_oracle_price`

Validates one oracle/trade input against the stored market configuration.

Checks:

- price must be greater than zero
- confidence interval must be within the configured basis-point limit
- oracle timestamp must not be in the future
- oracle data must not be older than the configured maximum age
- trade size must not exceed the configured maximum

### `update_market_config`

Allows only the stored admin to update risk limits. The same configuration
validation rules are applied during updates.

## PDA Design

The market configuration is stored in a PDA derived from:

```text
["market_config", admin_pubkey]
```

For a real multi-market protocol, this should evolve to:

```text
["market_config", market_identifier]
```

That gives each prediction market independent risk parameters.

## MarketConfig

```rust
pub struct MarketConfig {
    pub admin: Pubkey,
    pub max_confidence_bps: u16,
    pub max_oracle_age_seconds: u64,
    pub max_trade_size: u64,
    pub bump: u8,
}
```

Account size:

```text
8 discriminator
32 admin
2 max_confidence_bps
8 max_oracle_age_seconds
8 max_trade_size
1 bump
= 59 bytes
```

## Confidence Math

Confidence limits are stored in basis points.

```text
100 bps = 1%
500 bps = 5%
10,000 bps = 100%
```

The program does not divide first because integer division truncates. Instead it
uses cross multiplication:

```text
confidence * 10,000 <= price * max_confidence_bps
```

The calculation uses `u128` to avoid overflow for large oracle values.

## Assumptions

- Price and confidence use the same fixed-point scale.
- Trade size is an integer amount in the market's smallest unit.
- Values exactly equal to configured maximums are accepted.
- Future oracle timestamps are rejected.
- The validation instruction is a demo/interface; production trade execution
  should call the same validation logic atomically inside `execute_trade`.

## Running Tests

Build the SBF program first so the LiteSVM tests can load the latest `.so`:

```bash
anchor build
```

Run all Rust tests, including LiteSVM E2E tests:

```bash
cargo test -p safe-oracle-price-validation
```

Current tests cover:

- valid oracle input
- zero and negative price
- confidence below, exactly at, and above limit
- stale boundary behavior
- stale oracle rejection
- future timestamp rejection
- trade-size boundary behavior
- invalid configuration values
- LiteSVM E2E initialization, validation, rejection, and admin update flows

## Build

```bash
anchor build
```
