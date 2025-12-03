use anchor_lang::{prelude::Pubkey, pubkey};

pub const DEV_PUBKEY: Pubkey = pubkey!("BjjFpCbTrFVn3ZgcdCv4jTLAzbbDCMV1Vo115XJSJ7XG");
pub const WRAPPED_SOL_MINT: Pubkey = pubkey!("So11111111111111111111111111111111111111112");
pub const GLOBAL_CONFIG: Pubkey = pubkey!("6s1xP3hpbAfFoNtUNF8mfHsjr2Bd97JxFJRWLbL6aHuX");
pub const PLATFORM_CONFIG: Pubkey = pubkey!("FfYek5vEz23cMkWsdJwG2oa6EphsvXSHrGpdALN4g6W1");

pub mod seeds {
    pub const AUTH_SEED: &[u8] = b"vault_auth_seed";
    pub const POOL_SEED: &[u8] = b"pool";
    pub const POOL_VAULT_SEED: &[u8] = b"pool_vault";
    pub const EVENT_AUTHORITY_SEED: &[u8] = b"__event_authority";
    pub const METADATA_SEED: &[u8] = b"metadata";
    pub const BASE_MINT_SEED: &[u8] = b"base_mint";
    pub const USER_POOL_COUNT_SEED: &[u8] = b"user_pool_count";
}