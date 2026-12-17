use soroban_sdk::{Address, Env};

use crate::storage_types::DataKey;

pub fn read_administrator(e: &Env) -> Result<Address, crate::errors::Error> {
    let key = DataKey::Admin;
    e.storage().instance().get(&key)
        .ok_or(crate::errors::Error::NotInitialized)
}

pub fn write_administrator(e: &Env, id: &Address) {
    let key = DataKey::Admin;
    e.storage().instance().set(&key, id);
}

/// Record a proposed administrator without changing the active one.
pub fn write_pending_administrator(e: &Env, id: &Address) {
    e.storage().instance().set(&DataKey::PendingAdmin, id);
}

pub fn read_pending_administrator(e: &Env) -> Option<Address> {
    e.storage().instance().get(&DataKey::PendingAdmin)
}

/// Removing the key rather than storing a sentinel, for the same reason
/// `set_minter` does: the instance entry is read in full on every invocation
/// and capped at 64 KiB, so a resolved transfer gives its space back.
pub fn clear_pending_administrator(e: &Env) {
    e.storage().instance().remove(&DataKey::PendingAdmin);
}

/// Grant or revoke minting rights.
///
/// Revoking removes the key rather than storing `false`. Minter and burner
/// flags live in instance storage — a single ledger entry that is read in full
/// on every invocation and capped by the network at 64 KiB — so a revoked key
/// has to give its space back rather than occupying it forever. `is_minter`
/// already treats a missing key as `false`, so this is behaviourally identical
/// and only changes what the entry costs.
pub fn set_minter(e: &Env, minter: Address, enabled: bool) {
    let key = DataKey::Minter(minter);
    if enabled {
        e.storage().instance().set(&key, &true);
    } else {
        e.storage().instance().remove(&key);
    }
}

pub fn is_minter(e: &Env, minter: Address) -> bool {
    let key = DataKey::Minter(minter);
    e.storage().instance().get(&key).unwrap_or(false)
}

/// Grant or revoke burning rights. See [`set_minter`] for why revocation
/// removes the key instead of storing `false`.
pub fn set_burner(e: &Env, burner: Address, enabled: bool) {
    let key = DataKey::Burner(burner);
    if enabled {
        e.storage().instance().set(&key, &true);
    } else {
        e.storage().instance().remove(&key);
    }
}

pub fn is_burner(e: &Env, burner: Address) -> bool {
    let key = DataKey::Burner(burner);
    e.storage().instance().get(&key).unwrap_or(false)
}