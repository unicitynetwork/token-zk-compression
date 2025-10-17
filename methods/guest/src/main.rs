//! Token Verification Guest Program for RISC Zero zkVM
//!
//! It reads a token from stdin, verifies it, and commits public outputs:
//! - Token ID
//! - Mint transaction hash
//! - Last transaction output state hash
//! - Number of transactions
//!
//! The program aborts on any validation error.

#![no_main]

use risc0_zkvm::guest::env;
use serde::{Deserialize, Serialize};
use unicity_sdk::types::bft::RootTrustBase;
use unicity_sdk::types::token::Token;
use unicity_sdk::types::transaction::MintTransactionData;

/// Public outputs from token verification
#[derive(Serialize, Deserialize)]
struct TokenOutputs {
    token_id: Vec<u8>,
    token_type: Vec<u8>,
    state_hash: Vec<u8>,
    transaction_count: u32,
}

const DEFAULT_TRUST_BASE: &str = r#"{
    "version": 1,
    "networkId": 3,
    "epoch": 1,
    "epochStartRound": 1,
    "rootNodes": [
        {
            "nodeId": "16Uiu2HAkyQRiA7pMgzgLj9GgaBJEJa8zmx9dzqUDa6WxQPJ82ghU",
            "sigKey": "0x039afb2acb65f5fbc272d8907f763d0a5d189aadc9b97afdcc5897ea4dd112e68b",
            "stake": 1
        }
    ],
    "quorumThreshold": 1,
    "stateHash": "",
    "changeRecordHash": "",
    "previousEntryHash": "",
    "signatures": {
        "16Uiu2HAkyQRiA7pMgzgLj9GgaBJEJa8zmx9dzqUDa6WxQPJ82ghU": "0xf157c9fdd8a378e3ca70d354ccc4475ab2cd8de360127bc46b0aeab4b453a80f07fd9136a5843b60a8babaff23e20acc8879861f7651440a5e2829f7541b31f100"
    }
}"#;


risc0_zkvm::guest::entry!(main);

fn main() {
    // Read token JSON from host
    let token_json: String = env::read();

    let token: Token<MintTransactionData> = serde_json::from_str(&token_json)
        .expect("Failed to parse token JSON");

    let trust_base = RootTrustBase::from_json(&DEFAULT_TRUST_BASE.to_string())
        .expect("Failed to parse trust base JSON");

    token.verify_with_trust_base(&trust_base)
        .expect("Failed token verification");

    // Extract and commit public outputs
    let token_id = token.id().expect("Failed to get token ID");
    let token_type = token.genesis.data.token_type.as_bytes();
    let state_hash = token.state.hash().expect("Failed to get state hash");
    // Count genesis (mint) + transfer transactions
    let transaction_count = 1 + token.transactions.len() as u32;

    // Create output struct and commit as single value
    let outputs = TokenOutputs {
        token_id: token_id.as_bytes().to_vec(),
        token_type: token_type.to_vec(),
        state_hash: state_hash.imprint(),
        transaction_count,
    };

    env::commit(&outputs);
}