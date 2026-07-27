use {
    anchor_lang::{
        prelude::{AccountDeserialize, Clock, Pubkey},
        solana_program::{instruction::Instruction, system_program},
        InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    safe_oracle_price_validation::{MarketConfig, OracleInput, MARKET_CONFIG_SEED},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn setup() -> (LiteSVM, Keypair, Pubkey) {
    let program_id = safe_oracle_price_validation::id();
    let admin = Keypair::new();
    let mut svm = LiteSVM::new();
    let program_bytes = include_bytes!("../../../target/deploy/safe_oracle_price_validation.so");

    svm.add_program(program_id, program_bytes).unwrap();
    svm.airdrop(&admin.pubkey(), 1_000_000_000).unwrap();
    svm.set_sysvar(&Clock {
        unix_timestamp: 1_000,
        ..Clock::default()
    });

    (svm, admin, program_id)
}

fn market_config_pda(program_id: &Pubkey, admin: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[MARKET_CONFIG_SEED, admin.as_ref()], program_id).0
}

fn send_ix(svm: &mut LiteSVM, payer: &Keypair, signers: &[&Keypair], ix: Instruction) -> bool {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let mut tx_signers = vec![payer];
    tx_signers.extend_from_slice(signers);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &tx_signers).unwrap();

    svm.send_transaction(tx).is_ok()
}

fn send_ix_expect_err(
    svm: &mut LiteSVM,
    payer: &Keypair,
    signers: &[&Keypair],
    ix: Instruction,
    expected_log: &str,
) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let mut tx_signers = vec![payer];
    tx_signers.extend_from_slice(signers);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &tx_signers).unwrap();
    let err = svm.send_transaction(tx).unwrap_err();

    assert!(
        err.meta.logs.iter().any(|log| log.contains(expected_log)),
        "expected log containing `{expected_log}`, got logs:\n{}",
        err.meta.logs.join("\n")
    );
}

fn initialize_ix(program_id: Pubkey, market_config: Pubkey, admin: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &safe_oracle_price_validation::instruction::InitializeMarketConfig {
            max_confidence_bps: 200,
            max_oracle_age_seconds: 60,
            max_trade_size: 1_000,
        }
        .data(),
        safe_oracle_price_validation::accounts::InitializeMarketConfig {
            market_config,
            admin,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn validate_ix(
    program_id: Pubkey,
    market_config: Pubkey,
    oracle_input: OracleInput,
) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &safe_oracle_price_validation::instruction::ValidateOraclePrice { oracle_input }.data(),
        safe_oracle_price_validation::accounts::ValidateOraclePrice { market_config }
            .to_account_metas(None),
    )
}

fn update_ix(program_id: Pubkey, market_config: Pubkey, admin: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &safe_oracle_price_validation::instruction::UpdateMarketConfig {
            max_confidence_bps: 500,
            max_oracle_age_seconds: 120,
            max_trade_size: 2_000,
        }
        .data(),
        safe_oracle_price_validation::accounts::UpdateMarketConfig {
            market_config,
            admin,
        }
        .to_account_metas(None),
    )
}

fn read_market_config(svm: &LiteSVM, market_config: &Pubkey) -> MarketConfig {
    let account = svm.get_account(market_config).unwrap();
    MarketConfig::try_deserialize(&mut account.data.as_slice()).unwrap()
}

#[test]
fn initializes_market_config_pda() {
    let (mut svm, admin, program_id) = setup();
    let market_config = market_config_pda(&program_id, &admin.pubkey());

    assert!(send_ix(
        &mut svm,
        &admin,
        &[],
        initialize_ix(program_id, market_config, admin.pubkey()),
    ));

    let stored = read_market_config(&svm, &market_config);
    assert_eq!(stored.admin, admin.pubkey());
    assert_eq!(stored.max_confidence_bps, 200);
    assert_eq!(stored.max_oracle_age_seconds, 60);
    assert_eq!(stored.max_trade_size, 1_000);
}

#[test]
fn validates_safe_oracle_price() {
    let (mut svm, admin, program_id) = setup();
    let market_config = market_config_pda(&program_id, &admin.pubkey());
    assert!(send_ix(
        &mut svm,
        &admin,
        &[],
        initialize_ix(program_id, market_config, admin.pubkey()),
    ));

    let oracle_input = OracleInput {
        price: 100_000,
        confidence_interval: 1_000,
        timestamp: 970,
        trade_size: 500,
    };

    assert!(send_ix(
        &mut svm,
        &admin,
        &[],
        validate_ix(program_id, market_config, oracle_input),
    ));
}

#[test]
fn rejects_unsafe_oracle_inputs() {
    let (mut svm, admin, program_id) = setup();
    let market_config = market_config_pda(&program_id, &admin.pubkey());
    assert!(send_ix(
        &mut svm,
        &admin,
        &[],
        initialize_ix(program_id, market_config, admin.pubkey()),
    ));

    send_ix_expect_err(
        &mut svm,
        &admin,
        &[],
        validate_ix(
            program_id,
            market_config,
            OracleInput {
                price: 0,
                confidence_interval: 1_000,
                timestamp: 970,
                trade_size: 500,
            },
        ),
        "InvalidPrice",
    );

    send_ix_expect_err(
        &mut svm,
        &admin,
        &[],
        validate_ix(
            program_id,
            market_config,
            OracleInput {
                price: 100_000,
                confidence_interval: 2_001,
                timestamp: 970,
                trade_size: 500,
            },
        ),
        "ConfidenceTooHigh",
    );

    send_ix_expect_err(
        &mut svm,
        &admin,
        &[],
        validate_ix(
            program_id,
            market_config,
            OracleInput {
                price: 100_000,
                confidence_interval: 1_000,
                timestamp: 939,
                trade_size: 500,
            },
        ),
        "StaleOraclePrice",
    );

    send_ix_expect_err(
        &mut svm,
        &admin,
        &[],
        validate_ix(
            program_id,
            market_config,
            OracleInput {
                price: 100_000,
                confidence_interval: 1_000,
                timestamp: 1_001,
                trade_size: 500,
            },
        ),
        "OracleTimestampInFuture",
    );

    send_ix_expect_err(
        &mut svm,
        &admin,
        &[],
        validate_ix(
            program_id,
            market_config,
            OracleInput {
                price: 100_000,
                confidence_interval: 1_000,
                timestamp: 970,
                trade_size: 1_001,
            },
        ),
        "TradeSizeTooLarge",
    );
}

#[test]
fn only_admin_can_update_market_config() {
    let (mut svm, admin, program_id) = setup();
    let attacker = Keypair::new();
    svm.airdrop(&attacker.pubkey(), 1_000_000_000).unwrap();

    let market_config = market_config_pda(&program_id, &admin.pubkey());
    assert!(send_ix(
        &mut svm,
        &admin,
        &[],
        initialize_ix(program_id, market_config, admin.pubkey()),
    ));

    send_ix_expect_err(
        &mut svm,
        &attacker,
        &[],
        update_ix(program_id, market_config, attacker.pubkey()),
        "UnauthorizedAdmin",
    );

    assert!(send_ix(
        &mut svm,
        &admin,
        &[],
        update_ix(program_id, market_config, admin.pubkey()),
    ));

    let stored = read_market_config(&svm, &market_config);
    assert_eq!(stored.max_confidence_bps, 500);
    assert_eq!(stored.max_oracle_age_seconds, 120);
    assert_eq!(stored.max_trade_size, 2_000);
}
