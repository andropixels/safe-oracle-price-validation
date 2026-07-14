use anchor_lang::prelude::*;

use crate::{validate_oracle_input, MarketConfig, OracleInput};

#[derive(Accounts)]
pub struct ValidateOraclePrice<'info> {
    pub market_config: Account<'info, MarketConfig>,
}

pub fn handler(ctx: Context<ValidateOraclePrice>, oracle_input: OracleInput) -> Result<()> {
    let market_config = &ctx.accounts.market_config;
    let now = Clock::get()?.unix_timestamp;

    validate_oracle_input(market_config, &oracle_input, now)
}
