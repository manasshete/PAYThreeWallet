<p align="center">
  <img src="docs/assets/pay3-banner.png" alt="Pay3" width="900">
</p>

<h1 align="center">Pay3</h1>

<p align="center"><strong>Give your AI agent a budget on Stellar.</strong></p>

<p align="center">
  Connect your wallet, fund a separate spending account, and decide what your agent can pay for.
</p>

<p align="center">
  <a href="https://paythreewallet.vercel.app"><strong>Open Pay3</strong></a> ·
  <a href="https://pay3.mintlify.site">Product docs</a> ·
  <a href="#protected-checkout">Testnet demo</a> ·
  <a href="#quick-start">Quick start</a>
</p>

<p align="center">
  <img alt="Stellar" src="https://img.shields.io/badge/Network-Stellar-6C4CF4?style=flat-square">
  <img alt="Soroban contracts" src="https://img.shields.io/badge/Contracts-Soroban-44328A?style=flat-square">
  <img alt="Model Context Protocol" src="https://img.shields.io/badge/Agent_tools-MCP-237A70?style=flat-square">
</p>

## What Pay3 does

1. **Fund an allowance.** Connect with Freighter and move a set amount into a dedicated allocation account.
2. **Set the rules.** Give the agent a revocable session with spending limits. Pay3 can allow a payment, require your approval, or reject it.
3. **Track the result.** Agents use MCP to check balances, pay recipients, and make supported paid API requests. Pay3 records the payment and its approval status.

| Capability | Where it stands |
| --- | --- |
| Wallet, allocation accounts, sessions, approvals, and transaction history | Existing Pay3 mainnet app |
| Soroban smart-account custody using Protocol 27 delegated authorization | Existing opt-in mainnet deployment |
| Protected checkout with escrow and timeout refunds | Verified on Stellar Testnet with separate test accounts |
| ML-DSA merchant signatures, ZK freshness proofs, and protected checkout in the Pay3 UI | Planned |

## Protected checkout

A buyer opens an order and the Soroban contract holds **0.50 test XLM**. If the buyer accepts before the **30-second deadline**, the contract pays the merchant. If the order expires, anyone can submit the timeout transaction and the contract returns the funds to the recorded buyer. Each order settles once.

<details open>
<summary>Animated checkout walkthrough</summary>

<p align="center">
  <img src="docs/assets/protected-checkout.gif" alt="A buyer opens an order. Soroban holds the funds in escrow. Buyer acceptance pays the merchant, while expiration returns the funds to the buyer." width="900">
</p>

</details>

| Verify on Stellar Testnet | Result |
| --- | --- |
| [Contract](https://lab.stellar.org/r/testnet/contract/CDEWS4YHTWMKVZPXI7GMJ7XZLDPRTPHC6OMSAJCCZI2OE3OVUD2PVZZH) | One fixed merchant, asset, price, and delivery window |
| [Buyer accepts](https://stellar.expert/explorer/testnet/tx/b7f88dd18c75633c486b8e1b5e693c6514b657cb17f29632b1c6e618a02d3790) | Merchant received 0.50 test XLM |
| [Order expires](https://stellar.expert/explorer/testnet/tx/befa433b666df09944ed50a7fdc0999d7d5a690339b9d0e53ed96a82b47407aa) | Buyer received 0.50 test XLM back |

The Testnet checkout currently releases funds on explicit buyer acceptance. The planned protected flow will verify an **ML-DSA-44 signature** over the merchant's order-specific commitment and a **ZK proof** of the committed quote's freshness before release. [Contract source, setup, and test coverage](contracts/protected-checkout/README.md)

## Architecture

```mermaid
flowchart LR
    Owner["Wallet owner"] --> Web["Pay3 dashboard"]
    Agent["AI agent"] --> MCP["Pay3 MCP"]
    Web --> API["Pay3 API"]
    MCP --> API
    API --> Policy["Session and payment policy"]
    Policy --> Stellar["Stellar mainnet"]
    Owner --> Test["Testnet buyer account"]
    Test --> Escrow["Protected checkout contract"]
    Escrow --> Asset["Stellar asset contract"]
```

The mainnet wallet defaults to a separate allocation account. The opt-in Soroban smart account currently allows native XLM transfers. The Testnet escrow demo uses separate buyer and merchant accounts while protected session authorization is being designed. [System design](docs/ARCHITECTURE.md) · [Smart-account setup](docs/SOROBAN_SETUP.md) · [Mainnet smart account](https://stellar.expert/explorer/public/contract/CAIIDPX4S3U7E66IAF4RHTVWBXIJOCEZC45Z546V3FLAUAYSFNOCT3OO)

| Directory | Responsibility |
| --- | --- |
| [`apps/web`](apps/web) | Next.js wallet and dashboard |
| [`apps/api`](apps/api) | Express API, authentication, policy decisions, hosted MCP and settlement |
| [`apps/mcp-server`](apps/mcp-server) | Local MCP transport |
| [`packages`](packages) | Shared database, session, policy, transaction and Stellar modules |
| [`contracts/smart-account`](contracts/smart-account) | Soroban delegated spending and session limits |
| [`contracts/protected-checkout`](contracts/protected-checkout) | Buyer escrow, merchant settlement, and timeout refunds |

## Quick start

### Pay3 wallet and API

Install dependencies with `npm ci`. Follow the [database setup](docs/DATABASE.md) for persistent local data and the [production guide](docs/PRODUCTION.md) for environment variables. Keep local secrets in ignored environment files.

```sh
npm run db:generate
npm run db:push
```

In separate terminals, run `npm run dev:api` and `npm run dev`. Open [localhost:3000](http://localhost:3000). The API uses [localhost:4000](http://localhost:4000) by default. See the [MCP guide](docs/MCP_SETUP.md) for Cursor, Claude Desktop and hosted setup.

### Protected checkout contract

From the repository root, run the following with Rust and Stellar CLI 30.0.1 or later installed.

```sh
cd contracts/protected-checkout
rustup target add wasm32v1-none
cargo test --locked --lib
stellar contract build
```

Run the contract tests with a local Soroban test host. Use Testnet accounts when deploying an experimental checkout. [Contract guide](contracts/protected-checkout/README.md)

## Project resources

| Explore | Links |
| --- | --- |
| Product | [Pay3 app](https://paythreewallet.vercel.app) · [API health](https://pay3-api.vercel.app/health) · [Plain-language guide](docs/WHAT_IS_PAY3.md) |
| Engineering | [Security](docs/SECURITY.md) · [Deployment](docs/PRODUCTION.md) · [Technical validation](docs/TECHNICAL_VALIDATION.md) |
| Demo | [Pitch deck](https://docs.google.com/presentation/d/1lIRI_BQ3Oz0NHWHPUerb9lBNeEy86r_FoH3Lmch54g8/edit?usp=sharing) · [Demo evidence](docs/pitch/proof/README.md) · [Interactive HTML guide](docs/readme.html) |
| Community | [@PAYThreeWallet](https://x.com/PAYThreeWallet) · [Project contact](mailto:pay3wallet@gmail.com) |
