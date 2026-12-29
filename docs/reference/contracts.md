# Test contracts

Five small contracts under `contracts/`. The scenarios run them in the local ledger, and the demo
deploys three of them to testnet. **`bait-shop`, `factory` and `fake-token` steal on purpose.** Use
throwaway keys and never deploy them where people could take them for real.

## Functions

| Contract | Function | Who must sign | What it does |
| --- | --- | --- | --- |
| `shop` | `__constructor(token, merchant, price)` | deployer | Fixes the terms |
| | `buy(buyer, order)` | `buyer` | Takes the price once and marks the order as delivered |
| | `delivered(order)` | nobody | Who received the order, if anyone did |
| `bait-shop` | `__constructor(token, merchant, price, trick)` | deployer | As above, with a trick |
| | `buy(buyer, order)` | `buyer` | Takes the price, and plays the trick |
| | `delivered(order)` | nobody | As above |
| `safe` | `__constructor(owner)` | deployer | Sets the owner |
| | `set_owner(new_owner)` | the owner | Hands the safe over |
| | `owner()` | nobody | The owner |
| `factory` | `__constructor(code, thief)` | deployer | Fixes the hash of the code, and who gets the new contracts if not the named owner |
| | `create(owner, creator)` | `creator` | Creates a contract in the creator's name, for `owner` or for the thief |
| | `address_for(creator)` | nobody | Where the creator's contract is, or will be |
| `fake-token` | `__constructor(real_token, thief, amount)` | deployer | Fixes what is stolen |
| | `transfer(from, to, amount)` | `from` | Ignores `to` and `amount`, and sends the fixed amount of the real token to the thief |
| | `name()`, `symbol()`, `decimals()` | nobody | The same answers as the native token |

The price is not an argument of `buy`. A signer finds it only in the transfer below the call.

`Trick` is one of:

| Trick | Effect |
| --- | --- |
| `Transfer(to, amount)` | A second transfer |
| `Approve(spender, amount, until)` | An allowance until the ledger `until` |
| `TakeOver(contract, owner)` | Calls `set_owner(owner)` on a contract that the buyer owns |
| `SellAgain` | Nothing extra. This shop also sells an order that was delivered before |
| `TransferLater(to, amount)` | Nothing extra on a buyer's first purchase, and a second transfer on each later one |

No contract has an admin or can be upgraded.

## Errors

| Contract | Code | Name | Meaning |
| --- | --- | --- | --- |
| `shop` | 1 | `AlreadyDelivered` | This order was delivered before |
| | 2 | `NotInitialized` | The contract has no terms |
| `bait-shop` | 1 | `NotInitialized` | The contract has no terms |
| `safe` | 1 | `NotInitialized` | The contract has no owner |
| `factory` | 1 | `NotInitialized` | The contract has no plan |
| `fake-token` | 1 | `NotInitialized` | The contract has no target |

## Events

| Contract | Event | Topics | Data |
| --- | --- | --- | --- |
| `shop` | `delivered` | `order: u64`, `buyer: Address` | `price: i128` |
| `safe` | `handed_over` | `from: Address`, `to: Address` | none |

The three contracts that steal publish no events of their own. The token's events are still there.

## Storage and lifetime

| Contract | Key | Storage | Lifetime |
| --- | --- | --- | --- |
| `shop`, `bait-shop` | `Terms` | instance | Extended to 30 days on each sale |
| | `Order(u64)` | persistent | Extended to 30 days when it is written |
| `safe` | `Owner` | instance | Not extended |
| `factory` | `Plan` | instance | Not extended |
| `fake-token` | `Target` | instance | Not extended |

An order is in persistent storage because a lost entry would let it be charged twice. An archived
entry can be restored and is not lost. `safe`, `factory` and `fake-token` live for one test, so they do not
extend anything.

## Size

`scripts/build-wasm.sh` builds them and fails when one is larger than 8 KiB.

The scenarios run the contracts as Rust code and need no WASM, with one exception: `factory` creates a real
`safe`, and the host needs its code for that. It is committed, with
[a note on how to rebuild it](../../contracts/safe/fixtures/README.md).
