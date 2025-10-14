//! Token Verification Guest Program for RISC Zero zkVM
//!
//! This program verifies Unicity Protocol tokens in zero-knowledge.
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
    // logging setup basically
    // unicity_sdk::init();

    let token_json: String = env::read();  // fed by host

    let token: Token<MintTransactionData> = serde_json::from_str(&stdin_input)
        .map_err(|e| format!("Failed to parse token JSON: {}", e))?;

    let trust_base_json = DEFAULT_TRUST_BASE.to_string();

    let trust_base = RootTrustBase::from_json(&trust_base_json)
        .map_err(|e| format!("Failed to parse trust base JSON: {}", e))?;

    match token.verify_with_trust_base(&trust_base) {
        Ok(_) => {
            let token_id = token.id()?;
            let token_type = token.genesis.data.token_type.as_bytes();
            let transaction_count = token.transactions.len();
            let state_hash = token.state.hash()?;

            hex_commit(&token_id);
            hex_commit(&token_type);
            hex_commit(&transaction_count);
            hex_commit(&state_hash.imprint());

            Ok(())
        }
        Err(e) => {
            panic!("Failed token verification: {}", e);
        }
    }
}

/// Convert bytes to hex string
fn hex_commit(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use core::fmt::Write;
        write!(&mut s, "{:02x}", byte).unwrap();
    }
    env::commit(&s)
}