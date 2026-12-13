//! Subscribe to executed presale deposits (not SOL wrapping or deposit budgets).
//! GRPC_ENDPOINT=... GRPC_AUTH_TOKEN=... cargo run --release --example meteora_alpha_vault_deposits
use sol_parser_sdk::{
    grpc::{
        ClientConfig, EventType, EventTypeFilter, Protocol, TransactionFilter, YellowstoneGrpc,
    },
    DexEvent,
};
#[path = "support/grpc_config.rs"]
mod grpc_config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let grpc = YellowstoneGrpc::new_with_config(
        grpc_config::endpoint()?,
        grpc_config::auth_token(),
        ClientConfig::default(),
    )?;
    let queue = grpc
        .subscribe_dex_events(
            vec![TransactionFilter::for_protocols(&[Protocol::MeteoraAlphaVault])],
            vec![],
            Some(EventTypeFilter::include_only(vec![EventType::MeteoraAlphaVaultEscrowDeposit])),
        )
        .await?;
    loop {
        if let Some(DexEvent::MeteoraAlphaVaultEscrowDeposit(e)) = queue.pop() {
            // Raw deposit-token units. Resolve the vault's token mint/decimals outside
            // the parsing hot path before formatting a SOL or other token value.
            println!(
                "signature={} vault={} escrow={} owner={} amount={} vault_total_deposit={}",
                e.metadata.signature, e.vault, e.escrow, e.owner, e.amount, e.vault_total_deposit
            );
        } else {
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
    }
}
