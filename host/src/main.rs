// Token verification host program for RISC Zero zkVM
// Reads a token JSON file and verifies it in zero-knowledge
use methods::{GUEST_NDP_ELF, GUEST_NDP_ID};
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts};
use std::time::Instant;
use std::fs;
use std::env;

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
    let opts = ProverOpts::fast().with_hashfn("poseidon2".to_string());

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

    // Decode public outputs from journal (all as hex strings)
    println!("\nPublic Outputs:");

    let token_id: String = receipt.journal.decode().unwrap();
    println!("  Token ID: {}", token_id);

    let mint_tx_hash_hex: String = receipt.journal.decode().unwrap();
    println!("  Mint TX hash: {}", mint_tx_hash_hex);

    let last_state_hash_hex: String = receipt.journal.decode().unwrap();
    println!("  Last state hash: {}", last_state_hash_hex);

    let num_txs: u32 = receipt.journal.decode().unwrap();
    println!("  Number of transactions: {}", num_txs);

    // Verify the receipt
    println!("\nVerifying receipt...");
    receipt.verify(GUEST_NDP_ID).unwrap_or_else(|e| {
        eprintln!("Receipt verification failed: {}", e);
        std::process::exit(1);
    });

    println!("✅ Token verification complete and receipt verified!");
}
