// Token verification host program for RISC Zero zkVM
// Reads a token JSON file and verifies it in zero-knowledge
use methods::{GUEST_NDP_ELF, GUEST_NDP_ID};
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts};
use serde::{Deserialize, Serialize};
use std::time::Instant;
use std::fs;
use std::env;

/// Public outputs from token verification
#[derive(Serialize, Deserialize)]
struct TokenOutputs {
    token_id: Vec<u8>,
    token_type: Vec<u8>,
    state_hash: Vec<u8>,
    transaction_count: u32,
}

fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::filter::EnvFilter::from_default_env())
        .init();

    // Get token file path from CLI arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <token.json>", args[0]);
        eprintln!("Example: {} rust-state-transition-sdk/minted_token.json", args[0]);
        std::process::exit(1);
    }

    let token_path = &args[1];

    // Read token JSON file
    println!("Reading token from: {}", token_path);
    let token_json = fs::read_to_string(token_path)
        .unwrap_or_else(|e| {
            eprintln!("Error reading token file {}: {}", token_path, e);
            std::process::exit(1);
        });

    // Build executor environment with token JSON as input
    println!("Building executor environment...");
    let env = ExecutorEnv::builder()
        .write(&token_json)
        .unwrap()
        .build()
        .unwrap();

    // Get the prover
    let prover = default_prover();

    println!("Starting proof generation...");
    let start = Instant::now();

    // Use fast prover with poseidon2 hash function
    // ReceiptKind::Groth16
    // let opts = ProverOpts::fast().with_hashfn("poseidon2".to_string());
    // fast() / succinct() / composite() / groth16() - needs docker; not supported on ARM
    let opts = ProverOpts::fast();


    // Generate proof
    let prove_info = prover
        .prove_with_opts(env, GUEST_NDP_ELF, &opts)
        .unwrap_or_else(|e| {
            eprintln!("Proof generation failed: {}", e);
            std::process::exit(1);
        });

    let receipt = prove_info.receipt;

    println!(
        "\n{} generated proof in {:?}",
        prover.get_name(),
        start.elapsed()
    );
    println!("Receipt details:");
    println!("  Seal size: {} bytes", receipt.seal_size());
    println!("  Receipt inner: {:?}", receipt.inner);

    // Decode public outputs from journal
    println!("\nPublic Outputs:");

    let outputs: TokenOutputs = receipt.journal.decode().unwrap();
    println!("  Token ID: {}", hex::encode(&outputs.token_id));
    println!("  Token type: {} ({})", hex::encode(&outputs.token_type),
             String::from_utf8_lossy(&outputs.token_type));
    println!("  Last state hash: {}", hex::encode(&outputs.state_hash));
    println!("  Number of transactions: {}", outputs.transaction_count);

    // Verify the receipt
    println!("\nVerifying receipt...");
    receipt.verify(GUEST_NDP_ID).unwrap_or_else(|e| {
        eprintln!("Receipt verification failed: {}", e);
        std::process::exit(1);
    });

    println!("Token verification complete and receipt verified!");
}
