use anchor_lang::prelude::*;

declare_id!("92yuENSHSzecd4amyE2CEiTCRnef4A7LzFTirNrWQs6B");

#[program]
pub mod calculator {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, init_value:u32) -> Result<()> {
        ctx.accounts.data_account.num = init_value;

        Ok(())
    }

    pub fn Add (ctx: Context<add>,num:u32) -> Result<()> {
        ctx.accounts.data_account.num += num ;
        Ok(())
    }

    pub fn double(ctx: Context<Double>)->Result<()>{
        ctx.accounts.data_account.num*=2;
        Ok(())
    }
}

#[account]
 struct Datashape {
    pub num : u32,
    
}

#[derive(Accounts)]
pub struct Initialize <'info> {
    #[account(init,payer = signer , space = 8+4)]
    pub data_account : Account<'info,Datashape>,
    #[account(mut)]
    pub signer : Signer<'info>,
    pub system_program : Program<'info,System>
}

#[derive(Accounts)]
pub struct Double<'info>{
    pub data_account : Account<'info,Datashape>,
    #[account(mut)]
    pub signer : Signer<'info> 
}
#[derive(Accounts)]
pub struct add <'info>{
    pub data_account : Account<'info,Datashape>,
    #[account(mut)]
    pub signer : Signer<'info>
}