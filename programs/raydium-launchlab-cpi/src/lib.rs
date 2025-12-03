use anchor_lang::prelude::*;
use instructions::{
    create_pool_v1::*
};

pub mod instructions;
pub mod constants;
pub mod state;
pub mod error;

declare_id!("5tQrjq6c9WPz1wtYtLjFJXYNwZQn6G3yknpvmaammsDT");
declare_program!(raydium_launchpad);

#[program]
pub mod raydium_launchlab_cpi {
    use super::*;

    pub fn create_pool(
        ctx: Context<CreatePoolV1>,
        args: CreatePoolArgs
    ) -> Result<()> {
        create_pool_handler(ctx, args)
    }
}