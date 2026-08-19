use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
use anchor_spl::{associated_token, token};
use litesvm::LiteSVM;
use solana_sdk::{
    clock::Clock,
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
};
use std::path::PathBuf;

const SOL: u64 = 1_000_000_000;

fn program_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target")
        .join("deploy")
        .join(format!("{name}.so"))
}

fn send_one(svm: &mut LiteSVM, instruction: Instruction, payer: &Keypair) {
    let transaction = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&payer.pubkey()),
        &[payer],
        svm.latest_blockhash(),
    );
    svm.send_transaction(transaction).unwrap();
}

fn initialize_oracle(svm: &mut LiteSVM, authority: &Keypair, price_cents: u64) -> Pubkey {
    let (oracle_state, _) =
        Pubkey::find_program_address(&[launchpad_oracle::ORACLE_SEED], &launchpad_oracle::ID);

    let instruction = Instruction {
        program_id: launchpad_oracle::ID,
        accounts: launchpad_oracle::accounts::Initialize {
            oracle_state,
            authority: authority.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: launchpad_oracle::instruction::Initialize { price_cents }.data(),
    };
    send_one(svm, instruction, authority);

    oracle_state
}

#[test]
fn oracle_rejects_another_authority() {
    let mut svm = LiteSVM::new();
    svm.add_program_from_file(launchpad_oracle::ID, program_file("launchpad_oracle"))
        .unwrap();

    let authority = Keypair::new();
    let attacker = Keypair::new();
    svm.airdrop(&authority.pubkey(), 5 * SOL).unwrap();
    svm.airdrop(&attacker.pubkey(), SOL).unwrap();

    let oracle_state = initialize_oracle(&mut svm, &authority, 15_000);
    let instruction = Instruction {
        program_id: launchpad_oracle::ID,
        accounts: launchpad_oracle::accounts::UpdatePrice {
            oracle_state,
            authority: attacker.pubkey(),
        }
        .to_account_metas(None),
        data: launchpad_oracle::instruction::UpdatePrice {
            price_cents: 20_000,
        }
        .data(),
    };
    let transaction = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&attacker.pubkey()),
        &[&attacker],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(transaction).is_err());

    let account = svm.get_account(&oracle_state).unwrap();
    let state =
        launchpad_oracle::OracleState::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(state.price_cents, 15_000);
    assert_eq!(state.authority, authority.pubkey());
}

#[test]
fn minter_creates_token_and_rejects_stale_price() {
    let mut svm = LiteSVM::new().with_spl_programs();
    svm.add_program_from_file(launchpad_oracle::ID, program_file("launchpad_oracle"))
        .unwrap();
    svm.add_program_from_file(launchpad_minter::ID, program_file("launchpad_minter"))
        .unwrap();

    let payer = Keypair::new();
    let treasury = Keypair::new();
    svm.airdrop(&payer.pubkey(), 20 * SOL).unwrap();
    svm.airdrop(&treasury.pubkey(), 1).unwrap();

    let oracle_state = initialize_oracle(&mut svm, &payer, 15_000);
    let (config, _) =
        Pubkey::find_program_address(&[launchpad_minter::CONFIG_SEED], &launchpad_minter::ID);
    let initialize_minter = Instruction {
        program_id: launchpad_minter::ID,
        accounts: launchpad_minter::accounts::Initialize {
            config,
            oracle_state,
            admin: payer.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: launchpad_minter::instruction::Initialize {
            treasury: treasury.pubkey(),
            launch_fee_cents: 500,
            max_price_age: 300,
        }
        .data(),
    };
    send_one(&mut svm, initialize_minter, &payer);

    let mint = Keypair::new();
    let (mint_authority, _) = Pubkey::find_program_address(
        &[launchpad_minter::MINT_AUTHORITY_SEED],
        &launchpad_minter::ID,
    );
    let user_token_account =
        associated_token::get_associated_token_address(&payer.pubkey(), &mint.pubkey());
    let create_token = Instruction {
        program_id: launchpad_minter::ID,
        accounts: launchpad_minter::accounts::CreateToken {
            config,
            oracle_state,
            mint_authority,
            mint: mint.pubkey(),
            user_token_account,
            treasury: treasury.pubkey(),
            payer: payer.pubkey(),
            token_program: token::ID,
            associated_token_program: associated_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: launchpad_minter::instruction::CreateToken {
            decimals: 6,
            supply: 1_000,
        }
        .data(),
    };
    let treasury_before = svm.get_balance(&treasury.pubkey()).unwrap();
    let transaction = Transaction::new_signed_with_payer(
        &[create_token],
        Some(&payer.pubkey()),
        &[&payer, &mint],
        svm.latest_blockhash(),
    );
    svm.send_transaction(transaction).unwrap();

    let token_account = svm.get_account(&user_token_account).unwrap();
    let token_state =
        token::TokenAccount::try_deserialize(&mut token_account.data.as_slice()).unwrap();
    assert_eq!(token_state.amount, 1_000_000_000);
    assert_eq!(token_state.mint, mint.pubkey());

    let expected_fee = launchpad_minter::calculate_fee_lamports(500, 15_000).unwrap();
    assert_eq!(
        svm.get_balance(&treasury.pubkey()).unwrap(),
        treasury_before + expected_fee
    );

    let mut clock = svm.get_sysvar::<Clock>();
    clock.unix_timestamp += 301;
    svm.set_sysvar(&clock);

    let stale_mint = Keypair::new();
    let stale_ata =
        associated_token::get_associated_token_address(&payer.pubkey(), &stale_mint.pubkey());
    let stale_instruction = Instruction {
        program_id: launchpad_minter::ID,
        accounts: launchpad_minter::accounts::CreateToken {
            config,
            oracle_state,
            mint_authority,
            mint: stale_mint.pubkey(),
            user_token_account: stale_ata,
            treasury: treasury.pubkey(),
            payer: payer.pubkey(),
            token_program: token::ID,
            associated_token_program: associated_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: launchpad_minter::instruction::CreateToken {
            decimals: 6,
            supply: 100,
        }
        .data(),
    };
    let stale_transaction = Transaction::new_signed_with_payer(
        &[stale_instruction],
        Some(&payer.pubkey()),
        &[&payer, &stale_mint],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(stale_transaction).is_err());
    assert!(svm.get_account(&stale_mint.pubkey()).is_none());
}

#[test]
fn fee_math_is_checked() {
    assert_eq!(
        launchpad_minter::calculate_fee_lamports(500, 15_000).unwrap(),
        33_333_333
    );
    assert!(launchpad_minter::calculate_fee_lamports(500, 0).is_err());
    assert!(launchpad_minter::calculate_fee_lamports(u64::MAX, 1).is_err());
}
