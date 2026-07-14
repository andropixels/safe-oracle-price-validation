use anchor_lang::prelude::*;

use crate::{error::ErrorCode, validate_config, MarketConfig, MARKET_CONFIG_SEED};

#[derive(Accounts)]
pub struct UpdateMarketConfig<'info> {
    #[account(
        mut,
        seeds = [MARKET_CONFIG_SEED, market_config.admin.as_ref()],
        bump = market_config.bump,
        has_one = admin @ ErrorCode::UnauthorizedAdmin
    )]
    pub market_config: Account<'info, MarketConfig>,
    pub admin: Signer<'info>,
}

pub fn handler(
    ctx: Context<UpdateMarketConfig>,
    max_confidence_bps: u16,
    max_oracle_age_seconds: u64,
    max_trade_size: u64,
) -> Result<()> {
    validate_config(max_confidence_bps, max_oracle_age_seconds, max_trade_size)?;

    let market_config = &mut ctx.accounts.market_config;
    market_config.max_confidence_bps = max_confidence_bps;
    market_config.max_oracle_age_seconds = max_oracle_age_seconds;
    market_config.max_trade_size = max_trade_size;

    Ok(())
}
