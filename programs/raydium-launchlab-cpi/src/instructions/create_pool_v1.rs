use crate::{
    constants::{GLOBAL_CONFIG, PLATFORM_CONFIG, WRAPPED_SOL_MINT, seeds },
    raydium_launchpad::{
        cpi::{accounts::InitializeV2, initialize_v2}, 
        program::RaydiumLaunchpad,
        types::{AmmCreatorFeeOn, ConstantCurve, CurveParams, MintParams, VestingParams},
    },
    state::UserPoolCount,
    error::ErrorCode,
};
use anchor_lang::prelude::*;
use anchor_spl::{
    metadata::Metadata,
    token::Token,
    token_interface::{ Mint, TokenInterface},
};

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CreatePoolArgs {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub decimals: u8,
    pub pool_count: u64,  
}

/// Accounts required for creating a new trading pool via CPI
#[derive(Accounts)]
#[instruction(args: CreatePoolArgs)] 
pub struct CreatePoolV1<'info> {
    /// Raydium launchpad program
    pub launchpad_program: Program<'info, RaydiumLaunchpad>,
    /// The account paying for costs (used as user for count PDA)
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account()]
    pub creator: Signer<'info>,
    /// Global config (hardcode or derive; replace with actual known ID if needed)
    /// CHECK: raydium program checks
    #[account(address = GLOBAL_CONFIG)]
    pub global_config: UncheckedAccount<'info>,
    /// Platform config (hardcode or derive; replace with actual known ID if needed)
    /// CHECK: raydium program checks
    #[account(address = PLATFORM_CONFIG)]
    pub platform_config: UncheckedAccount<'info>,
    /// PDA authority for Raydium (seeded)
    /// CHECK: raydium program checks
    #[account(
        seeds = [seeds::AUTH_SEED],
        bump,
        seeds::program = launchpad_program.key(),
    )]
    pub authority: AccountInfo<'info>,
    /// PDA to store pool count per user (moved up; baseMint depends on it)
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + 8, // Discriminator + u64
        seeds = [seeds::USER_POOL_COUNT_SEED, payer.key().as_ref()],
        bump,
    )]
    pub user_pool_count: Account<'info, UserPoolCount>,
    /// Base mint as PDA of this program
    /// CHECK: raydium program checks
    #[account(
        mut,
        seeds = [seeds::BASE_MINT_SEED, payer.key().as_ref(), args.pool_count.to_le_bytes().as_ref()],  // Use args.pool_count
        bump,
        // mint::decimals = args.decimals,
        // mint::authority = authority,
        // mint::token_program = base_token_program,
    )]
    pub base_mint: UncheckedAccount<'info>,
    /// PDA state PDA (seeded; now after baseMint)
    /// CHECK: raydium program checks
    #[account(
        mut,
        seeds = [
            seeds::POOL_SEED,
            base_mint.key().as_ref(),
            WRAPPED_SOL_MINT.as_ref()
        ],
        bump,
        seeds::program = launchpad_program.key(),
    )]
    pub pool_state: AccountInfo<'info>,
    /// Quote mint (hardcoded to WSOL for minimization)
    #[account(
        address = WRAPPED_SOL_MINT,
        mint::token_program = quote_token_program
    )]
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,
    /// Base vault PDA (seeded; now after poolState)
    /// CHECK: raydium program checks
    #[account(
        mut,
        seeds = [
            seeds::POOL_VAULT_SEED,
            pool_state.key().as_ref(),
            base_mint.key().as_ref(),
        ],
        bump,
        seeds::program = launchpad_program.key(),
    )]
    pub base_vault: AccountInfo<'info>,
    /// Quote vault PDA (seeded; now after poolState)
    /// CHECK: raydium program checks
    #[account(
        mut,
        seeds = [
            seeds::POOL_VAULT_SEED,
            pool_state.key().as_ref(),
            quote_mint.key().as_ref(),
        ],
        bump,
        seeds::program = launchpad_program.key(),
    )]
    pub quote_vault: AccountInfo<'info>,
    /// Metadata account (seeded or passed minimally)
   #[account(
        mut,
        seeds = [
            seeds::METADATA_SEED,
            metadata_program.key().as_ref(),
            base_mint.key().as_ref(),
        ],
        seeds::program = metadata_program.key(),
        bump,
    )]
    pub metadata_account: SystemAccount<'info>,
    /// Base token program
    #[account(address = anchor_spl::token::spl_token::id())]
    pub base_token_program: Interface<'info, TokenInterface>,
    /// Quote token program
    pub quote_token_program: Program<'info, Token>,
    /// Metadata program
    pub metadata_program: Program<'info, Metadata>,
    /// System program
    pub system_program: Program<'info, System>,
    /// Rent sysvar
    pub rent_program: Sysvar<'info, Rent>,
    /// Event authority PDA (seeded)
    /// CHECK: raydium program checks
    #[account(
        seeds = [seeds::EVENT_AUTHORITY_SEED],
        seeds::program = launchpad_program.key(),
        bump
    )]
    pub event_authority: AccountInfo<'info>,
}

/// Creates a new trading pool via CPI to Raydium's initialize_v2
pub fn create_pool_handler<'info>(
    ctx: Context<CreatePoolV1<'info>>,
    args: CreatePoolArgs,
) -> Result<()> {
    if args.name.is_empty() {
        return err!(ErrorCode::InvalidParams);
    }

    let cpi_accounts = InitializeV2 {  // Use InitializeV2 from IDL
        payer: ctx.accounts.payer.to_account_info(),
        creator: ctx.accounts.creator.to_account_info(),
        global_config: ctx.accounts.global_config.to_account_info(),
        platform_config: ctx.accounts.platform_config.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
        pool_state: ctx.accounts.pool_state.to_account_info(),
        base_mint: ctx.accounts.base_mint.to_account_info(),
        base_vault: ctx.accounts.base_vault.to_account_info(),
        quote_mint: ctx.accounts.quote_mint.to_account_info(),
        quote_vault: ctx.accounts.quote_vault.to_account_info(),
        metadata_account: ctx.accounts.metadata_account.to_account_info(),
        base_token_program: ctx.accounts.base_token_program.to_account_info(),
        quote_token_program: ctx.accounts.quote_token_program.to_account_info(),
        metadata_program: ctx.accounts.metadata_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent_program: ctx.accounts.rent_program.to_account_info(),
        event_authority: ctx.accounts.event_authority.to_account_info(),
        program: ctx.accounts.launchpad_program.to_account_info(),
    };

    let base_mint_param = MintParams {
        name: args.name.clone(),
        symbol: args.symbol.clone(),
        uri: args.uri.clone(),
        decimals: args.decimals,
    };

    let curve_params = CurveParams::Constant {
        data: ConstantCurve {
            supply: 1_000_000_000_000_000,
            total_base_sell: 800_000_000_000_000,
            total_quote_fund_raising: 85_000_000_000,
            migrate_type: 1,
        },
    };

    let vesting_params = VestingParams {
        total_locked_amount: 0,
        cliff_period: 0,
        unlock_period: 0,
    };

    let amm_fee_on = AmmCreatorFeeOn::QuoteToken;

    // Use new_with_signer for PDA signing
    let payer = ctx.accounts.payer.key();
    let base_mint_bump = ctx.bumps.base_mint;
    let signer_seeds = &[
        seeds::BASE_MINT_SEED,
        payer.as_ref(),
        &args.pool_count.to_le_bytes(),
        &[base_mint_bump],
    ];

    initialize_v2(
        CpiContext::new_with_signer(
            ctx.accounts.launchpad_program.to_account_info(),
            cpi_accounts,
            &[signer_seeds],  // Provide signer seeds for the PDA
        ),
        base_mint_param,
        curve_params,
        vesting_params,
        amm_fee_on,
    )?;

    ctx.accounts.user_pool_count.count += 1;

    Ok(())
}