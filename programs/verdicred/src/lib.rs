use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use error::*;
pub use instructions::*;
pub use state::*;

declare_id!("7NyVafDX4v2jdpznKeTqZykjfoPM2C2WSY9Ha9A9wRdL");

#[program]
pub mod verdicred {
    use super::*;

    pub fn initialize_registry(ctx: Context<InitializeRegistry>) -> Result<()> {
        instructions::initialize_registry_handler(ctx)
    }
}
