//! Error types for Sentium EVM

use thiserror::Error;

#[derive(Debug, Error)]
pub enum EVMError {
    #[error("Execution error: {0}")]
    Execution(String),
    
    #[error("Invalid opcode: {0:#x}")]
    InvalidOpcode(u8),
    
    #[error("Quantum operation failed: {0}")]
    QuantumOperation(String),
    
    #[error("Precompile error: {0}")]
    Precompile(String),
    
    #[error("Bridge error: {0}")]
    Bridge(String),
    
    #[error("Compilation error: {0}")]
    Compilation(String),
    
    #[error("Invalid bytecode: {0}")]
    InvalidBytecode(String),
    
    #[error("Out of gas")]
    OutOfGas,
    
    #[error("Stack underflow")]
    StackUnderflow,
    
    #[error("Stack overflow")]
    StackOverflow,
    
    #[error("Invalid jump destination")]
    InvalidJump,
    
    #[error("Revert: {0}")]
    Revert(String),
}

pub type Result<T> = std::result::Result<T, EVMError>;
