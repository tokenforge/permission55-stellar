//! Paged holder index.
//!
//! The index answers one question — "which addresses hold token id `n`" — and is
//! read by nothing but the `get_holders` and `get_holder_count` entry points. No
//! authorisation path consults it: role checks read `DataKey::Balance` directly.
//! It is therefore purely an enumeration structure, and changing its layout
//! cannot change who is permitted to do what.
//!
//! Three keys make up the structure:
//!
//! - `HolderPage(id, page)` — up to [`PAGE_SIZE`] addresses per entry
//! - `HolderPos(id, addr)` — the holder's slot, and by its presence the
//!   membership flag
//! - `HolderCount(id)` — the authoritative length
//!
//! Holding the position alongside the membership flag is what keeps both
//! mutations O(1). Adding appends to the last page; removing swaps the final
//! element into the vacated slot and truncates, touching at most two pages.
//! Neither reads the whole collection, so membership is bounded by ledger
//! economics rather than by a single entry's size.
//!
//! Enumeration order is not stable across removals — a swap-remove moves the
//! last element into the gap. Callers must not rely on ordering.

use crate::errors::Error;
use crate::storage_types::{
    DataKey, PAGE_SIZE, MAX_HOLDERS_PER_ROLE, MAX_PAGE_SIZE, PERSISTENT_BUMP_AMOUNT,
    PERSISTENT_LIFETIME_THRESHOLD,
};
use soroban_sdk::{Address, Env, Vec};

fn extend(e: &Env, key: &DataKey) {
    e.storage()
        .persistent()
        .extend_ttl(key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
}

/// Extend a key's TTL only if it exists.
///
/// `extend_ttl` on a missing key aborts with `Error(Storage, MissingValue)`,
/// so any key derived from another entry's *contents* has to be checked first.
/// Enumeration derives position keys from the addresses stored in a page; if
/// that invariant were ever broken, extending blindly would turn a degraded
/// read into a host-level abort — the opposite of what the surrounding guards
/// are for.
fn extend_if_present(e: &Env, key: &DataKey) {
    if e.storage().persistent().has(key) {
        extend(e, key);
    }
}

fn read_page(e: &Env, id: u64, page: u32) -> Vec<Address> {
    let key = DataKey::HolderPage(id, page);
    match e.storage().persistent().get::<DataKey, Vec<Address>>(&key) {
        Some(entries) => {
            extend(e, &key);
            entries
        }
        None => Vec::new(e),
    }
}

fn write_page(e: &Env, id: u64, page: u32, entries: &Vec<Address>) {
    let key = DataKey::HolderPage(id, page);
    if entries.is_empty() {
        e.storage().persistent().remove(&key);
    } else {
        e.storage().persistent().set(&key, entries);
        extend(e, &key);
    }
}

fn write_count(e: &Env, id: u64, count: u32) {
    let key = DataKey::HolderCount(id);
    if count == 0 {
        e.storage().persistent().remove(&key);
    } else {
        e.storage().persistent().set(&key, &count);
        extend(e, &key);
    }
}

/// Add an address to the holder index for a specific token ID.
///
/// Returns `HolderLimitReached` at the sanity ceiling. The caller must
/// propagate that rather than ignoring it: recording a balance the index has no
/// entry for is exactly the desynchronisation this structure exists to prevent.
///
/// Called on **every** mint, not only the first for an address. The three key
/// types archive independently, and once a holder exists this is the only write
/// path that reaches them — so it has to refresh all three. Without that, a holder
/// whose balance is read constantly keeps `Balance` alive (every `balance_of`
/// extends it) while their index entries quietly age out, and the next removal
/// fails at host level with no typed error, which is precisely the failure
/// shape this structure exists to prevent.
pub fn add_holder(e: &Env, id: u64, holder: &Address) -> Result<(), Error> {
    let pos_key = DataKey::HolderPos(id, holder.clone());
    if let Some(pos) = e.storage().persistent().get::<DataKey, u32>(&pos_key) {
        // Already indexed — refresh this holder's whole index footprint. The
        // page key is derived from the position, so this costs no extra reads.
        extend(e, &pos_key);
        extend(e, &DataKey::HolderPage(id, pos / PAGE_SIZE));
        extend(e, &DataKey::HolderCount(id));
        return Ok(());
    }

    let count = get_holder_count(e, id);
    if count >= MAX_HOLDERS_PER_ROLE {
        return Err(Error::HolderLimitReached);
    }

    // Append to the final page.
    let page = count / PAGE_SIZE;
    let mut entries = read_page(e, id, page);
    entries.push_back(holder.clone());
    write_page(e, id, page, &entries);

    e.storage().persistent().set(&pos_key, &count);
    extend(e, &pos_key);

    write_count(e, id, count.checked_add(1).ok_or(Error::Overflow)?);

    Ok(())
}

/// Remove an address from the holder index for a specific token ID.
///
/// Called when burning drops an address's balance to zero. The final element is
/// swapped into the vacated slot so no page needs compacting, which is why
/// enumeration order is not preserved.
pub fn remove_holder(e: &Env, id: u64, holder: &Address) -> Result<(), Error> {
    let pos_key = DataKey::HolderPos(id, holder.clone());
    let pos: u32 = match e.storage().persistent().get(&pos_key) {
        Some(pos) => pos,
        None => return Ok(()), // Not indexed; nothing to do
    };

    // A recorded position implies a non-zero count; treat a mismatch as
    // corruption rather than underflowing.
    let last = get_holder_count(e, id)
        .checked_sub(1)
        .ok_or(Error::InvalidOperation)?;

    let last_page = last / PAGE_SIZE;
    let last_slot = last % PAGE_SIZE;
    let mut last_entries = read_page(e, id, last_page);
    let moved = last_entries
        .get(last_slot)
        .ok_or(Error::InvalidOperation)?;

    if pos != last {
        let pos_page = pos / PAGE_SIZE;
        let pos_slot = pos % PAGE_SIZE;

        if pos_page == last_page {
            last_entries.set(pos_slot, moved.clone());
        } else {
            let mut pos_entries = read_page(e, id, pos_page);
            pos_entries.set(pos_slot, moved.clone());
            write_page(e, id, pos_page, &pos_entries);
        }

        let moved_key = DataKey::HolderPos(id, moved.clone());
        e.storage().persistent().set(&moved_key, &pos);
        extend(e, &moved_key);
    }

    last_entries.remove(last_slot);
    write_page(e, id, last_page, &last_entries);

    e.storage().persistent().remove(&pos_key);
    write_count(e, id, last);

    Ok(())
}

/// Get the count of holders for a specific token ID.
pub fn get_holder_count(e: &Env, id: u64) -> u32 {
    let key = DataKey::HolderCount(id);
    match e.storage().persistent().get(&key) {
        Some(count) => {
            extend(e, &key);
            count
        }
        None => 0,
    }
}

/// Get a paginated list of holders for a specific token ID.
///
/// `page_size` is clamped to [`MAX_PAGE_SIZE`], so the returned page may be
/// shorter than requested — as the final page always is.
pub fn get_holders(e: &Env, id: u64, page: u32, page_size: u32) -> Vec<Address> {
    let mut result = Vec::new(e);

    let requested = page_size.min(MAX_PAGE_SIZE);
    if requested == 0 {
        return result;
    }

    let count = get_holder_count(e, id);
    let start = page.saturating_mul(requested);
    if start >= count {
        return result;
    }
    let end = start.saturating_add(requested).min(count);

    // `requested <= PAGE_SIZE`, so this spans at most two stored pages.
    let mut cursor = start;
    while cursor < end {
        let entries = read_page(e, id, cursor / PAGE_SIZE);
        let before = cursor;

        let mut slot = cursor % PAGE_SIZE;
        while slot < entries.len() && cursor < end {
            if let Some(addr) = entries.get(slot) {
                // Enumeration is also the index's maintenance path: refreshing
                // each returned holder's position is what makes a keeper that
                // walks the pages sufficient to keep the whole structure alive.
                extend_if_present(e, &DataKey::HolderPos(id, addr.clone()));
                result.push_back(addr);
            }
            // Saturating: neither counter can reach u32::MAX while bounded by
            // `end`, but the release profile aborts on overflow, and the
            // no-progress guard below turns a saturated counter into a clean
            // exit rather than a spin.
            slot = slot.saturating_add(1);
            cursor = cursor.saturating_add(1);
        }

        // A page shorter than the count implies the structure is
        // inconsistent. Stop rather than spinning on the same page.
        if cursor == before {
            break;
        }
    }

    result
}
