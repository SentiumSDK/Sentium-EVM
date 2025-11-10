//! # Sentium EVM
//!
//! Quantum-resistant EVM compatibility layer for Sentium blockchain.
//!
//! ## Features
//!
//! - Full EVM bytecode interpretation
//! - Quantum-resistant opcodes (QSIGN, QVERIFY, QENCRYPT, QDECRYPT, QHASH)
//! - EVM precompiled contracts
//! - Ethereum bridge support
//! - Solidity compiler integration

pub mod interpreter;
pub mod precompiles;
pub mod opcodes;
pub mod bridge;
pub mod types;
pub mod error;

pub use interpreter::EVMInterpreter;
pub use precompiles::QuantumPrecompiles;
pub use opcodes::QuantumOpcodes;
pub use types::*;
pub use error::{EVMError, Result};

use revm::{Database, EVM as RevmEVM};
use std::sync::Arc;

/// Sentium EVM - Quantum-resistant Ethereum Virtual Machine
pub struct EVM<DB: Database> {
    /// Underlying REVM instance
    revm: RevmEVM<DB>,
    
    /// Quantum opcodes handler
    quantum_opcodes: Arc<QuantumOpcodes>,
    
    /// Quantum precompiles
    quantum_precompiles: Arc<QuantumPrecompiles>,
    
    /// Enable quantum features
    quantum_enabled: bool,
}

impl<DB: Database> EVM<DB> {
    /// Create a new EVM instance
    pub fn new(_db: DB) -> Self {
        Self {
            revm: RevmEVM::new(),
            quantum_opcodes: Arc::new(QuantumOpcodes::new()),
            quantum_precompiles: Arc::new(QuantumPrecompiles::new()),
            quantum_enabled: true,
        }
    }
    
    /// Enable quantum-resistant features
    pub fn with_quantum_opcodes(mut self) -> Self {
        self.quantum_enabled = true;
        self
    }
    
    /// Disable quantum features (standard EVM only)
    pub fn without_quantum_opcodes(mut self) -> Self {
        self.quantum_enabled = false;
        self
    }
    
    /// Get quantum opcodes handler
    pub fn quantum_opcodes(&self) -> &QuantumOpcodes {
        &self.quantum_opcodes
    }
    
    /// Get quantum precompiles
    pub fn quantum_precompiles(&self) -> &QuantumPrecompiles {
        &self.quantum_precompiles
    }
}

/// EVM builder for configuration
pub struct EVMBuilder<DB: Database> {
    db: DB,
    quantum_enabled: bool,
}

impl<DB: Database> EVMBuilder<DB> {
    pub fn new(db: DB) -> Self {
        Self {
            db,
            quantum_enabled: true,
        }
    }
    
    pub fn with_quantum(mut self, enabled: bool) -> Self {
        self.quantum_enabled = enabled;
        self
    }
    
    pub fn build(self) -> EVM<DB> {
        let mut evm = EVM::new(self.db);
        if !self.quantum_enabled {
            evm = evm.without_quantum_opcodes();
        }
        evm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use revm::InMemoryDB;
    
    #[test]
    fn test_evm_creation() {
        let db = InMemoryDB::default();
        let evm = EVM::new(db);
        assert!(evm.quantum_enabled);
    }
    
    #[test]
    fn test_evm_builder() {
        let db = InMemoryDB::default();
        let evm = EVMBuilder::new(db)
            .with_quantum(true)
            .build();
        assert!(evm.quantum_enabled);
    }
}
