# ⚡ Conviction Market

> Stake your belief, not just your bet.

## Overview

Conviction Market is a next-generation prediction market built on Solana where users don't just pick YES/NO — they express **how confident** they are. Instead of binary shares, users submit:

- 📊 **Probability** (1–99%) — their estimated likelihood of an outcome
- 💰 **Stake** — SOL backing their belief
- 🔥 **Conviction** (1–10) — how strongly they believe it

The market aggregates all positions into a single conviction-weighted probability:
```
P_final = Σ(probability_i × stake_i × conviction_i × accuracy_i) / Σ(stake_i × conviction_i × accuracy_i)
```

This produces sharper, more honest probability estimates than simple polling or equal-weight averaging. High-conviction, high-stake positions from historically accurate forecasters carry more weight.

## Live Deployment

- **Program ID:** `BPkCAwTEsg3GQ44RATkiZLWx5GT7kqsw2zuBiY4UuWcr`
- **Network:** Solana Devnet
- **IDL:** See `target/idl/conviction_market.json`

## Architecture
```
Frontend (Next.js + Wallet Adapter)
        ↓
Anchor Program (on-chain logic)
        ↓
Conviction Aggregator (stake × conviction × accuracy weighting)
        ↓
Market PDAs + Escrow PDAs (on-chain state)
        ↓
Resolution + Weighted Payout
```

## Program Instructions

| Instruction | Description |
|---|---|
| `create_market` | Creates a new prediction market with a question and resolution time |
| `submit_position` | Submits a probability + stake + conviction position, updates aggregate |
| `resolve_market` | Creator resolves the market with the true outcome |
| `claim_payout` | Winners claim their conviction-weighted share of the prize pool |

## Market Mechanism Design

### Position Weighting
Each position is weighted by:
```
weight = (stake_lamports / 1_000_000) × conviction × accuracy_score
```

### Aggregate Probability
```
aggregate = Σ(probability × weight) / Σ(weight)
```

### Payout
Winners receive a proportion of the total pool based on their weight relative to all winning positions. Losers forfeit their stake to the winners.

### Accuracy Score
Each user starts with a score of 50. After markets resolve, accuracy scores update on-chain — better forecasters gain influence in future markets, creating a reputation system.

## Resolution Strategy

Markets are currently resolved by the market creator. The resolution time is set at creation. For production, this would be replaced by:
- Switchboard oracle feeds for price-based markets
- DAO multisig for subjective markets
- DFlow/Kalshi API for tokenized real-world events

## Tech Stack

- **Solana** — blockchain
- **Anchor** — smart contract framework
- **Next.js** — frontend
- **Wallet Adapter** — Phantom wallet integration
- **Switchboard** — oracle infrastructure (integration ready)
- **DFlow/Kalshi** — prediction market data feeds

## Demo

[Watch the demo video](https://www.loom.com/share/2fee313d6f39496db0ee87277eb5d7d6)

## Setup Instructions

### Prerequisites
- Rust + Cargo
- Solana CLI 2.1+
- Anchor CLI 0.30+
- Node.js 20+
- Phantom wallet browser extension

### Install
```bash
git clone https://github.com/YOUR_USERNAME/conviction-market
cd conviction-market/conviction-market
```

### Build & Deploy
```bash
anchor build
anchor deploy --provider.cluster devnet
```

### Run Frontend
```bash
cd ../frontend
npm install
npm run dev
```

Open `http://localhost:3000`, connect Phantom wallet set to **Devnet**, and start trading.

### Get Devnet SOL

Visit [faucet.solana.com](https://faucet.solana.com) and paste your wallet address.


## Resources

- [Solana Docs](https://solana.com/docs)
- [Anchor Framework](https://www.anchor-lang.com)
- [DFlow Prediction Markets](https://solana.com/news/dflow-prediction-markets-api)
- [Kalshi](https://kalshi.com)
- [Switchboard Oracle](https://switchboard.xyz)
- [Pyth Network](https://pyth.network)