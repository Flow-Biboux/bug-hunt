use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;

declare_id!("26C84KMwhcd5414Uxxb2Xunw3t1hZ35mmBdLiZAo12dd");

pub const MEMBERSHIP_FEE: u64 = 100_000_000; // 0.1 SOL

/// Memberships: `join` creates one, `activate` pays 0.1 SOL to the treasury
/// through a CPI and marks it active.
#[program]
pub mod membership {
    use super::*;

    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.membership.member = ctx.accounts.member.key();
        ctx.accounts.membership.active = false;
        Ok(())
    }

    pub fn activate(ctx: Context<Activate>) -> Result<()> {
        // instruction data: u32 LE index, then u64 LE lamports
        let mut data = vec![2, 0, 0, 0];
        data.extend_from_slice(&MEMBERSHIP_FEE.to_le_bytes());

        let ix = Instruction {
            program_id: ctx.accounts.payment_program.key(),
            accounts: vec![
                AccountMeta::new(ctx.accounts.member.key(), true),
                AccountMeta::new(ctx.accounts.treasury.key(), false),
            ],
            data,
        };
        invoke(
            &ix,
            &[
                ctx.accounts.member.to_account_info(),
                ctx.accounts.treasury.to_account_info(),
            ],
        )?;

        ctx.accounts.membership.active = true;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Join<'info> {
    #[account(mut)]
    pub member: Signer<'info>,
    #[account(init, payer = member, space = 8 + Membership::INIT_SPACE, seeds = [b"member", member.key().as_ref()], bump)]
    pub membership: Account<'info, Membership>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Activate<'info> {
    #[account(mut)]
    pub member: Signer<'info>,
    #[account(mut, seeds = [b"member", member.key().as_ref()], bump, has_one = member)]
    pub membership: Account<'info, Membership>,
    #[account(mut, seeds = [b"treasury"], bump)]
    pub treasury: SystemAccount<'info>,
    /// CHECK: caller-supplied account
    pub payment_program: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Membership {
    pub member: Pubkey,
    pub active: bool,
}
