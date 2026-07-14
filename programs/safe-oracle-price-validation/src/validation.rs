use anchor_lang::prelude::*;

use crate::{
    error::ErrorCode, MarketConfig, OracleInput, BASIS_POINTS_DIVISOR, MAX_CONFIDENCE_BPS,
};

pub fn validate_config(
    max_confidence_bps: u16,
    max_oracle_age_seconds: u64,
    max_trade_size: u64,
) -> Result<()> {
    require!(
        max_confidence_bps <= MAX_CONFIDENCE_BPS,
        ErrorCode::InvalidConfidenceLimit
    );
    require!(max_oracle_age_seconds > 0, ErrorCode::InvalidOracleAge);
    require!(max_trade_size > 0, ErrorCode::InvalidMaxTradeSize);

    Ok(())
}

pub fn validate_oracle_input(
    market_config: &MarketConfig,
    oracle_input: &OracleInput,
    current_timestamp: i64,
) -> Result<()> {
    require!(oracle_input.price > 0, ErrorCode::InvalidPrice);
    require!(
        oracle_input.timestamp <= current_timestamp,
        ErrorCode::OracleTimestampInFuture
    );

    let age = current_timestamp
        .checked_sub(oracle_input.timestamp)
        .ok_or(error!(ErrorCode::ArithmeticOverflow))? as u64;

    require!(
        age <= market_config.max_oracle_age_seconds,
        ErrorCode::StaleOraclePrice
    );
    require!(
        oracle_input.trade_size <= market_config.max_trade_size,
        ErrorCode::TradeSizeTooLarge
    );

    let confidence_scaled = (oracle_input.confidence_interval as u128)
        .checked_mul(BASIS_POINTS_DIVISOR)
        .ok_or(error!(ErrorCode::ArithmeticOverflow))?;
    let max_confidence_scaled = (oracle_input.price as u128)
        .checked_mul(market_config.max_confidence_bps as u128)
        .ok_or(error!(ErrorCode::ArithmeticOverflow))?;

    require!(
        confidence_scaled <= max_confidence_scaled,
        ErrorCode::ConfidenceTooHigh
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> MarketConfig {
        MarketConfig {
            admin: Pubkey::new_unique(),
            max_confidence_bps: 200,
            max_oracle_age_seconds: 60,
            max_trade_size: 1_000,
            bump: 255,
        }
    }

    fn input() -> OracleInput {
        OracleInput {
            price: 100_000,
            confidence_interval: 1_000,
            timestamp: 1_000,
            trade_size: 500,
        }
    }

    fn assert_error(result: Result<()>, expected: ErrorCode) {
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, error!(expected));
    }

    #[test]
    fn valid_input_passes() {
        assert!(validate_oracle_input(&config(), &input(), 1_030).is_ok());
    }

    #[test]
    fn zero_price_fails() {
        let mut input = input();
        input.price = 0;

        assert_error(
            validate_oracle_input(&config(), &input, 1_030),
            ErrorCode::InvalidPrice,
        );
    }

    #[test]
    fn negative_price_fails() {
        let mut input = input();
        input.price = -1;

        assert_error(
            validate_oracle_input(&config(), &input, 1_030),
            ErrorCode::InvalidPrice,
        );
    }

    #[test]
    fn confidence_exactly_at_limit_passes() {
        let mut input = input();
        input.confidence_interval = 2_000;

        assert!(validate_oracle_input(&config(), &input, 1_030).is_ok());
    }

    #[test]
    fn confidence_above_limit_fails() {
        let mut input = input();
        input.confidence_interval = 2_001;

        assert_error(
            validate_oracle_input(&config(), &input, 1_030),
            ErrorCode::ConfidenceTooHigh,
        );
    }

    #[test]
    fn stale_boundary_is_inclusive() {
        let mut input = input();
        input.timestamp = 940;

        assert!(validate_oracle_input(&config(), &input, 1_000).is_ok());
    }

    #[test]
    fn stale_oracle_fails() {
        let mut input = input();
        input.timestamp = 939;

        assert_error(
            validate_oracle_input(&config(), &input, 1_000),
            ErrorCode::StaleOraclePrice,
        );
    }

    #[test]
    fn future_timestamp_fails() {
        let mut input = input();
        input.timestamp = 1_001;

        assert_error(
            validate_oracle_input(&config(), &input, 1_000),
            ErrorCode::OracleTimestampInFuture,
        );
    }

    #[test]
    fn max_trade_size_boundary_passes() {
        let mut input = input();
        input.trade_size = 1_000;

        assert!(validate_oracle_input(&config(), &input, 1_030).is_ok());
    }

    #[test]
    fn trade_size_above_limit_fails() {
        let mut input = input();
        input.trade_size = 1_001;

        assert_error(
            validate_oracle_input(&config(), &input, 1_030),
            ErrorCode::TradeSizeTooLarge,
        );
    }

    #[test]
    fn invalid_confidence_limit_fails() {
        assert_error(
            validate_config(10_001, 60, 1_000),
            ErrorCode::InvalidConfidenceLimit,
        );
    }

    #[test]
    fn invalid_oracle_age_fails() {
        assert_error(validate_config(200, 0, 1_000), ErrorCode::InvalidOracleAge);
    }

    #[test]
    fn invalid_max_trade_size_fails() {
        assert_error(validate_config(200, 60, 0), ErrorCode::InvalidMaxTradeSize);
    }
}
