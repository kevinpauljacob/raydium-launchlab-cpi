use anchor_lang::prelude::*;

#[account]
pub struct UserPoolCount {
    pub count: u64,
}