use anchor_lang::prelude::*;

declare_id!("So11111111111111111111111111111111111111112");

#[program]
pub mod launchpad_minter {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }

    pub fn create_token(_ctx: Context<CreateToken>, _decimals: u8, _supply: u64) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct CreateToken<'info> {
    pub payer: Signer<'info>,
}

