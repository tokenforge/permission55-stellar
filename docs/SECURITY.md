# Security model

What the contract protects, what it leaves to you, and how to operate it.

## Trust

The contract has no protection against its own privileged keys. Choose and store
them accordingly.

| Key | If it is compromised | If it is lost |
| --- | --- | --- |
| Administrator | the attacker can appoint minters and burners and so control every role | no new minters or burners, and no new permission sets; existing ones keep working |
| Minter | the attacker can grant itself any role in any permission set | the administrator appoints another |
| Burner | the attacker can revoke any role in any permission set | the administrator appoints another |

**A minter is not limited to one permission set.** If contracts of different
parties share one deployment, every minter can act on all of them. Deploy a
separate instance where that is not acceptable.

**Four-eyes rules in your contract depend on the minter key.** If your contract
needs approval from two different roles, a minter can grant both to addresses it
controls. Checking that one address does not hold both roles does not prevent
this.

**Only use multisig accounts or equivalent custody** for the administrator and
minters in production.

## Guarantees

- **A role is exactly a balance above zero.** No list, registry or permission set
  gives an address any authority.
- **The list of holders matches the balances.** Both are updated by the same two
  internal functions, and a mint that cannot be recorded fails.
- **An administrator handover cannot be lost to a typo.** The new address has to
  call `accept_admin`. Until then the current administrator keeps every right and
  can cancel or propose another address.
- **The constructor runs once.** The network refuses direct calls to it.
- **The contract never calls another contract.**
- **Out-of-range input returns an error** instead of aborting. A permission set id
  too large to form a role id resolves to a role nobody is meant to hold.

## Behaviour that can surprise

| | |
| --- | --- |
| Removing a permission set revokes nothing | Addresses keep their roles until the role tokens are burned |
| Minting twice needs burning twice | Check `balance_of` after revoking |
| Everything is public | Anyone can read who holds a role, including whitelist and blacklist entries |
| Role ids are not validated on `mint` | A minter can mint an id of a permission set that does not exist yet |
| No global roles | A role always belongs to one set. The EVM version also accepts roles 1 to 9 without a set; this one does not |
| No upgrade and no pause | A fix means a new deployment |

## Limits

| | |
| --- | --- |
| Batch size | 50 addresses |
| Page size | 100 entries |
| Holders per role, registry entries per set | 100,000 each |
| Minters and burners | no fixed number; they share one ledger entry, which the network caps at 64 KiB |

## Keeping data alive

Soroban archives ledger entries that are not extended in time. The contract
extends entries to 175 days when they are used, once they are down to 145 days.

- **The administrator, minters and burners** stay alive as long as anyone calls
  the contract in a submitted transaction. Reads count too.
- **A balance** stays alive as long as it is read or changed that way.
- **Everything else needs upkeep:** roles of addresses that are never checked,
  their holder-list entries, permission set names and URIs.

An archived entry is not lost, but it has to be restored before a transaction can
use it.

To prevent that, submit these calls as transactions every three to four months.
A simulated call extends nothing.

1. `get_permission_set_ids`, then `get_permission_set` for each set
2. `get_holders` for each role id in use, through all pages
3. `balance_of_batch` for the holders returned
4. `total_supply` for each role id, `uri` where one is set, and `get_registry`
   where the registry is used
