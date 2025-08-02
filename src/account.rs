use sha2::{Sha256, Digest};

#[derive(Clone, Debug)]
pub struct Account {
    pub address: String,
    pub balance: u64,
    pub nonce: u64,
}

impl Account {
    pub fn new(address: &str, balance: u64, nonce: u64) -> Self {
        Account {
            address: address.to_string(),
            balance,
            nonce,
        }
    }
}

/// Hash an account using SHA256
pub fn hash_account(account: &Account) -> [u8; 32] {
    let input = format!("{}:{}:{}", account.address, account.balance, account.nonce);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();

    let mut hash_bytes = [0u8; 32];
    hash_bytes.copy_from_slice(&result);
    hash_bytes
}
