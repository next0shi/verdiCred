use litesvm::LiteSVM;
use litesvm_token::{
    get_spl_account,
    spl_token::{
        instruction::AuthorityType,
        state::{Account as TokenAccount, Mint},
    },
    Burn, CreateAssociatedTokenAccount, CreateMint, MintTo, SetAuthority,
};
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn smoke_token2022_mint_then_remove_authority_then_burn() {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    let authority = Keypair::new(); // stands in for the Config PDA
    let holder = Keypair::new();

    // 0 decimals, authority set, no freeze authority
    let mint = CreateMint::new(&mut svm, &payer)
        .authority(&authority.pubkey())
        .decimals(0)
        .send()
        .unwrap();
    let ata = CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
        .owner(&holder.pubkey())
        .send()
        .unwrap();

    MintTo::new(&mut svm, &payer, &mint, &ata, 100)
        .owner(&authority)
        .send()
        .unwrap();

    // Remove the mint authority, as IX-08 will do
    SetAuthority::new(&mut svm, &payer, &mint, AuthorityType::MintTokens)
        .owner(&authority)
        .send()
        .unwrap();
    let m: Mint = get_spl_account(&svm, &mint).unwrap();
    assert!(m.mint_authority.is_none());

    // A second mint must now fail
    svm.expire_blockhash();
    assert!(MintTo::new(&mut svm, &payer, &mint, &ata, 1)
        .owner(&authority)
        .send()
        .is_err());

    // The holder can burn their own tokens
    Burn::new(&mut svm, &payer, &mint, &ata, 40)
        .owner(&holder)
        .send()
        .unwrap();
    let acct: TokenAccount = get_spl_account(&svm, &ata).unwrap();
    assert_eq!(acct.amount, 60);
    let m: Mint = get_spl_account(&svm, &mint).unwrap();
    assert_eq!(m.supply, 60);

    // Make sure this really ran on Token-2022, not the legacy Token program
    let mint_account = svm.get_account(&mint).unwrap();
    assert_eq!(
        mint_account.owner.to_string(),
        "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
    );
}
