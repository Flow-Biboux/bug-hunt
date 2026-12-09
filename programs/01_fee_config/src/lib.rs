use anchor_lang::prelude::*;

declare_id!("44oeCv6B7m8c4QtVuV3BEENtz5afiH4bXWSBwE7ApxTh");

/// Fee config: an admin and a fee in basis points.
#[program]
pub mod fee_config {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        require!(fee_bps <= 10_000, ConfigError::FeeTooHigh);
        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.fee_bps = fee_bps;
        Ok(())
    }

    pub fn set_fee(ctx: Context<SetFee>, new_fee_bps: u16) -> Result<()> {
        require!(new_fee_bps <= 10_000, ConfigError::FeeTooHigh);
        ctx.accounts.config.fee_bps = new_fee_bps;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, seeds = [b"config"], bump, has_one = admin)]
    pub config: Account<'info, Config>,
    /// CHECK: caller-supplied account
    pub admin: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u16,
}

#[error_code]
pub enum ConfigError {
    #[msg("Fee is above 100%")]
    FeeTooHigh,
}
