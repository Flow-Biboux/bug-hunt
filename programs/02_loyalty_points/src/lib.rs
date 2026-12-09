use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("8qVCQAKtxdaXioXa9HcpMLTJjEQWxgfsjbGqxsgZfaE2");

/// Users redeem loyalty points for SOL from a treasury.
/// The payout rate (lamports per point) is read from a RateFeed account
/// written by `publish_rate`.
#[program]
pub mod loyalty_points {
    use super::*;

    pub fn publish_rate(ctx: Context<PublishRate>, rate: u64) -> Result<()> {
        let feed = &mut ctx.accounts.rate_feed;
        feed.authority = ctx.accounts.authority.key();
        feed.rate = rate;
        Ok(())
    }

    /// Welcome bonus: 100 points.
    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.points.user = ctx.accounts.user.key();
        ctx.accounts.points.balance = 100;
        Ok(())
    }

    pub fn redeem(ctx: Context<Redeem>, points: u64) -> Result<()> {
        let rate = {
            let data = ctx.accounts.rate_feed.try_borrow_data()?;
            require!(data.len() >= 16, RedeemError::BadFeed);
            u64::from_le_bytes(data[8..16].try_into().unwrap())
        };

        let p = &mut ctx.accounts.points;
        p.balance = p.balance.checked_sub(points).ok_or(RedeemError::NotEnoughPoints)?;
        let payout = points.checked_mul(rate).ok_or(RedeemError::BadFeed)?;

        let seeds: &[&[u8]] = &[b"treasury", &[ctx.bumps.treasury]];
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.treasury.to_account_info(),
                    to: ctx.accounts.user.to_account_info(),
                },
                &[seeds],
            ),
            payout,
        )
    }
}

#[derive(Accounts)]
pub struct PublishRate<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(init, payer = authority, space = 8 + RateFeed::INIT_SPACE, seeds = [b"rate"], bump)]
    pub rate_feed: Account<'info, RateFeed>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Join<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(init, payer = user, space = 8 + Points::INIT_SPACE, seeds = [b"points", user.key().as_ref()], bump)]
    pub points: Account<'info, Points>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, seeds = [b"points", user.key().as_ref()], bump, has_one = user)]
    pub points: Account<'info, Points>,
    #[account(mut, seeds = [b"treasury"], bump)]
    pub treasury: SystemAccount<'info>,
    /// CHECK: caller-supplied account
    pub rate_feed: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct RateFeed {
    pub rate: u64, // lamports per point
    pub authority: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct Points {
    pub user: Pubkey,
    pub balance: u64,
}

#[error_code]
pub enum RedeemError {
    #[msg("Rate feed is malformed")]
    BadFeed,
    #[msg("Not enough points")]
    NotEnoughPoints,
}
