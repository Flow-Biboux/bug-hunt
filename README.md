# bug-hunt

Five small Anchor programs. Each one has exactly one bug. Your job: find it, say how
it can be abused, and fix it.

Part of "Solana for Vibe Coders #2: The Bugs Your AI Writes" (Superteam Thailand).

| Folder | What the program does |
|---|---|
| `programs/01_fee_config` | A fee config with an admin and a fee. |
| `programs/02_loyalty_points` | Users redeem loyalty points for SOL, at a published rate. |
| `programs/03_stake_pools` | Staking pools. Stake SOL, claim a payout. |
| `programs/04_points_shop` | A points shop. Buy points at a price. |
| `programs/05_membership` | Pay 0.1 SOL to activate a membership. |

## How to hunt

Pick ONE method per program, then compare:
1. Read it yourself (5 min per program is plenty, each is about 80 lines).
2. Ask your AI to audit it. Compare what it finds with what you found.
3. Run the `/vibe-audit` skill (biboux.com/vibe-audit) on the whole repo.

Rules and scoring: see `HUNT.md`.

## Build (optional, you do not need to build to find the bugs)

    anchor keys sync
    anchor build

The programs compile with Anchor 1.2.2.
