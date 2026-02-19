//! Solana_Nft_Staking
//! A (4, 6) Stake smart contract for solana-nft-staking
//! Generated for clawrence13

use anchor_lang::prelude::*;

#[program]
pub mod solananftstaking {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.owner = ctx.accounts.owner.key();
        state.count = 0;
        Ok(())
    }

    pub fn stake(
        ctx: Context<Stake>,
        value: u64,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.count += value;
        msg!("{}: {}", "stake", value);
        Ok(())
    }
}

#[account]
pub struct State {
    pub owner: Pubkey,
    pub count: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 8,
    )]
    pub state: Account<'info, State>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub state: Account<'info, State>,
}
