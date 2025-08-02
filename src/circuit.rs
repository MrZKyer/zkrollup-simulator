use crate::account::Account;
use crate::merkle_tree::{verify_proof};

pub struct TxCircuitSim {
    pub old_root: [u8; 32],
    pub new_root: [u8; 32],
    pub amount: u64,

    pub from_old_acc: Account,
    pub from_new_acc: Account,
    pub to_old_acc: Account,
    pub to_new_acc: Account,

    pub from_old_proof: Vec<[u8; 32]>,
    pub from_new_proof: Vec<[u8; 32]>,
    pub to_old_proof: Vec<[u8; 32]>,
    pub to_new_proof: Vec<[u8; 32]>,

    pub from_index: usize,
    pub to_index: usize,
}



impl TxCircuitSim {
    pub fn check_constraints(&self) -> bool {
        use crate::account::hash_account;

        // 1. Old proofs match old root
        let from_old_leaf = hash_account(&self.from_old_acc);
        let to_old_leaf = hash_account(&self.to_old_acc);
        if !verify_proof(from_old_leaf, self.from_old_proof.clone(), self.from_index, self.old_root) {
            return false;
        }
        if !verify_proof(to_old_leaf, self.to_old_proof.clone(), self.to_index, self.old_root) {
            return false;
        }

        // 2. New proofs match new root
        let from_new_leaf = hash_account(&self.from_new_acc);
        let to_new_leaf = hash_account(&self.to_new_acc);
        if !verify_proof(from_new_leaf, self.from_new_proof.clone(), self.from_index, self.new_root) {
            return false;
        }
        if !verify_proof(to_new_leaf, self.to_new_proof.clone(), self.to_index, self.new_root) {
            return false;
        }

        // 3. Balance rules
        if self.from_new_acc.balance + self.amount != self.from_old_acc.balance {
            return false;
        }
        if self.to_new_acc.balance - self.amount != self.to_old_acc.balance {
            return false;
        }

        true
    }
}
