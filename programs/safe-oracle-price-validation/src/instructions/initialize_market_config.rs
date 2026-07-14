use anchor_lang::prelude::*;

use crate::{validate_config, MarketConfig, MARKET_CONFIG_SEED};

#[derive(Accounts)]
pub struct InitializeMarketConfig<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + MarketConfig::INIT_SPACE,
        seeds = [MARKET_CONFIG_SEED, admin.key().as_ref()],
        bump
    )]
    pub market_config: Account<'info, MarketConfig>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeMarketConfig>,
    max_confidence_bps: u16,
    max_oracle_age_seconds: u64,
    max_trade_size: u64,
) -> Result<()> {
    validate_config(max_confidence_bps, max_oracle_age_seconds, max_trade_size)?;

    let market_config = &mut ctx.accounts.market_config;
    market_config.admin = ctx.accounts.admin.key();
    market_config.max_confidence_bps = max_confidence_bps;
    market_config.max_oracle_age_seconds = max_oracle_age_seconds;
    market_config.max_trade_size = max_trade_size;
    market_config.bump = ctx.bumps.market_config;

    Ok(())
}
