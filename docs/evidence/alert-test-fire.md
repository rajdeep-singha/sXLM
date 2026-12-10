# Alert Test Fire

One `[TEST]` message per alert rule, delivered to the Slack channel `#stellofi-alerts` by
`npm run alerts -- test-fire all` (`backend/src/monitor/cli.ts`). Test messages are marked as
delivery checks, so they cannot be mistaken for a live alert.

## Run of 2026-12-10, 13:29:08–13:29:10 UTC (all eight rules)

| Rule | Fires when | Delivery |
|---|---|---|
| `solvency` | Vault holds less XLM than share claims, queued withdrawals and fees | Slack HTTP 200 |
| `rate_fall` | sXLM exchange rate below the previous reading | Slack HTTP 200 |
| `ttl_low` | A contract instance or its code has under 7 days of TTL | Slack HTTP 200 |
| `keeper_silent` | No keeper transaction in 12 hours, or keeper balance under 2 XLM | Slack HTTP 200 |
| `keeper_call_failing` | One keeper call fails twice in a row while others succeed | Slack HTTP 200 |
| `utilisation_high` | Lending reserve utilisation above 85% | Slack HTTP 200 |
| `admin_activity` | Any operation signed by the admin account | Slack HTTP 200 |
| `withdrawal_stale` | A queued withdrawal unclaimed 30 days after unlock | Slack HTTP 200 |

Screenshot of the channel: `alert-test-fire.png` in this folder.

## Earlier run, 2026-11-30 14:19:47–14:19:49 UTC

The seven rules that existed then, each delivered once. The same channel shows a live
`utilisation_high` alert alongside them, raised by the monitor from mainnet data.

## Live alerts

Beyond test fires, the monitor raises real alerts from mainnet every 5 minutes. At the time of
writing two are active and correct: three withdrawals unclaimed for months (`withdrawal_stale`) and
lending utilisation above 85% (`utilisation_high`). `/health` on the backend lists active alerts.
