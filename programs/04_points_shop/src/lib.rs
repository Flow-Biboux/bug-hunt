use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("7KkDfvsYt4MkwygHscJjQ7bAtY1Nfe8o3iF3LKptdMtx");

/// A points shop with a price (lamports per point) and a supply.
/// `buy(qty)` takes SOL from the buyer and records `qty` points.
#[program]
pub mod points_shop {
    use super::*;

    pub fn open_shop(ctx: Context<OpenShop>, price: u64, supply: u64) -> Result<()> {
        let shop = &mut ctx.accounts.shop;
        shop.owner = ctx.accounts.owner.key();
        shop.price = price;
        shop.supply_left = supply;
        Ok(())
    }

    pub fn buy(ctx: Context<Buy>, qty: u64) -> Result<()> {
        let shop = &mut ctx.accounts.shop;
        require!(qty > 0 && qty <= shop.supply_left, ShopError::OutOfStock);

        let cost = qty * shop.price;
        shop.supply_left -= qty;

        transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.buyer.to_account_info(),
                    to: ctx.accounts.owner.to_account_info(),
                },
            ),
            cost,
        )?;

        let receipt = &mut ctx.accounts.receipt;
        receipt.buyer = ctx.accounts.buyer.key();
        receipt.qty = qty;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct OpenShop<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(init, payer = owner, space = 8 + Shop::INIT_SPACE, seeds = [b"shop", owner.key().as_ref()], bump)]
    pub shop: Account<'info, Shop>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Buy<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub shop: Account<'info, Shop>,
    #[account(mut)]
    pub owner: SystemAccount<'info>,
    #[account(init, payer = buyer, space = 8 + Receipt::INIT_SPACE, seeds = [b"receipt", shop.key().as_ref(), buyer.key().as_ref()], bump)]
    pub receipt: Account<'info, Receipt>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Shop {
    pub owner: Pubkey,
    pub price: u64,
    pub supply_left: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Receipt {
    pub buyer: Pubkey,
    pub qty: u64,
}

#[error_code]
pub enum ShopError {
    #[msg("Quantity is zero or above the supply")]
    OutOfStock,
}
