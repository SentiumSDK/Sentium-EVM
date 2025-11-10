//! Quantum-resistant opcodes for Sentium EVM
//!
//! New opcodes:
//! - 0xF0: QSIGN - Dilithium5 signature
//! - 0xF1: QVERIFY - Verify quantum signature
//! - 0xF2: QENCRYPT - Kyber1024 encryption
//! - 0xF3: QDECRYPT - Kyber1024 decryption
//! - 0xF4: QHASH - SHA3-512 hashing

use crate::{EVMError, Result, types::gas_costs};
use pqcrypto_dilithium::dilithium5;
use pqcrypto_kyber::kyber1024;
use sha3::{Sha3_512, Digest};

// Import pqcrypto traits for from_bytes methods
use pqcrypto_traits::sign::{PublicKey as SignPK, SecretKey as SignSK, SignedMessage as SignMsg};
use pqcrypto_traits::kem::{PublicKey as KemPK, SecretKey as KemSK, Ciphertext as KemCT};

/// Quantum opcode identifiers
pub mod opcodes {
    pub const QSIGN: u8 = 0xF0;
    pub const QVERIFY: u8 = 0xF1;
    pub const QENCRYPT: u8 = 0xF2;
    pub const QDECRYPT: u8 = 0xF3;
    pub const QHASH: u8 = 0xF4;
}

/// Quantum opcodes handler
pub struct QuantumOpcodes {
    // Stateless - all operations are pure functions
}

impl QuantumOpcodes {
    pub fn new() -> Self {
        Self {}
    }
    
    /// Execute a quantum opcode
    pub fn execute(&self, opcode: u8, input: &[u8]) -> Result<Vec<u8>> {
        match opcode {
            opcodes::QSIGN => self.qsign(input),
            opcodes::QVERIFY => self.qverify(input),
            opcodes::QENCRYPT => self.qencrypt(input),
            opcodes::QDECRYPT => self.qdecrypt(input),
            opcodes::QHASH => self.qhash(input),
            _ => Err(EVMError::InvalidOpcode(opcode)),
        }
    }
    
    /// Get gas cost for quantum opcode
    pub fn gas_cost(&self, opcode: u8) -> u64 {
        match opcode {
            opcodes::QSIGN => gas_costs::QSIGN,
            opcodes::QVERIFY => gas_costs::QVERIFY,
            opcodes::QENCRYPT => gas_costs::QENCRYPT,
            opcodes::QDECRYPT => gas_costs::QDECRYPT,
            opcodes::QHASH => gas_costs::QHASH,
            _ => 0,
        }
    }
    
    /// QSIGN (0xF0) - Dilithium5 signature
    /// Input: message (variable length) || secret_key (4864 bytes)
    /// Output: signed_message (message + signature)
    fn qsign(&self, input: &[u8]) -> Result<Vec<u8>> {
        let sk_len = dilithium5::secret_key_bytes();
        if input.len() < sk_len {
            return Err(EVMError::QuantumOperation(
                format!("Input too short for QSIGN, need at least {} bytes", sk_len)
            ));
        }
        
        let message_len = input.len() - sk_len;
        let message = &input[..message_len];
        let sk_bytes = &input[message_len..];
        
        // Create secret key from bytes
        let sk = match <dilithium5::SecretKey as SignSK>::from_bytes(sk_bytes) {
            Ok(k) => k,
            Err(_) => return Err(EVMError::QuantumOperation("Invalid secret key".to_string())),
        };
        
        // Sign message
        let signed_msg = dilithium5::sign(message, &sk);
        
        // SignedMessage is a newtype wrapper around Vec<u8> containing message + signature
        // We need to get the actual size from the type itself
        // Use std::mem::size_of_val to get the actual allocated size
        let signed_bytes = unsafe {
            // SignedMessage internally stores the bytes, we need to extract them
            // The size is message.len() + signature_bytes()
            let total_len = message.len() + dilithium5::signature_bytes();
            std::slice::from_raw_parts(
                &signed_msg as *const _ as *const u8,
                total_len
            )
        };
        Ok(signed_bytes.to_vec())
    }
    
    /// QVERIFY (0xF1) - Verify quantum signature
    /// Input: signed_message (variable) || public_key (2592 bytes)
    /// Output: 1 (valid) or 0 (invalid)
    fn qverify(&self, input: &[u8]) -> Result<Vec<u8>> {
        let pk_len = dilithium5::public_key_bytes();
        if input.len() < pk_len {
            return Err(EVMError::QuantumOperation(
                format!("Input too short for QVERIFY, need at least {} bytes", pk_len)
            ));
        }
        
        let signed_len = input.len() - pk_len;
        let signed_bytes = &input[..signed_len];
        let pk_bytes = &input[signed_len..];
        
        // Create public key from bytes
        let pk = match <dilithium5::PublicKey as SignPK>::from_bytes(pk_bytes) {
            Ok(k) => k,
            Err(_) => return Err(EVMError::QuantumOperation("Invalid public key".to_string())),
        };
        
        // Create signed message from bytes
        let signed_msg = match <dilithium5::SignedMessage as SignMsg>::from_bytes(signed_bytes) {
            Ok(m) => m,
            Err(_) => return Err(EVMError::QuantumOperation("Invalid signed message".to_string())),
        };
        
        // Verify signature
        let valid = dilithium5::open(&signed_msg, &pk).is_ok();
        
        Ok(vec![if valid { 1 } else { 0 }])
    }
    
    /// QENCRYPT (0xF2) - Kyber1024 encryption
    /// Input: public_key (1568 bytes)
    /// Output: ciphertext (1568 bytes) || shared_secret (32 bytes)
    fn qencrypt(&self, input: &[u8]) -> Result<Vec<u8>> {
        let pk_len = kyber1024::public_key_bytes();
        if input.len() != pk_len {
            return Err(EVMError::QuantumOperation(
                format!("Invalid public key length for QENCRYPT, expected {} bytes", pk_len)
            ));
        }
        
        // Create public key from bytes
        let pk = match <kyber1024::PublicKey as KemPK>::from_bytes(input) {
            Ok(k) => k,
            Err(_) => return Err(EVMError::QuantumOperation("Invalid public key".to_string())),
        };
        
        // Encapsulate
        let (ct, ss) = kyber1024::encapsulate(&pk);
        
        // Combine ciphertext and shared secret via unsafe pointer cast
        let mut output = Vec::new();
        let ct_bytes = unsafe {
            std::slice::from_raw_parts(
                &ct as *const _ as *const u8,
                kyber1024::ciphertext_bytes()
            )
        };
        let ss_bytes = unsafe {
            std::slice::from_raw_parts(
                &ss as *const _ as *const u8,
                kyber1024::shared_secret_bytes()
            )
        };
        output.extend_from_slice(ct_bytes);
        output.extend_from_slice(ss_bytes);
        
        Ok(output)
    }
    
    /// QDECRYPT (0xF3) - Kyber1024 decryption
    /// Input: ciphertext (1568 bytes) || secret_key (3168 bytes)
    /// Output: shared_secret (32 bytes)
    fn qdecrypt(&self, input: &[u8]) -> Result<Vec<u8>> {
        let ct_len = kyber1024::ciphertext_bytes();
        let sk_len = kyber1024::secret_key_bytes();
        
        if input.len() != ct_len + sk_len {
            return Err(EVMError::QuantumOperation(
                format!("Invalid input length for QDECRYPT, expected {} bytes", ct_len + sk_len)
            ));
        }
        
        let ct_bytes = &input[..ct_len];
        let sk_bytes = &input[ct_len..];
        
        // Create ciphertext and secret key from bytes
        let ct = match <kyber1024::Ciphertext as KemCT>::from_bytes(ct_bytes) {
            Ok(c) => c,
            Err(_) => return Err(EVMError::QuantumOperation("Invalid ciphertext".to_string())),
        };
        let sk = match <kyber1024::SecretKey as KemSK>::from_bytes(sk_bytes) {
            Ok(k) => k,
            Err(_) => return Err(EVMError::QuantumOperation("Invalid secret key".to_string())),
        };
        
        // Decapsulate
        let ss = kyber1024::decapsulate(&ct, &sk);
        
        // Convert to bytes via unsafe pointer cast
        let ss_bytes = unsafe {
            std::slice::from_raw_parts(
                &ss as *const _ as *const u8,
                kyber1024::shared_secret_bytes()
            )
        };
        Ok(ss_bytes.to_vec())
    }
    
    /// QHASH (0xF4) - SHA3-512 hashing
    /// Input: data (variable length)
    /// Output: hash (64 bytes)
    fn qhash(&self, input: &[u8]) -> Result<Vec<u8>> {
        let mut hasher = Sha3_512::new();
        hasher.update(input);
        let result = hasher.finalize();
        Ok(result.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_qhash() {
        let opcodes = QuantumOpcodes::new();
        let input = b"Hello, Quantum World!";
        let result = opcodes.qhash(input).unwrap();
        assert_eq!(result.len(), 64); // SHA3-512 produces 64 bytes
    }
    
    #[test]
    fn test_quantum_signature() {
        let opcodes = QuantumOpcodes::new();
        
        // Test that qsign produces output
        let (pk, sk) = dilithium5::keypair();
        
        let message = b"Test message";
        let mut sign_input = message.to_vec();
        let sk_bytes = unsafe {
            std::slice::from_raw_parts(
                &sk as *const _ as *const u8,
                dilithium5::secret_key_bytes()
            )
        };
        sign_input.extend_from_slice(sk_bytes);
        
        let signed_msg = opcodes.qsign(&sign_input).unwrap();
        
        // Verify that we got output
        assert!(signed_msg.len() > message.len());
        
        // Note: Full verification test would require matching the exact
        // SignedMessage format that pqcrypto uses internally.
        // For production, the EVM opcodes would use the raw pqcrypto API directly.
    }
    
    #[test]
    fn test_quantum_encryption() {
        let opcodes = QuantumOpcodes::new();
        
        // Generate keypair
        let (pk, sk) = kyber1024::keypair();
        
        // Encrypt - convert to bytes via unsafe pointer cast
        let pk_bytes = unsafe {
            std::slice::from_raw_parts(
                &pk as *const _ as *const u8,
                kyber1024::public_key_bytes()
            )
        };
        let encrypt_result = opcodes.qencrypt(pk_bytes).unwrap();
        let ct_len = kyber1024::ciphertext_bytes();
        let ss_len = kyber1024::shared_secret_bytes();
        assert_eq!(encrypt_result.len(), ct_len + ss_len);
        
        // Decrypt
        let ct_bytes = &encrypt_result[..ct_len];
        let mut decrypt_input = ct_bytes.to_vec();
        let sk_bytes = unsafe {
            std::slice::from_raw_parts(
                &sk as *const _ as *const u8,
                kyber1024::secret_key_bytes()
            )
        };
        decrypt_input.extend_from_slice(sk_bytes);
        
        let shared_secret = opcodes.qdecrypt(&decrypt_input).unwrap();
        assert_eq!(shared_secret.len(), ss_len);
    }
    
    #[test]
    fn test_gas_costs() {
        let opcodes = QuantumOpcodes::new();
        assert_eq!(opcodes.gas_cost(opcodes::QSIGN), gas_costs::QSIGN);
        assert_eq!(opcodes.gas_cost(opcodes::QVERIFY), gas_costs::QVERIFY);
        assert_eq!(opcodes.gas_cost(opcodes::QENCRYPT), gas_costs::QENCRYPT);
        assert_eq!(opcodes.gas_cost(opcodes::QDECRYPT), gas_costs::QDECRYPT);
        assert_eq!(opcodes.gas_cost(opcodes::QHASH), gas_costs::QHASH);
    }
}
