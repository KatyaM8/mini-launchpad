use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};
use launchpad_oracle::OracleState;

declare_id!("7gpL4JnvD7LHsSnQ7C3dHp2dF76Eidsxns5dQ4KVaRSs");

pub const CONFIG_SEED: &[u8] = b"config";
pub const MINT_AUTHORITY_SEED: &[u8] = b"mint-authority";
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
pub const MAX_DECIMALS: u8 = 9;

#[program]
pub mod launchpad_minter {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        treasury: Pubkey,
        launch_fee_cents: u64,
        max_price_age: i64,
    ) -> Result<()> {
        require!(treasury != Pubkey::default(), MinterError::InvalidTreasury);
        require!(launch_fee_cents > 0, MinterError::InvalidFee);
        require!(max_price_age > 0, MinterError::InvalidMaxPriceAge);

        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.treasury = treasury;
        config.oracle_state = ctx.accounts.oracle_state.key();
        config.launch_fee_cents = launch_fee_cents;
        config.max_price_age = max_price_age;
        config.bump = ctx.bumps.config;

        Ok(())
    }

    pub fn create_token(ctx: Context<CreateToken>, decimals: u8, supply: u64) -> Result<()> {
        require!(decimals <= MAX_DECIMALS, MinterError::TooManyDecimals);
        require!(supply > 0, MinterError::InvalidSupply);

        let now = Clock::get()?.unix_timestamp;
        let oracle = &ctx.accounts.oracle_state;
        let price_age = now
            .checked_sub(oracle.last_updated)
            .ok_or(error!(MinterError::MathOverflow))?;

        require!(price_age >= 0, MinterError::InvalidOracleTime);
        require!(
            price_age <= ctx.accounts.config.max_price_age,
            MinterError::StalePrice
        );

        let fee_lamports =
            calculate_fee_lamports(ctx.accounts.config.launch_fee_cents, oracle.price_cents)?;
        let multiplier = 10_u64
            .checked_pow(decimals as u32)
            .ok_or(error!(MinterError::MathOverflow))?;
        let mint_amount = supply
            .checked_mul(multiplier)
            .ok_or(error!(MinterError::MathOverflow))?;

        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.payer.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            fee_lamports,
        )?;

        let signer_seeds: &[&[&[u8]]] = &[&[MINT_AUTHORITY_SEED, &[ctx.bumps.mint_authority]]];
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer_seeds,
            ),
            mint_amount,
        )?;

        emit!(TokenCreated {
            mint: ctx.accounts.mint.key(),
            creator: ctx.accounts.payer.key(),
            token_account: ctx.accounts.user_token_account.key(),
            amount: mint_amount,
            fee_lamports,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + MinterConfig::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, MinterConfig>,
    pub oracle_state: Account<'info, OracleState>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(decimals: u8)]
pub struct CreateToken<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, MinterConfig>,
    #[account(
        address = config.oracle_state @ MinterError::WrongOracle
    )]
    pub oracle_state: Account<'info, OracleState>,
    /// CHECK: This PDA only signs the mint_to CPI and does not store data.
    #[account(
        seeds = [MINT_AUTHORITY_SEED],
        bump
    )]
    pub mint_authority: UncheckedAccount<'info>,
    #[account(
        init,
        payer = payer,
        mint::decimals = decimals,
        mint::authority = mint_authority
    )]
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = payer
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        address = config.treasury @ MinterError::WrongTreasury
    )]
    pub treasury: SystemAccount<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct MinterConfig {
    pub admin: Pubkey,
    pub treasury: Pubkey,
    pub oracle_state: Pubkey,
    pub launch_fee_cents: u64,
    pub max_price_age: i64,
    pub bump: u8,
}

#[event]
pub struct TokenCreated {
    pub mint: Pubkey,
    pub creator: Pubkey,
    pub token_account: Pubkey,
    pub amount: u64,
    pub fee_lamports: u64,
}

pub fn calculate_fee_lamports(launch_fee_cents: u64, price_cents: u64) -> Result<u64> {
    require!(price_cents > 0, MinterError::InvalidOraclePrice);

    launch_fee_cents
        .checked_mul(LAMPORTS_PER_SOL)
        .ok_or(error!(MinterError::MathOverflow))?
        .checked_div(price_cents)
        .ok_or(error!(MinterError::MathOverflow))
}

#[error_code]
pub enum MinterError {
    #[msg("Treasury address is invalid")]
    InvalidTreasury,
    #[msg("Launch fee must be greater than zero")]
    InvalidFee,
    #[msg("Maximum oracle price age must be greater than zero")]
    InvalidMaxPriceAge,
    #[msg("Token supply must be greater than zero")]
    InvalidSupply,
    #[msg("Token decimals cannot be greater than 9")]
    TooManyDecimals,
    #[msg("Oracle price must be greater than zero")]
    InvalidOraclePrice,
    #[msg("Oracle price is stale")]
    StalePrice,
    #[msg("Oracle timestamp cannot be in the future")]
    InvalidOracleTime,
    #[msg("Wrong oracle account")]
    WrongOracle,
    #[msg("Wrong treasury account")]
    WrongTreasury,
    #[msg("Arithmetic overflow")]
    MathOverflow,
}
