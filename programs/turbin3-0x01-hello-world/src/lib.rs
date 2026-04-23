use anchor_lang::prelude::*;

declare_id!("5qi77UrYfY4S3ngS2xDd5Rks6UHZUqEvEGt9BnXk76y1");

#[program]
pub mod turbin3_0x01_hello_world {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
