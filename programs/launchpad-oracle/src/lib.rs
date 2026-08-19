use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWxqSWYh4q6dYdAT94noeqKY6AY");

#[program]
pub mod launchpad_oracle {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>, _price_cents: u64) -> Result<()> {
        Ok(())
    }

    pub fn update_price(_ctx: Context<UpdatePrice>, _price_cents: u64) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    pub authority: Signer<'info>,
}

