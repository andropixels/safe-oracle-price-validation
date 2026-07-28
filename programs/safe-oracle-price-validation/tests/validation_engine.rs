use anchor_lang::{error, prelude::*};
use safe_oracle_price_validation::{
    error::ErrorCode, validate_config, validate_oracle_input, MarketConfig, OracleInput,
};

fn market_config() -> MarketConfig {
    MarketConfig {
        admin: Pubkey::new_unique(),
        max_confidence_bps: 200,
        max_oracle_age_seconds: 60,
        max_trade_size: 1_000,
        bump: 255,
    }
}

fn oracle_input() -> OracleInput {
    OracleInput {
        price: 100_000,
        confidence_interval: 1_000,
        timestamp: 1_000,
        trade_size: 500,
    }
}

fn assert_error(result: Result<()>, expected: ErrorCode) {
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), error!(expected));
}

#[test]
fn accepts_safe_oracle_input() {
    assert!(validate_oracle_input(&market_config(), &oracle_input(), 1_030).is_ok());
}

#[test]
fn rejects_zero_and_negative_prices() {
    let mut zero_price = oracle_input();
    zero_price.price = 0;
    assert_error(
        validate_oracle_input(&market_config(), &zero_price, 1_030),
        ErrorCode::InvalidPrice,
    );

    let mut negative_price = oracle_input();
    negative_price.price = -1;
    assert_error(
        validate_oracle_input(&market_config(), &negative_price, 1_030),
        ErrorCode::InvalidPrice,
    );
}

#[test]
fn enforces_confidence_limit_boundaries() {
    let mut zero_confidence = oracle_input();
    zero_confidence.confidence_interval = 0;
    assert!(validate_oracle_input(&market_config(), &zero_confidence, 1_030).is_ok());

    let mut at_limit = oracle_input();
    at_limit.confidence_interval = 2_000;
    assert!(validate_oracle_input(&market_config(), &at_limit, 1_030).is_ok());

    let mut above_limit = oracle_input();
    above_limit.confidence_interval = 2_001;
    assert_error(
        validate_oracle_input(&market_config(), &above_limit, 1_030),
        ErrorCode::ConfidenceTooHigh,
    );
}

#[test]
fn enforces_freshness_boundaries() {
    let mut just_published = oracle_input();
    just_published.timestamp = 1_000;
    assert!(validate_oracle_input(&market_config(), &just_published, 1_000).is_ok());

    let mut exactly_max_age = oracle_input();
    exactly_max_age.timestamp = 940;
    assert!(validate_oracle_input(&market_config(), &exactly_max_age, 1_000).is_ok());

    let mut stale = oracle_input();
    stale.timestamp = 939;
    assert_error(
        validate_oracle_input(&market_config(), &stale, 1_000),
        ErrorCode::StaleOraclePrice,
    );

    let mut future = oracle_input();
    future.timestamp = 1_001;
    assert_error(
        validate_oracle_input(&market_config(), &future, 1_000),
        ErrorCode::OracleTimestampInFuture,
    );
}

#[test]
fn enforces_trade_size_boundaries() {
    let mut at_limit = oracle_input();
    at_limit.trade_size = 1_000;
    assert!(validate_oracle_input(&market_config(), &at_limit, 1_030).is_ok());

    let mut above_limit = oracle_input();
    above_limit.trade_size = 1_001;
    assert_error(
        validate_oracle_input(&market_config(), &above_limit, 1_030),
        ErrorCode::TradeSizeTooLarge,
    );
}

#[test]
fn rejects_invalid_configuration_values() {
    assert_error(
        validate_config(10_001, 60, 1_000),
        ErrorCode::InvalidConfidenceLimit,
    );
    assert_error(validate_config(200, 0, 1_000), ErrorCode::InvalidOracleAge);
    assert_error(validate_config(200, 60, 0), ErrorCode::InvalidMaxTradeSize);
}

#[test]
fn rejects_extremely_large_confidence_without_overflow() {
    let mut input = oracle_input();
    input.confidence_interval = u64::MAX;

    assert_error(
        validate_oracle_input(&market_config(), &input, 1_030),
        ErrorCode::ConfidenceTooHigh,
    );
}
