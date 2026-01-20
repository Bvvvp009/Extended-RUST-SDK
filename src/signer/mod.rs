/// Signer module for cryptographic operations
pub mod cache;

pub use cache::SignerCache;

use crate::error::{ExtendedError, Result};
use rust_crypto_lib_base as crypto;
use starknet::core::types::Felt;

/// StarkNet domain parameters for hashing/signing
#[derive(Debug, Clone)]
pub struct Domain {
    pub name: String,
    pub version: String,
    pub chain_id: String,
    pub revision: u32,
}

impl Domain {
    pub fn perpetuals_testnet() -> Self {
        Self {
            name: "Perpetuals".to_string(),
            version: "v0".to_string(),
            chain_id: "SN_SEPOLIA".to_string(),
            revision: 1,
        }
    }

    pub fn perpetuals_mainnet() -> Self {
        Self {
            name: "Perpetuals".to_string(),
            version: "v0".to_string(),
            chain_id: "SN_MAIN".to_string(),
            revision: 1,
        }
    }
}

/// Trait for signing and hashing payloads
pub trait Signer: Send + Sync {
    /// Returns the Stark public key in hex (0x...)
    fn public_key_hex(&self) -> &str;

    /// Compute order hash (limit/market simplified) using provided parameters
    fn get_order_hash(
        &self,
        position_id: u32,
        base_asset_id_hex: &str,
        base_amount: i64,
        quote_asset_id_hex: &str,
        quote_amount: i64,
        fee_asset_id_hex: &str,
        fee_amount: u64,
        expiration: u64,
        salt: u64,
        domain: &Domain,
    ) -> Result<Felt>;

    /// Sign a message hash and return (r,s,v)
    fn sign_hash(&self, hash: &Felt) -> Result<(Felt, Felt, Felt)>;
}

/// Default signer backed by the local rust-crypto-lib-base crate
pub struct DefaultSigner {
    private_key: Felt,
    public_key_hex: String,
}

impl DefaultSigner {
    /// Create from a hex private key (0x...)
    pub fn from_private_key_hex(private_key_hex: &str, public_key_hex: &str) -> Result<Self> {
        let pk = Felt::from_hex(private_key_hex).map_err(|e| {
            ExtendedError::InvalidSignature(format!("invalid private key: {:?}", e))
        })?;
        Ok(Self {
            private_key: pk,
            public_key_hex: public_key_hex.to_string(),
        })
    }
}

impl Signer for DefaultSigner {
    fn public_key_hex(&self) -> &str {
        &self.public_key_hex
    }

    fn get_order_hash(
        &self,
        position_id: u32,
        base_asset_id_hex: &str,
        base_amount: i64,
        quote_asset_id_hex: &str,
        quote_amount: i64,
        fee_asset_id_hex: &str,
        fee_amount: u64,
        expiration: u64,
        salt: u64,
        domain: &Domain,
    ) -> Result<Felt> {
        let hash = crypto::get_order_hash(
            position_id.to_string(),
            base_asset_id_hex.to_string(),
            base_amount.to_string(),
            quote_asset_id_hex.to_string(),
            quote_amount.to_string(),
            fee_asset_id_hex.to_string(),
            fee_amount.to_string(),
            expiration.to_string(),
            salt.to_string(),
            self.public_key_hex.clone(),
            domain.name.clone(),
            domain.version.clone(),
            domain.chain_id.clone(),
            domain.revision.to_string(),
        )
        .map_err(|e| ExtendedError::SigningFailed(e))?;
        Ok(hash)
    }

    fn sign_hash(&self, hash: &Felt) -> Result<(Felt, Felt, Felt)> {
        let sig =
            crypto::sign_message(hash, &self.private_key).map_err(ExtendedError::SigningFailed)?;
        Ok((sig.r, sig.s, sig.v))
    }
}
