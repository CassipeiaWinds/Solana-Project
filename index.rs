use anchor_lang::prelude::*;

declare_id!();

#[program]
pub mod librarby{
    use super::*;
    pub fn clibrarby() -> Result<()> {
        //code
    }
}

#[account]
#[derive(InitSpace)]
pub struct Librarby {
    owner: Pubkey,

    #[max_len(68)]
    contribuidor: String,

    #[max_len(20)]
    datos: Vsc<Informe>
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Informe {
    nombrecomun : String,
    #[max_len(100)]
    nombrecientifico : String,
    #[max_len(100)]
    reino : String,
    #[max_len(100)]
    familia : String,
    #[max_len(100)]
    dieta : String,
    #[max_len(30)]
    conservacion : String,
    #[max_len(50)]
    descripcion : String,
    #[max_len(999)]
    extinto: bool,
}

#[derive(Accounts)]
pub struct Nuevalibrarby {
    #[account(mut)]
    pub owner: Signer <'info>,

    #[account(
        init,
        payer = owner,
        space = Biblioteca::INIT_SPACE + 8,
        seeds=[b"librarby", owner.key().as_ref()]
        bump
    )]
    pub librarby: Account <'info, Biblioteca>,
    pub system_program: Program<'info, System>,

}

pub struct NuevoRegistro {
    pub owner: Signer <'info>,

    #[account(mut)]
    pub librarby: Account <'info, Biblioteca>, 
}
