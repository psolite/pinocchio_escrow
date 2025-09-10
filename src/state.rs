use pinocchio::pubkey::Pubkey;



#[repr(C)]
pub struct Escrow{
    pub seed: u64,
    pub maker: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub receive: u64,
    pub bump: [u8; 1]
}