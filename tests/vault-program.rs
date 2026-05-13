use borsh::BorshDeserialize;
use litesvm::LiteSVM;
use sha2::{Digest, Sha256};
use solana_sdk::{
    instruction::Instruction,
    message::AccountMeta,
    pubkey::Pubkey,
    signature::{read_keypair_file, Keypair, Signer},
    transaction::Transaction,
};
use solana_system_interface::program::ID;

// Helper function to calculate instruction discriminator
// This is how Anchor generates discriminators for instructions
fn get_discriminator(instruction_name: &str) -> [u8; 8] {
    let mut hasher = Sha256::new();
    hasher.update(format!("global:{}", instruction_name));
    let result = hasher.finalize();
    let mut discriminator = [0u8; 8];
    discriminator.copy_from_slice(&result[..8]);
    discriminator
}

#[derive(Debug, BorshDeserialize)]
struct UserVault {
    pub vault_bump: u8,
    pub user_vault_bump: u8,
}

fn setup_svm() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();

    let program_keypair = read_keypair_file("target/deploy/vault_program-keypair.json")
        .expect("Failed to read program keypair");
    let program_id = program_keypair.pubkey();
    let program_bytes = include_bytes!("../target/deploy/vault_program.so");

    svm.add_program(program_id, program_bytes)
        .expect("Failed to add program");

    (svm, program_keypair)
}

fn get_user_vault(program_id: &Pubkey, user: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"user_vault", user.as_ref()], program_id)
}

fn get_vault(program_id: &Pubkey, user_vault: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"vault", user_vault.as_ref()], program_id)
}

#[test]
fn initialize_vault() {
    // Create the test environment
    let (mut svm, program_keypair) = setup_svm();

    // Create a test account
    let user = Keypair::new();

    // Fund the account with SOL
    svm.airdrop(&user.pubkey(), 1_000_000_000).unwrap();

    let discriminator = get_discriminator("initialize_vault");
    let mut instruction_data = Vec::new();
    instruction_data.extend_from_slice(&discriminator);

    let (user_vault_pda, user_vault_bump) = get_user_vault(&program_keypair.pubkey(), &user.pubkey());
    let (vault_pda, vault_bump) = get_vault(&program_keypair.pubkey(), &user_vault_pda);

    let initialize_vault_ix = Instruction {
        program_id: program_keypair.pubkey(),
        accounts: vec![
            AccountMeta::new(user_vault_pda, false),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(ID, false),
        ],
        data: instruction_data,
    };

    let create_vault_tx = Transaction::new_signed_with_payer(
        &[initialize_vault_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let tx_result = svm.send_transaction(create_vault_tx);
    assert!(tx_result.is_ok(), "Create transaction failed: {:?}", tx_result.err());

    let account = svm.get_account(&user_vault_pda)
    .expect("Failed to get user vault account");

    let user_vault = UserVault::deserialize(&mut &account.data[8..])
    .expect("Failed to deserialize user vault");

    assert_eq!(user_vault.vault_bump, vault_bump, "Vault bump mismatch");
    assert_eq!(user_vault.user_vault_bump, user_vault_bump, "User vault bump mismatch");

}
