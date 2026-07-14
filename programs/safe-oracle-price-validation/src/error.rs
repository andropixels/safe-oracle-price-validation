use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Price must be greater than zero")]
    InvalidPrice,
    #[msg("Oracle confidence interval exceeds configured limit")]
    ConfidenceTooHigh,
    #[msg("Oracle data is older than the configured maximum age")]
    StaleOraclePrice,
    #[msg("Trade size exceeds configured maximum")]
    TradeSizeTooLarge,
    #[msg("Only the configured admin can update market configuration")]
    UnauthorizedAdmin,
    #[msg("Confidence limit must be between 0 and 10,000 basis points")]
    InvalidConfidenceLimit,
    #[msg("Maximum oracle age must be greater than zero")]
    InvalidOracleAge,
    #[msg("Maximum trade size must be greater than zero")]
    InvalidMaxTradeSize,
    #[msg("Oracle timestamp is in the future")]
    OracleTimestampInFuture,
    #[msg("Validation arithmetic overflowed")]
    ArithmeticOverflow,
}
