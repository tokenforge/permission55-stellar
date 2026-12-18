# Permission55 for Stellar

Role-based access control for Soroban contracts. One deployed contract manages
the roles of many others: who may mint, who may operate, who is whitelisted.

**Every role is a token balance.** A role has a numeric id, and an address has
the role while its balance of that id is above zero. A contract that needs to
check a role makes one call:

```rust
balance_of(account, role_id) > 0
```

Role tokens cannot be transferred. They are only minted (grant) and burned
(revoke).

This is the Soroban version of tokenforge's
[`permission55-contracts`](https://github.com/tokenforge/permission55-contracts)
for the EVM.

## Roles

Roles are grouped in **permission sets**, for example one set per token or per
issuance. The id of a role is

```
role_id = permission_set_id * 1000 + role
```

Roles 1 to 9 of every set are predefined. 10 to 999 are free for your own.

| Role | Name | Used by this contract for |
| --- | --- | --- |
| 1 | `Admin` | nothing; for your contracts to read |
| 2 | `Deployer` | registering ERC-7551 contracts in the set's registry |
| 3 | `WhitelistAdmin` | managing the set's whitelist |
| 4 | `BlacklistAdmin` | managing the set's blacklist |
| 5 | `Minter` | nothing; for your contracts to read |
| 6 | `Transferer` | nothing; for your contracts to read |
| 7 | `Operator` | nothing; for your contracts to read |
| 8 | `IsWhitelisted` | marks a whitelisted address |
| 9 | `IsBlacklisted` | marks a blacklisted address |

So in permission set 3, `Minter` is id `3005`.

## Who may do what

| Who | How they get it | What they may do |
| --- | --- | --- |
| Administrator | set at deployment, handed over in two steps | appoint minters and burners, manage permission sets and URIs |
| Minter | `set_minter` by the administrator | grant **any** role in **any** set |
| Burner | `set_burner` by the administrator | revoke **any** role in **any** set |
| `WhitelistAdmin`, `BlacklistAdmin`, `Deployer` | a role token of one set | manage that set's whitelist, blacklist or registry |
| Everyone | — | read everything |

The administrator and minters of this contract are not the roles `Admin` (1) and
`Minter` (5) in the table above. Those are role tokens your own contracts may
read.

⚠ **A minter controls every contract that relies on this one**, because it can
grant any role in any set. Read [docs/SECURITY.md](docs/SECURITY.md) before you
deploy.

## Checking a role from your contract

```rust
use soroban_sdk::{contractclient, Address, Env};

#[contractclient(name = "Permission55Client")]
pub trait Permission55 {
    fn balance_of(e: Env, owner: Address, id: u64) -> u128;
}

const OPERATOR: u64 = 7;

fn is_operator(e: &Env, permission55: &Address, set_id: u64, account: &Address) -> bool {
    let role_id = set_id * 1000 + OPERATOR;
    Permission55Client::new(e, permission55).balance_of(account, &role_id) > 0
}
```

Call `account.require_auth()` as well. `balance_of` says what an address may do,
not that the address signed.

## Functions

| Group | Functions |
| --- | --- |
| Administration | `get_admin`, `propose_admin`, `accept_admin`, `cancel_admin_transfer`, `get_pending_admin`, `set_minter`, `is_minter`, `set_burner`, `is_burner` |
| Granting and revoking | `mint`, `burn`, `batch_mint`, `batch_burn` |
| Reading roles | `balance_of`, `balance_of_batch`, `total_supply`, `get_holder_count`, `get_holders` |
| Permission sets | `create_permission_set`, `remove_permission_set`, `get_permission_set`, `get_permission_set_ids`, `uri`, `set_uri` |
| Whitelist and blacklist | `add_to_…`, `remove_from_…`, `batch_add_to_…` and `batch_remove_from_…`, each for `whitelist` and `blacklist` |
| ERC-7551 registry | `register_erc7551_contract`, `get_registry_count`, `get_registry` |
| Version | `spec_version` |

Worth knowing before you integrate:

- **`mint` adds one each time.** An address minted the same role twice needs two
  burns before it loses the role. The whitelist and blacklist functions never go
  above one.
- **Removing a permission set does not revoke its roles.** Burn the role tokens
  to revoke them. The set's name stays reserved.
- **Batches take at most 50 addresses** and fail with `InvalidAmount` above that.
- **`get_holders` and `get_registry` return at most 100 entries a page.** A larger
  `page_size` is reduced to 100, and `page` counts in pages of the reduced size.
  The order of holders can change when one is removed.
- **`balance_of_batch` pairs the two lists by position.** If one is longer, its
  extra entries are ignored.
- **The contract cannot be upgraded or paused.**

Events are in [docs/EVENTS.md](docs/EVENTS.md), error codes in
[`errors.rs`](contracts/permission55/src/errors.rs).

## Build and test

You need Rust (the version in `rust-toolchain.toml` installs itself through
`rustup`) and [stellar-cli](https://developers.stellar.org/docs/tools/cli).

```sh
cargo test --locked
stellar contract build --package permission55 --locked
```

## Verify a build

```sh
./scripts/verify-wasm.sh
```

rebuilds the contract and compares it with the published hash:

| | |
| --- | --- |
| SHA-256 | `94d2e132de909dcd4e78d3d944126eb5ec21e0166955eebf0845370f54db8614` |
| Size | 22,460 bytes |
| rustc | 1.97.1 |
| soroban-sdk | 27.0.5 |
| stellar-cli | 27.1.0 |

All of them matter, as does `Cargo.lock`: change one and the hash changes. To check a deployed contract, compare its wasm with the same hash:

```sh
stellar contract fetch --id <CONTRACT_ID> --network <NETWORK> -o deployed.wasm
shasum -a 256 deployed.wasm
```

## Deploy

The constructor takes the administrator's address.

```sh
P55=$(stellar contract deploy \
  --wasm target/wasm32v1-none/release/permission55.wasm \
  --source <DEPLOYER> --network testnet -- --admin <ADMIN_ADDRESS>)

# Appoint a minter, create a permission set, grant its Operator role.
# The first set has id 1, so Operator is 1007.
stellar contract invoke --id $P55 --source <ADMIN> --network testnet -- \
  set_minter --minter <MINTER_ADDRESS> --enabled true
stellar contract invoke --id $P55 --source <ADMIN> --network testnet -- \
  create_permission_set --name "my-token"
stellar contract invoke --id $P55 --source <MINTER> --network testnet -- \
  mint --minter <MINTER_ADDRESS> --to <ACCOUNT> --id 1007
```

## Audit

Permission55 was in scope of a security assessment of tokenforge's Waterfall
Distribution contracts by Veridise (24 August – 10 September 2026):
[report](https://veridise.com/audits-archive/company/tokenforge/waterfall-distribution-2026-09-10/).

The assessment reviewed an earlier revision of this code in tokenforge's
internal repository (commit `809af83`). One finding concerned Permission55:
V-TWFD-VUL-014 (low severity), one-step administrator rotation. It is fixed
here by the two-step transfer (`propose_admin`, `accept_admin`,
`cancel_admin_transfer`). The report identifies the reviewed code by commit,
not by wasm hash.

## Contributing and security

Issues and pull requests are welcome. Please report vulnerabilities privately, as
described in [SECURITY.md](SECURITY.md).

## Licence

Copyright 2026 tokenforge GmbH. Licensed under the
[Mozilla Public License 2.0](LICENSE.md).
