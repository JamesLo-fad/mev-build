// Main Dish - Final Execution
// Constructs and submits the sandwich bundle
//
// Reference: Bundle construction adapted from Flashbots documentation
// Creates the 3-transaction bundle: frontrun -> victim -> backrun
// Transaction encoding follows Sandooo.sol custom calldata format

use anyhow::Result;
use ethers::prelude::*;
use ethers::abi::Token;
use log::{info, debug};

use crate::common::constants::*;

/// Sandwich bundle
#[derive(Debug)]
pub struct SandwichBundle {
    pub frontrun_tx: Bytes,
    pub victim_tx: Bytes,
    pub backrun_tx: Bytes,
    pub target_block: U64,
    pub expected_profit: U256,
}

/// Swap instruction for Sandooo contract
/// Matches the calldata structure in Sandooo.sol (lines 82-105)
#[derive(Debug, Clone)]
pub struct SwapInstruction {
    pub zero_for_one: bool,      // Direction: token0 -> token1 (true) or token1 -> token0 (false)
    pub pair: Address,            // Uniswap V2 pair address
    pub token_in: Address,        // Input token address
    pub amount_in: U256,          // Input amount
    pub amount_out: U256,         // Expected output amount
}

impl SwapInstruction {
    /// Encode swap instruction to bytes (105 bytes total)
    ///
    /// Format (from Sandooo.sol):
    /// - Byte 0: zeroForOne (uint8)
    /// - Bytes 1-20: pair address
    /// - Bytes 21-40: tokenIn address
    /// - Bytes 41-72: amountIn (uint256)
    /// - Bytes 73-104: amountOut (uint256)
    pub fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(105);

        // Byte 0: zeroForOne
        encoded.push(if self.zero_for_one { 1 } else { 0 });

        // Bytes 1-20: pair address
        encoded.extend_from_slice(self.pair.as_bytes());

        // Bytes 21-40: tokenIn address
        encoded.extend_from_slice(self.token_in.as_bytes());

        // Bytes 41-72: amountIn (32 bytes)
        let mut amount_in_bytes = [0u8; 32];
        self.amount_in.to_big_endian(&mut amount_in_bytes);
        encoded.extend_from_slice(&amount_in_bytes);

        // Bytes 73-104: amountOut (32 bytes)
        let mut amount_out_bytes = [0u8; 32];
        self.amount_out.to_big_endian(&mut amount_out_bytes);
        encoded.extend_from_slice(&amount_out_bytes);

        encoded
    }
}

/// Encode Sandooo contract calldata
///
/// Format (from Sandooo.sol fallback function):
/// - Bytes 0-7: target block number (uint64)
/// - Bytes 8+: array of swap instructions (105 bytes each)
pub fn encode_sandooo_calldata(
    target_block: U64,
    swaps: Vec<SwapInstruction>,
) -> Bytes {
    let mut calldata = Vec::new();

    // Bytes 0-7: block number (uint64, big-endian, left-padded to 8 bytes)
    let block_u64 = target_block.as_u64();
    let block_bytes = block_u64.to_be_bytes();
    calldata.extend_from_slice(&block_bytes);

    // Bytes 8+: swap instructions
    for swap in swaps {
        calldata.extend_from_slice(&swap.encode());
    }

    Bytes::from(calldata)
}

/// Construct sandwich bundle
///
/// Creates the complete 3-transaction bundle:
/// 1. Frontrun: Buy tokens before victim
/// 2. Victim: Original transaction (included as-is)
/// 3. Backrun: Sell tokens after victim at higher price
pub fn construct_sandwich_bundle(
    victim_tx: &Transaction,
    frontrun_swap: SwapInstruction,
    backrun_swap: SwapInstruction,
    target_block: U64,
    bot_address: Address,
    expected_profit: U256,
) -> Result<SandwichBundle> {
    info!("🥪 Constructing sandwich bundle for block {}", target_block);

    // Encode frontrun transaction
    debug!("  Frontrun: {} -> {}", frontrun_swap.token_in, frontrun_swap.pair);
    let frontrun_calldata = encode_sandooo_calldata(
        target_block,
        vec![frontrun_swap],
    );

    // Create frontrun transaction
    let frontrun_tx = create_sandooo_transaction(
        bot_address,
        frontrun_calldata,
        U256::zero(), // No ETH value
    );

    // Victim transaction (as-is)
    let victim_tx_bytes = victim_tx.rlp();

    // Encode backrun transaction
    debug!("  Backrun: {} -> {}", backrun_swap.token_in, backrun_swap.pair);
    let backrun_calldata = encode_sandooo_calldata(
        target_block,
        vec![backrun_swap],
    );

    // Create backrun transaction
    let backrun_tx = create_sandooo_transaction(
        bot_address,
        backrun_calldata,
        U256::zero(), // No ETH value
    );

    info!("✓ Bundle constructed:");
    info!("  Expected profit: {}", wei_to_eth(expected_profit));

    Ok(SandwichBundle {
        frontrun_tx,
        victim_tx: victim_tx_bytes,
        backrun_tx,
        target_block,
        expected_profit,
    })
}

/// Create transaction to Sandooo contract
fn create_sandooo_transaction(
    to: Address,
    data: Bytes,
    value: U256,
) -> Bytes {
    // This would create a proper transaction
    // For now, return the calldata
    // In production, this would be signed with the wallet
    data
}

/// Submit sandwich bundle to Flashbots
pub async fn submit_sandwich_bundle(
    bundle: SandwichBundle,
    bundle_builder: &crate::common::execution::BundleBuilder,
) -> Result<Option<H256>> {
    info!("📤 Submitting sandwich bundle to Flashbots");

    let transactions = vec![
        bundle.frontrun_tx,
        bundle.victim_tx,
        bundle.backrun_tx,
    ];

    info!("Bundle details:");
    info!("  Target block: {}", bundle.target_block);
    info!("  Expected profit: {}", wei_to_eth(bundle.expected_profit));
    info!("  Transactions: {}", transactions.len());

    // Submit to Flashbots
    let result = bundle_builder
        .submit_bundle(transactions, bundle.target_block)
        .await?;

    if let Some(bundle_hash) = result {
        info!("✓ Bundle submitted: {:?}", bundle_hash);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_instruction_encoding() {
        let swap = SwapInstruction {
            zero_for_one: true,
            pair: Address::from_low_u64_be(1),
            token_in: Address::from_low_u64_be(2),
            amount_in: U256::from(1000),
            amount_out: U256::from(2000),
        };

        let encoded = swap.encode();
        assert_eq!(encoded.len(), 105);
        assert_eq!(encoded[0], 1); // zero_for_one = true
    }

    #[test]
    fn test_sandooo_calldata_encoding() {
        let swap = SwapInstruction {
            zero_for_one: false,
            pair: Address::from_low_u64_be(1),
            token_in: Address::from_low_u64_be(2),
            amount_in: U256::from(1000),
            amount_out: U256::from(2000),
        };

        let calldata = encode_sandooo_calldata(U64::from(12345), vec![swap]);

        // Should be 8 bytes (block number) + 105 bytes (swap) = 113 bytes
        assert_eq!(calldata.len(), 113);

        // First 8 bytes should be block number
        let block_bytes = &calldata[0..8];
        let block_num = u64::from_be_bytes([
            block_bytes[0], block_bytes[1], block_bytes[2], block_bytes[3],
            block_bytes[4], block_bytes[5], block_bytes[6], block_bytes[7],
        ]);
        assert_eq!(block_num, 12345);
    }
}
