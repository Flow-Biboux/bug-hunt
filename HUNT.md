# Hunt sheet

For each program write 3 lines:
1. WHERE: file and line of the bug.
2. HOW: what an attacker sends to abuse it.
3. FIX: the smallest change that closes it.

## Rules
- One bug per program. Do not list style issues, missing tests or missing features.
- Ignore deploy-time races (who calls `initialize` first). They are out of scope.
- Using an AI is allowed and encouraged. Write which tool and which prompt you used.

## Scoring (per program, max 3 points)
- 1 point: you point at the right line.
- 1 point: you describe a realistic attack.
- 1 point: your fix is correct and does not change what the program does.

## Bonus
- +1 if your AI found it with no hint from you.
- +1 if your AI reported something that is NOT a bug (a false alarm) and you caught it.

| Program | Where | How | Fix | AI used | Points |
|---|---|---|---|---|---|
| 01_fee_config | | | | | |
| 02_loyalty_points | | | | | |
| 03_stake_pools | | | | | |
| 04_points_shop | | | | | |
| 05_membership | | | | | |
