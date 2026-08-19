use anchor_lang::prelude::*;

declare_id!("DCTTTsz7sXgmVBYBU5N7658WHTsQfayWBduqqNJLmE1o");

pub const ORACLE_SEED: &[u8] = b"oracle";

#[program]
pub mod launchpad_oracle {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, price_cents: u64) -> Result<()> {
        require!(price_cents > 0, OracleError::InvalidPrice);

        let oracle = &mut ctx.accounts.oracle_state;
        oracle.authority = ctx.accounts.authority.key();
        oracle.price_cents = price_cents;
        oracle.last_updated = Clock::get()?.unix_timestamp;
        oracle.bump = ctx.bumps.oracle_state;

        emit!(PriceUpdated {
            price_cents,
            updated_at: oracle.last_updated,
        });

        Ok(())
    }

    pub fn update_price(ctx: Context<UpdatePrice>, price_cents: u64) -> Result<()> {
        require!(price_cents > 0, OracleError::InvalidPrice);

        let oracle = &mut ctx.accounts.oracle_state;
        oracle.price_cents = price_cents;
        oracle.last_updated = Clock::get()?.unix_timestamp;

        emit!(PriceUpdated {
            price_cents,
            updated_at: oracle.last_updated,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + OracleState::INIT_SPACE,
        seeds = [ORACLE_SEED],
        bump
    )]
    pub oracle_state: Account<'info, OracleState>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    #[account(
        mut,
        seeds = [ORACLE_SEED],
        bump = oracle_state.bump,
        constraint = oracle_state.authority == authority.key() @ OracleError::Unauthorized
    )]
    pub oracle_state: Account<'info, OracleState>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct OracleState {
    pub authority: Pubkey,
    pub price_cents: u64,
    pub last_updated: i64,
    pub bump: u8,
}

#[event]
pub struct PriceUpdated {
    pub price_cents: u64,
    pub updated_at: i64,
}

#[error_code]
pub enum OracleError {
    #[msg("Price must be greater than zero")]
    InvalidPrice,
    #[msg("Only the oracle authority can update the price")]
    Unauthorized,
}
