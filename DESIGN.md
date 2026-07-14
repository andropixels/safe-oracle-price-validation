# Design Note: Multiple Oracle Providers

The current assignment interface receives oracle values directly as instruction
arguments. That models the validation logic, but it does not prove where the
values came from.

For production, the protocol should authenticate oracle accounts and normalize
provider-specific data into a common internal representation:

```rust
NormalizedOraclePrice {
    price: i64,
    confidence_interval: u64,
    exponent: i32,
    publish_timestamp: i64,
}
```

## Pyth

A Pyth integration should verify:

- the account is owned by the expected Pyth program
- the feed ID matches the market configuration
- the update is valid
- the publish time is fresh enough
- price and confidence are read from the Pyth account/update, not user input

Pyth price and confidence use the same exponent, so the relative confidence
ratio can be validated before converting to UI units.

## Switchboard

A Switchboard integration should verify:

- the account is owned by the expected Switchboard program
- the feed/account matches the configured feed
- the feed result is valid
- the feed timestamp is fresh
- confidence/deviation data is normalized into the shared representation

## Provider-Agnostic Validation

Provider-specific adapters should only parse and authenticate oracle data. The
core validation engine should remain provider-independent:

```text
provider account -> adapter -> normalized oracle data -> validation engine
```

This separation keeps risk checks consistent even if the protocol later supports
Pyth, Switchboard, fallback feeds, or medianized prices.

## Atomic Trade Execution

A production `execute_trade` instruction should:

1. authenticate oracle data
2. normalize it
3. validate confidence/freshness/trade size
4. execute the trade

Validation in one transaction and trade execution in another is not safe because
oracle state, market config, and market exposure can change between them.

