pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;
pub mod validation;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;
pub use validation::*;

declare_id!("DvvHYkNLHHoqKnBJTuw1xv5PARKqZkSHUbt5982bq3ef");

#[program]
pub mod safe_oracle_price_validation {
    use super::*;

    pub fn initialize_market_config(
        ctx: Context<InitializeMarketConfig>,
        max_confidence_bps: u16,
        max_oracle_age_seconds: u64,
        max_trade_size: u64,
    ) -> Result<()> {
        initialize_market_config::handler(
            ctx,
            max_confidence_bps,
            max_oracle_age_seconds,
            max_trade_size,
        )
    }

    pub fn update_market_config(
        ctx: Context<UpdateMarketConfig>,
        max_confidence_bps: u16,
        max_oracle_age_seconds: u64,
        max_trade_size: u64,
    ) -> Result<()> {
        update_market_config::handler(
            ctx,
            max_confidence_bps,
            max_oracle_age_seconds,
            max_trade_size,
        )
    }

    pub fn validate_oracle_price(
        ctx: Context<ValidateOraclePrice>,
        oracle_input: OracleInput,
    ) -> Result<()> {
        validate_oracle_price::handler(ctx, oracle_input)
    }
}
