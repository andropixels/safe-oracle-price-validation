use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct MarketConfig {
    pub admin: Pubkey,
    pub max_confidence_bps: u16,
    pub max_oracle_age_seconds: u64,
    pub max_trade_size: u64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq)]
pub struct OracleInput {
    pub price: i64,
    pub confidence_interval: u64,
    pub timestamp: i64,
    pub trade_size: u64,
}
