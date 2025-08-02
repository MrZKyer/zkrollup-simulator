use sha2::{Sha256, Digest};

/// Hash raw bytes (helper function)
pub fn hash_data(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();

    let mut hash_bytes = [0u8; 32];
    hash_bytes.copy_from_slice(&result);
    hash_bytes
}

/// Compute Merkle root
pub fn merkle_root(mut leaves: Vec<[u8; 32]>) -> [u8; 32] {
    while leaves.len() > 1 {
        if leaves.len() % 2 != 0 {
            leaves.push(*leaves.last().unwrap()); // duplicate last
        }

        let mut next_level = Vec::new();
        for i in (0..leaves.len()).step_by(2) {
            let mut combined = Vec::with_capacity(64);
            combined.extend_from_slice(&leaves[i]);
            combined.extend_from_slice(&leaves[i + 1]);
            next_level.push(hash_data(&combined));
        }
        leaves = next_level;
    }

    leaves[0]
}


/// Generate a Merkle proof for a leaf at given index.
/// Returns vector of sibling hashes.
pub fn generate_proof(mut leaves: Vec<[u8; 32]>, mut index: usize) -> Vec<[u8; 32]> {
    let mut proof = Vec::new();

    while leaves.len() > 1 {
        if leaves.len() % 2 != 0 {
            leaves.push(*leaves.last().unwrap());
        }

        let mut next_level = Vec::new();
        for i in (0..leaves.len()).step_by(2) {
            let left = leaves[i];
            let right = leaves[i + 1];

            // If this pair contains our index, record the sibling
            if i == index || i + 1 == index {
                if index % 2 == 0 {
                    proof.push(right);
                } else {
                    proof.push(left);
                }
            }

            // Combine to next level
            let mut combined = Vec::with_capacity(64);
            combined.extend_from_slice(&left);
            combined.extend_from_slice(&right);
            next_level.push(hash_data(&combined));
        }

        index /= 2; // move up
        leaves = next_level;
    }

    proof
}




pub fn verify_proof(
    mut leaf: [u8; 32],
    proof: Vec<[u8; 32]>,
    mut index: usize,
    root: [u8; 32]
    ) -> bool {
        for sibling in proof {
            let mut combined = Vec::with_capacity(64);
            if index % 2 == 0 {
                combined.extend_from_slice(&leaf);
                combined.extend_from_slice(&sibling);
            } else {
                combined.extend_from_slice(&sibling);
                combined.extend_from_slice(&leaf);
            }
            leaf = hash_data(&combined);
            index /= 2;
        }
        leaf == root
    }
