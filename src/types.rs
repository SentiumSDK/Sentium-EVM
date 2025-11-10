//! Common types for Sentium EVM

use serde::{Deserialize, Serialize};
use ethers::types::{Address, H256, U256};

/// EVM execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub return_data: Vec<u8>,
    pub gas_used: u64,
    pub logs: Vec<Log>,
    pub error: Option<String>,
}

/// EVM log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Log {
    pub address: Address,
    pub topics: Vec<H256>,
    pub data: Vec<u8>,
}

/// Contract deployment info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub address: Address,
    pub bytecode: Vec<u8>,
    pub abi: Option<String>,
}

/// Transaction for EVM execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: Address,
    pub to: Option<Address>,
    pub value: U256,
    pub data: Vec<u8>,
    pub gas_limit: u64,
    pub gas_price: U256,
    pub nonce: u64,
}

/// Quantum signature data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumSignature {
    pub algorithm: QuantumAlgorithm,
    pub signature: Vec<u8>,
    pub public_key: Vec<u8>,
}

/// Quantum cryptography algorithms
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuantumAlgorithm {
    Dilithium5,
    Kyber1024,
    SHA3_512,
}

/// Gas costs for quantum operations
pub mod gas_costs {
    pub const QSIGN: u64 = 5000;      // Dilithium5 signature
    pub const QVERIFY: u64 = 3000;    // Verify quantum signature
    pub const QENCRYPT: u64 = 2000;   // Kyber1024 encryption
    pub const QDECRYPT: u64 = 2000;   // Kyber1024 decryption
    pub const QHASH: u64 = 100;       // SHA3-512 hashing
}
