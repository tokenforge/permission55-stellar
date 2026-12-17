use crate::storage_types::{DataKey, PERSISTENT_BUMP_AMOUNT, PERSISTENT_LIFETIME_THRESHOLD};
use soroban_sdk::{Address, Env, Vec};

pub fn read_balance(e: &Env, addr: Address, id: u64) -> u128 {
    let key = DataKey::Balance(addr, id);
    if let Some(balance) = e.storage().persistent().get::<DataKey, u128>(&key) {
        // The extend_ttl method already has built-in optimization:
        // it only charges fees if current TTL is below the threshold value
        e.storage()
            .persistent()
            .extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        balance
    } else {
        0
    }
}

pub fn read_balance_batch(e: &Env, owners: Vec<Address>, ids: Vec<u64>) -> Vec<u128> {
    let mut balances = Vec::new(&e);
    for (owner, id) in owners.iter().zip(ids.iter()) {
        balances.push_back(read_balance(e, owner.clone(), id));
    }
    balances
}

fn write_balance(e: &Env, addr: Address, id: u64, amount: u128) {
    let key = DataKey::Balance(addr, id);
    e.storage().persistent().set(&key, &amount);
    
    // The extend_ttl method already has built-in optimization:
    // it only charges fees if current TTL is below the threshold value
    e.storage()
        .persistent()
        .extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
}



/// Increase `addr`'s balance of `id`, registering them in the holder index if
/// this is their first token of that id.
///
/// Holder-index maintenance lives here, on the only write paths that can create
/// or destroy a holder, rather than at each call site. Callers therefore cannot
/// desynchronise the index from the balances by construction — an entry point
/// that writes a balance, such as the whitelist and blacklist ones, cannot skip
/// the bookkeeping, because there is none left at the call site to skip.
pub fn increase_balance(e: &Env, addr: Address, id: u64, amount: u128) -> Result<(), crate::errors::Error> {
    let balance = read_balance(e, addr.clone(), id);
    let new_balance = balance
        .checked_add(amount)
        .ok_or(crate::errors::Error::Overflow)?;

    // Register the holder *before* writing the balance. If the index is full
    // the mint is rejected outright, rather than leaving behind a balance the
    // index has no record of.
    //
    // Called unconditionally, not just when `balance == 0`: for an existing
    // holder this is the path that keeps the index entries' TTL aligned with
    // the balance's. See `add_holder`.
    if amount > 0 {
        crate::holders::add_holder(e, id, &addr)?;
    }

    write_balance(e, addr.clone(), id, new_balance);
    increase_supply(e, id, amount)?;

    Ok(())
}

/// Decrease `addr`'s balance of `id`, removing them from the holder index once
/// their balance reaches zero. See [`increase_balance`] for why the index is
/// maintained here.
pub fn decrease_balance(e: &Env, addr: Address, id: u64, amount: u128) -> Result<(), crate::errors::Error> {
    let balance = read_balance(e, addr.clone(), id);
    let new_balance = balance
        .checked_sub(amount)
        .ok_or(crate::errors::Error::InsufficientBalance)?;

    write_balance(e, addr.clone(), id, new_balance);

    if new_balance == 0 {
        crate::holders::remove_holder(e, id, &addr)?;
    }

    decrease_supply(e, id, amount)?;
    Ok(())
}


fn write_supply(e: &Env, id: u64, amount: u128) {
    let key = DataKey::Supply(id);
    e.storage().persistent().set(&key, &amount);
    
    // The extend_ttl method already has built-in optimization:
    // it only charges fees if current TTL is below the threshold value
    e.storage()
        .persistent()
        .extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
}

pub fn read_supply(e: &Env, id: u64) -> u128 {
    let key = DataKey::Supply(id);
    if let Some(supply) = e.storage().persistent().get(&key) {
        // The extend_ttl method already has built-in optimization:
        // it only charges fees if current TTL is below the threshold value
        e.storage()
            .persistent()
            .extend_ttl(&key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        supply
    } else {
        0
    }
}

fn increase_supply(e: &Env, id: u64, amount: u128) -> Result<(), crate::errors::Error> {
    let supply = read_supply(e, id);
    let new_supply = supply
        .checked_add(amount)
        .ok_or(crate::errors::Error::Overflow)?;
    write_supply(e, id, new_supply);
    Ok(())
}

fn decrease_supply(e: &Env, id: u64, amount: u128) -> Result<(), crate::errors::Error> {
    let supply = read_supply(e, id);
    let new_supply = supply
        .checked_sub(amount)
        .ok_or(crate::errors::Error::InvalidAmount)?;
    write_supply(e, id, new_supply);
    Ok(())
}