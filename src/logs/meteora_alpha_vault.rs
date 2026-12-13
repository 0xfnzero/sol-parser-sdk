//! Official Meteora Alpha Vault IDL `EscrowDeposit` (alpha-vault-sdk 0.4.1).
//! Source: <https://github.com/MeteoraAg/alpha-vault-sdk/blob/6c45429ffce81529b50530e5c9337039345b2118/idls/alpha_vault.json>
use crate::core::events::{DexEvent, EventMetadata, MeteoraAlphaVaultEscrowDepositEvent};
use solana_sdk::pubkey::Pubkey;

pub const ESCROW_DEPOSIT: u64 = u64::from_le_bytes([43, 90, 49, 176, 134, 148, 50, 32]);

/// Decode the event body, excluding the Anchor discriminator.
pub fn parse(data: &[u8], metadata: EventMetadata) -> Option<DexEvent> {
    let data = data.get(..112)?;
    Some(DexEvent::MeteoraAlphaVaultEscrowDeposit(MeteoraAlphaVaultEscrowDepositEvent {
        metadata,
        vault: Pubkey::new_from_array(data[0..32].try_into().ok()?),
        escrow: Pubkey::new_from_array(data[32..64].try_into().ok()?),
        owner: Pubkey::new_from_array(data[64..96].try_into().ok()?),
        amount: u64::from_le_bytes(data[96..104].try_into().ok()?),
        vault_total_deposit: u64::from_le_bytes(data[104..112].try_into().ok()?),
    }))
}

/// Decode an Anchor event CPI discriminator and body. Ordinary deposit budgets
/// and unrelated CPI payloads must never become executed deposit events.
pub fn parse_cpi(
    discriminator: &[u8; 16],
    data: &[u8],
    metadata: EventMetadata,
) -> Option<DexEvent> {
    if discriminator[..8] != [228, 69, 165, 46, 81, 203, 154, 29]
        || discriminator[8..] != ESCROW_DEPOSIT.to_le_bytes()
    {
        return None;
    }
    parse(data, metadata)
}
