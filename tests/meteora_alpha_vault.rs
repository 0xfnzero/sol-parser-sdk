//! Synthetic wire regression based on the official Alpha Vault 0.4.1 IDL.
//! Synthetic emitted amounts test decoding; these are not captured mainnet transactions.
use base64::{engine::general_purpose::STANDARD, Engine};
use sol_parser_sdk::{
    grpc::{EventType, EventTypeFilter, Protocol, TransactionFilter},
    DexEvent,
};
use solana_sdk::pubkey::Pubkey;
use yellowstone_grpc_proto::prelude::*;

const PROGRAM: &str = "vaU6kP7iNEGkbmPkLmZfGwiGxd4Mob24QQCie5R9kd2";
fn transaction(logs: bool, cpi: bool, totals: &[u64]) -> SubscribeUpdateTransaction {
    let mut keys = vec![
        vec![1; 32],
        PROGRAM.parse::<Pubkey>().unwrap().to_bytes().to_vec(),
        vec![0; 32],
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
            .parse::<Pubkey>()
            .unwrap()
            .to_bytes()
            .to_vec(),
    ];
    keys.extend([[2; 32].to_vec(), [3; 32].to_vec()]);
    // SOL transfer followed by SyncNative, then deposit(max_amount=999).
    let mut transfer = 2u32.to_le_bytes().to_vec();
    transfer.extend(999u64.to_le_bytes());
    let mut deposit = vec![242, 35, 198, 137, 82, 225, 242, 182];
    deposit.extend(999u64.to_le_bytes());
    let mut instructions = vec![
        CompiledInstruction { program_id_index: 2, accounts: vec![0, 4], data: transfer },
        CompiledInstruction { program_id_index: 3, accounts: vec![4], data: vec![17] },
    ];
    let mut meta = TransactionStatusMeta::default();
    for total in totals {
        let index = instructions.len() as u32;
        instructions.push(CompiledInstruction {
            program_id_index: 1,
            accounts: vec![4, 5, 4, 4, 5, 5, 3, 0, 5, 1],
            data: deposit.clone(),
        });
        let mut data = vec![43, 90, 49, 176, 134, 148, 50, 32];
        data.extend([2; 32]); // vault
        data.extend([3; 32]); // escrow
        data.extend([1; 32]); // owner
        data.extend(100u64.to_le_bytes()); // actual amount, NOT max_amount
        data.extend(total.to_le_bytes());
        if logs {
            meta.log_messages.extend([
                format!("Program {PROGRAM} invoke [1]"),
                format!("Program data: {}", STANDARD.encode(&data)),
                format!("Program {PROGRAM} success"),
            ]);
        }
        if cpi {
            let mut payload = vec![228, 69, 165, 46, 81, 203, 154, 29];
            payload.extend(data);
            meta.inner_instructions.push(InnerInstructions {
                index,
                instructions: vec![InnerInstruction {
                    program_id_index: 1,
                    accounts: vec![5],
                    data: payload,
                    stack_height: Some(2),
                }],
            });
        }
    }
    SubscribeUpdateTransaction {
        slot: 42,
        transaction: Some(SubscribeUpdateTransactionInfo {
            signature: vec![7; 64],
            index: 3,
            transaction: Some(Transaction {
                signatures: vec![vec![7; 64]],
                message: Some(Message { account_keys: keys, instructions, ..Default::default() }),
            }),
            meta: Some(meta),
            ..Default::default()
        }),
    }
}
fn parse(tx: &SubscribeUpdateTransaction, filter: Option<&EventTypeFilter>) -> Vec<DexEvent> {
    let parallel = sol_parser_sdk::grpc::parse_subscribe_update_transaction(tx, 123, None, filter);
    let sequential =
        sol_parser_sdk::grpc::parse_subscribe_update_transaction_low_latency(tx, 123, None, filter);
    assert_eq!(
        serde_json::to_value(&parallel).unwrap(),
        serde_json::to_value(&sequential).unwrap()
    );
    parallel
}
#[test]
fn escrow_deposit_counts_execution_not_wrap_or_budget() {
    let filter = EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultEscrowDeposit]);
    assert_eq!(
        TransactionFilter::for_protocols(&[Protocol::MeteoraAlphaVault]).account_include,
        vec![PROGRAM]
    );
    for (logs, cpi) in [(true, false), (false, true), (true, true)] {
        let tx = transaction(logs, cpi, &[100, 200]);
        let events = parse(&tx, Some(&filter));
        assert_eq!(events.len(), 2, "logs={logs}, cpi={cpi}");
        for (event, total) in events.iter().zip([100, 200]) {
            let DexEvent::MeteoraAlphaVaultEscrowDeposit(e) = event else { panic!("deposit") };
            assert_eq!(e.amount, 100);
            assert_eq!(e.vault_total_deposit, total);
            assert_eq!(e.owner.to_bytes(), [1; 32]);
            assert_eq!(e.vault.to_bytes(), [2; 32]);
            assert_eq!(e.escrow.to_bytes(), [3; 32]);
            assert_eq!(
                (e.metadata.slot, e.metadata.tx_index, e.metadata.grpc_recv_us),
                (42, 3, 123)
            );
        }
        assert_eq!(parse(&tx, None).len(), 2);
        assert!(parse(&tx, Some(&EventTypeFilter::include_only(vec![EventType::PumpFunTrade])))
            .is_empty());
        let mut failed = tx;
        failed.transaction.as_mut().unwrap().meta.as_mut().unwrap().err =
            Some(TransactionError { err: vec![1] });
        assert!(parse(&failed, Some(&filter)).is_empty());
    }
    assert!(parse(&transaction(false, false, &[100]), None).is_empty());
    assert!(parse(&transaction(false, false, &[]), None).is_empty());
}
#[test]
fn reject_wrong_program_truncated_event_and_bad_cpi_prefix() {
    let mut tx = transaction(false, true, &[100]);
    let info = tx.transaction.as_mut().unwrap();
    info.transaction.as_mut().unwrap().message.as_mut().unwrap().account_keys[1] = vec![9; 32];
    assert!(parse(&tx, None).is_empty());
    for truncated in [true, false] {
        let mut tx = transaction(false, true, &[100]);
        let data = &mut tx.transaction.as_mut().unwrap().meta.as_mut().unwrap().inner_instructions
            [0]
        .instructions[0]
            .data;
        if truncated {
            data.pop();
        } else {
            data[0] ^= 1;
        }
        assert!(parse(&tx, None).is_empty());
    }
    let mut tx = transaction(true, false, &[100]);
    tx.transaction
        .as_mut()
        .unwrap()
        .meta
        .as_mut()
        .unwrap()
        .log_messages
        .iter_mut()
        .for_each(|s| *s = s.replace(PROGRAM, "11111111111111111111111111111111"));
    assert!(parse(&tx, None).is_empty());
}

#[test]
fn repeated_payloads_and_partial_logs_preserve_deposits() {
    // Withdraw/redeposit can bring the vault total back to an earlier value.
    for (logs, cpi) in [(true, false), (false, true), (true, true)] {
        assert_eq!(parse(&transaction(logs, cpi, &[100, 100]), None).len(), 2);
    }
    let mut tx = transaction(true, true, &[100, 200]);
    tx.transaction.as_mut().unwrap().meta.as_mut().unwrap().log_messages.truncate(3);
    assert_eq!(parse(&tx, None).len(), 2);
}

#[test]
fn discriminator_lookup_matches_log_decoder() {
    use sol_parser_sdk::{
        core::events::EventMetadata,
        logs::{discriminator_lut, meteora_alpha_vault},
    };
    let mut body = vec![0; 112];
    body[96..104].copy_from_slice(&u64::MAX.to_le_bytes());
    let e = discriminator_lut::parse_with_discriminator(
        meteora_alpha_vault::ESCROW_DEPOSIT,
        &body,
        EventMetadata::default(),
    )
    .unwrap();
    let DexEvent::MeteoraAlphaVaultEscrowDeposit(e) = e else { panic!("deposit") };
    assert_eq!(e.amount, u64::MAX);
    assert_eq!(
        discriminator_lut::discriminator_to_protocol(meteora_alpha_vault::ESCROW_DEPOSIT),
        Some(discriminator_lut::Protocol::MeteoraAlphaVault)
    );
}
