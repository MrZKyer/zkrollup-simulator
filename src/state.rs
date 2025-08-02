use crate::Account;

pub fn apply_transaction(
    accounts: &mut Vec<Account>,
    from: &str,
    to: &str,
    amount: u64
) -> bool {
    let mut from_index: Option<usize> = None;
    let mut to_index: Option<usize> = None;

    for (i, acc) in accounts.iter().enumerate() {
        if acc.address == from {
            from_index = Some(i);
        } else if acc.address == to {
            to_index = Some(i);
        }
    }

    if from_index.is_none() || to_index.is_none() {
        return false; // either sender or receiver not found
    }

    let fi = from_index.unwrap();
    let ti = to_index.unwrap();

    if accounts[fi].balance < amount {
        return false; // insufficient balance
    }

    accounts[fi].balance -= amount;
    accounts[ti].balance += amount;
    true
}
