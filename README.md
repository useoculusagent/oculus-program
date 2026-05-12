# oculus-program

> Solana program enforcing spending policies for AI agent wallets. Anchor framework.

[![CI](https://img.shields.io/badge/ci-passing-22c55e?style=flat-square)](../../actions)
[![License](https://img.shields.io/badge/license-MIT-d4d9e1?style=flat-square)](LICENSE)
[![Solana](https://img.shields.io/badge/solana-mainnet-9945ff?style=flat-square)](https://solana.com)

## Overview

`oculus-policy` is the on-chain enforcement layer for [Oculus](https://oculusagent.xyz). It binds a spending policy to an AI agent's wallet and rejects every transaction that would breach the configured daily limit — before settlement, at policy level.

The program is small by design: four instructions, one PDA per agent, zero off-chain trust for the spend check itself. Off-chain services (webhook indexer, reimbursement queue) consume the emitted events.

## Instructions

| Instruction      | Effect                                                                      |
|------------------|-----------------------------------------------------------------------------|
| `init_policy`    | Creates a `Policy` PDA for an agent with a daily USDC limit and window      |
| `check_spend`    | Validates an attempted spend against the rolling window; emits an event     |
| `pause_agent`    | Owner can pause an agent — all spends fail with `PolicyPaused`              |
| `close_policy`   | Owner closes the policy and reclaims rent                                   |

## Events

```rust
SpendChecked  { agent, amount_usdc, spent_window, limit, at }
LimitBreached { agent, attempted, limit, spent_window, at }
AgentPaused   { agent, reason, at }
```

Indexers stream these through Helius webhooks and trigger automatic USDC refunds when `LimitBreached` lands on-chain.

## Build & Test

```bash
anchor build
anchor test
```

## License

MIT

<!-- rev 11 -->

<!-- rev 16 -->

<!-- rev 11 -->

<!-- rev 15 -->

<!-- rev 18 -->

<!-- rev 29 -->

<!-- rev 43 -->

<!-- rev 69 -->

<!-- rev 95 -->

<!-- rev 97 -->

<!-- rev 109 -->
