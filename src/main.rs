mod account;
mod merkle_tree;
mod state;
mod circuit;

use account::*;
use merkle_tree::*;
use state::*;

use circuit::TxCircuitSim;

fn main() {
    let acc1 = Account::new("aaaaaaaaaaaaaaaaa",1000,10001);
    let acc2 = Account::new("bbbbbbbbbbbbbbbbb",2000,10002);
    let acc3 = Account::new("ccccccccccccccccc",3000,10003);
    let acc4 = Account::new("ddddddddddddddddd",4000,10004);

    let mut accounts = vec![acc1.clone(), acc2.clone(), acc3.clone(), acc4.clone()];

    // OLD ROOT
    let old_leaves: Vec<_> = accounts.iter().map(|a| hash_account(a)).collect();
    let old_root = merkle_root(old_leaves.clone());
    println!("Old Root: {}", hex::encode(old_root));

    // Generate proof for acc3 (index 2) in OLD state
    let old_leaf = hash_account(&accounts[2]);
    let proof = generate_proof(old_leaves.clone(), 2);
    println!("Proof: {:?}", proof);
    println!("Proof verification: {}", verify_proof(old_leaf, proof.clone(), 2, old_root));

    // Apply transaction: acc3 -> acc1 (500)
    let success = apply_transaction(&mut accounts, "ccccccccccccccccc", "aaaaaaaaaaaaaaaaa", 500);
    println!("Transaction success: {}", success);

    // NEW ROOT
    let new_leaves: Vec<_> = accounts.iter().map(|a| hash_account(a)).collect();
    let new_root = merkle_root(new_leaves.clone());
    println!("New Root: {}", hex::encode(new_root));

    // Optionally, verify updated acc3 with NEW root
    let new_leaf = hash_account(&accounts[2]);
    let new_proof = generate_proof(new_leaves.clone(), 2);
    println!("New proof verification: {}", verify_proof(new_leaf, new_proof, 2, new_root));

    ////// simulate Circuit
    let circuit = TxCircuitSim {
        old_root,
        new_root,
        amount: 500,
    
        from_old_acc: acc3.clone(),
        from_new_acc: accounts[2].clone(),
        to_old_acc: acc1.clone(),
        to_new_acc: accounts[0].clone(),
    
        from_old_proof: generate_proof(old_leaves.clone(), 2),
        from_new_proof: generate_proof(new_leaves.clone(), 2),
        to_old_proof: generate_proof(old_leaves.clone(), 0),
        to_new_proof: generate_proof(new_leaves.clone(), 0),
    
        from_index: 2,
        to_index: 0,
    };
    
    println!("Circuit constraints satisfied: {}", circuit.check_constraints());
}
