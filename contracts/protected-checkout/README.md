# Pay3 protected checkout

The first milestone implements escrow for one merchant, one Stellar asset and one fixed offer. The contract holds the buyer's payment, releases it on explicit buyer authorization before the deadline, or returns it to the same buyer when anyone calls the timeout function after the deadline. Every state change emits an `OrderChanged` event.

## Build and test

Use Rust with the `wasm32v1-none` target and Stellar CLI 30.0.1 or newer. Run these commands from this directory.

```text
cargo test --locked --lib
stellar contract build
```

The host tests use a Stellar Asset Contract and cover token balances, buyer authorization, the deadline boundary and attempts to settle or open the same order twice.

## Testnet smoke test

The deployment uses native test XLM at 0.50 XLM per order, with a 30-second delivery window. [Contract](https://lab.stellar.org/r/testnet/contract/CDEWS4YHTWMKVZPXI7GMJ7XZLDPRTPHC6OMSAJCCZI2OE3OVUD2PVZZH)

- The first order moved 0.50 test XLM into escrow and released it to the merchant when the buyer accepted. [Merchant settlement](https://stellar.expert/explorer/testnet/tx/b7f88dd18c75633c486b8e1b5e693c6514b657cb17f29632b1c6e618a02d3790)
- The second order expired. The merchant submitted the timeout transaction and the contract returned 0.50 test XLM to the buyer. [Buyer refund](https://stellar.expert/explorer/testnet/tx/befa433b666df09944ed50a7fdc0999d7d5a690339b9d0e53ed96a82b47407aa)

## Contract flow

| Call | Authority | Result |
|---|---|---|
| `checkout(buyer, id)` | Buyer | Holds the fixed price and starts the offer's delivery window |
| `accept(buyer, id)` | Buyer before the deadline | Pays the configured merchant once |
| `refund_expired(buyer, id)` | Anyone at or after the deadline | Returns the payment to the recorded buyer once |
| `get_order(buyer, id)` | Public read | Returns the current status and deadline |

Order IDs are 32 bytes and scoped to a buyer. Amounts use the selected token's base units. A deployed instance fixes the offer in the constructor. The caller must submit a transaction to trigger a timeout. The contract extends the TTL of touched entries. Operators should maintain ledger-entry TTL and restore archived entries when needed.

## Pay3 integration

The current [Pay3 smart account](../smart-account/src/lib.rs) authorizes native XLM token transfers and rejects other invocation contexts. Use a separate buyer account for this contract's first smoke test. A protected Pay3 session needs explicit support for this checkout contract and asset, with the held amount counted against the session budget once.

The `accept` entry point is an explicit buyer-approved release for the escrow milestone. Before exposing protected checkout in the Pay3 app, require an on-chain ML-DSA verification and a ZK freshness proof on the settlement path. The signature and proof must bind to the same offer, buyer, order and quote commitment. Keep the quote and its private salt off-chain.
