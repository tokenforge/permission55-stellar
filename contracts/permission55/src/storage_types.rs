use soroban_sdk::{contracttype, Env};
use soroban_sdk::{Address, BytesN};


pub(crate) const DAY_IN_LEDGERS: u32 = 17280;

/// The network caps any single `extend_ttl` at `max_entry_ttl`, currently
/// 3_110_400 ledgers — 180 days at the 5s target close time. We extend to just
/// under that ceiling so a rounding difference or a downward change to the
/// network setting cannot push a request over the limit and fail the call.
pub(crate) const MAX_BUMP_AMOUNT: u32 = 175 * DAY_IN_LEDGERS;

/// Re-extend only once an entry has burned through ~30 days of its lifetime.
/// Rent is charged per ledger of coverage either way, so this does not change
/// the total cost — it just batches the charge into ~monthly increments instead
/// of re-extending on every single invocation.
pub(crate) const RENEWAL_THRESHOLD: u32 = MAX_BUMP_AMOUNT - 30 * DAY_IN_LEDGERS;

/// For the contract's single instance entry. Only `bump_instance` uses these.
pub(crate) const INSTANCE_BUMP_AMOUNT: u32 = MAX_BUMP_AMOUNT;
pub(crate) const INSTANCE_LIFETIME_THRESHOLD: u32 = RENEWAL_THRESHOLD;

/// For every persistent entry — balances, supply, the holder index, URIs,
/// permission sets and the registry. Same values as the instance pair, but kept
/// separate so a change to one storage class cannot silently move the other:
/// the two are archived independently and their cadences are not related.
pub(crate) const PERSISTENT_BUMP_AMOUNT: u32 = MAX_BUMP_AMOUNT;
pub(crate) const PERSISTENT_LIFETIME_THRESHOLD: u32 = RENEWAL_THRESHOLD;

/// Addresses per ledger entry in the paged holder index and registry.
///
/// A `Vec<Address>` serialises to `40n + 12` bytes, so 100 entries is ~4 KB —
/// about 6% of the 64 KiB entry limit. Membership is tracked separately by
/// `HolderPos`, so a page is only ever read to serve enumeration or to move a
/// single slot; neither add nor remove scans the collection.
pub(crate) const PAGE_SIZE: u32 = 100;

/// Largest page a caller may request from `get_holders` / `get_registry`.
///
/// Requests above this are clamped rather than rejected, which is ordinary
/// pagination behaviour — callers already have to cope with a short final page.
///
/// **This value is load-bearing for the transaction footprint, not merely an
/// ergonomic clamp.** Enumeration extends the position entry of every address
/// it returns, so one full call touches roughly `MAX_PAGE_SIZE + 3` ledger
/// entries — the count, one or two pages, and one position per address.
/// Against `tx_max_disk_read_entries` (200) that is ~103 of 200 at this value.
/// Raising it to 200 would exceed the limit and fail every full-page read.
/// Any increase has to be re-derived against that budget, not just against
/// [`PAGE_SIZE`].
pub(crate) const MAX_PAGE_SIZE: u32 = 100;

/// Sanity ceiling on the holder index for a single token id, and on the
/// registry for a single permission set.
///
/// With the paged layout these are no longer structural limits: pages are
/// separate ledger entries, and add/remove are O(1), so neither the 64 KiB
/// entry cap nor the per-transaction memory budget scales with membership.
/// Total membership is therefore bounded by ledger economics rather than by
/// any single transaction. Enumerating it is bounded per *call* — see
/// [`MAX_PAGE_SIZE`] — so a full walk simply takes proportionally more calls.
///
/// The ceiling therefore exists only so that pathological growth fails as a
/// typed error rather than becoming silently unenumerable. It is deliberately a
/// constant rather than an admin-settable value: lowering a configurable limit
/// below the current count would strand holders above it, and the limit is not
/// load-bearing enough to justify the extra admin surface.
#[cfg(not(test))]
pub(crate) const MAX_HOLDERS_PER_ROLE: u32 = 100_000;
#[cfg(not(test))]
pub(crate) const MAX_REGISTRY_ENTRIES: u32 = 100_000;

/// Tests override the ceilings so the limit paths are actually exercised —
/// filling 100_000 entries is not a test. Only the value differs; the code
/// under test is the same. Must stay above the largest fixture (250 holders)
/// so the paging tests are unaffected by the override.
#[cfg(test)]
pub(crate) const MAX_HOLDERS_PER_ROLE: u32 = 300;
#[cfg(test)]
pub(crate) const MAX_REGISTRY_ENTRIES: u32 = 300;

/// Extend the TTL of the contract's instance entry.
///
/// The instance entry holds `Admin`, `PendingAdmin`, `Minter(..)`, `Burner(..)`
/// and `NextPermissionSetId` — the contract's entire authorization state.
/// Nothing else in the contract touches instance TTL, so without this call the
/// instance is archived once its lifetime lapses and the contract goes dormant
/// until restored on-chain. Called from every entry point, reads included.
pub(crate) fn bump_instance(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Balance(Address, u64),
    Supply(u64),

    // Paged holder index. `HolderPage` holds up to PAGE_SIZE addresses
    // per ledger entry; `HolderPos` records a holder's slot and doubles as the
    // membership flag, which is what makes add and remove O(1); `HolderCount`
    // is the authoritative length.
    HolderPage(u64, u32),
    HolderPos(u64, Address),
    HolderCount(u64),
    PermissionSet(u64),
    PermissionSetIds,
    NextPermissionSetId,
    ExistingName(BytesN<32>),
    Minter(Address),
    Burner(Address),
    Admin,
    /// Proposed next admin, awaiting their acceptance. Absent when no
    /// transfer is in flight.
    PendingAdmin,
    Uri(u64),
    // Paged ERC-7551 registry, same layout as the holder index above.
    RegistryPage(u64, u32),
    RegistryPos(u64, Address),
    RegistryCount(u64),
}