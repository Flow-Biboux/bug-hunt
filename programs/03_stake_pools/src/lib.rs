use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("56k1nZa6eoYfPzsRm3q5oZebnpafbkuapvrkVUJN6Y9G");

/// Staking pools, each with its own reward rate (percent).
/// Users stake SOL in a pool and claim `amount * rate / 100`.
#[program]
pub mod stake_pools {
    use super::*;

    pub fn create_pool(ctx: Context<CreatePool>, rate: u64) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.authority = ctx.accounts.authority.key();
        pool.rate = rate;
        Ok(())
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.owner.to_account_info(),
                    to: ctx.accounts.pool_vault.to_account_info(),
                },
            ),
            amount,
        )?;
        let s = &mut ctx.accounts.stake;
        s.owner = ctx.accounts.owner.key();
        s.pool = ctx.accounts.pool.key();
        s.amount = amount;
        s.claimed = false;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let s = &mut ctx.accounts.stake;
        require!(!s.claimed, PoolError::AlreadyClaimed);
        s.claimed = true;

        let payout = s
            .amount
            .checked_mul(ctx.accounts.pool.rate)
            .and_then(|v| v.checked_div(100))
            .ok_or(PoolError::MathError)?;

        let pool_key = ctx.accounts.pool.key();
        let seeds: &[&[u8]] = &[b"vault", pool_key.as_ref(), &[ctx.bumps.pool_vault]];
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.pool_vault.to_account_info(),
                    to: ctx.accounts.owner.to_account_info(),
                },
                &[seeds],
            ),
            payout,
        )
    }
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(init, payer = authority, space = 8 + Pool::INIT_SPACE, seeds = [b"pool", authority.key().as_ref()], bump)]
    pub pool: Account<'info, Pool>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub pool: Account<'info, Pool>,
    #[account(mut, seeds = [b"vault", pool.key().as_ref()], bump)]
    pub pool_vault: SystemAccount<'info>,
    #[account(init, payer = owner, space = 8 + StakeAccount::INIT_SPACE, seeds = [b"stake", pool.key().as_ref(), owner.key().as_ref()], bump)]
    pub stake: Account<'info, StakeAccount>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    pub pool: Account<'info, Pool>,
    #[account(mut, seeds = [b"vault", pool.key().as_ref()], bump)]
    pub pool_vault: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub authority: Pubkey,
    pub rate: u64,
}

#[account]
#[derive(InitSpace)]
pub struct StakeAccount {
    pub owner: Pubkey,
    pub pool: Pubkey,
    pub amount: u64,
    pub claimed: bool,
}

#[error_code]
pub enum PoolError {
    #[msg("Already claimed")]
    AlreadyClaimed,
    #[msg("Math error")]
    MathError,
}
