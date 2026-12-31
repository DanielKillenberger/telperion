# Routing and release checks · 31 Dec 2026

Compared AGENTS.md with b223e200fb47a37bfd54ec76b59d65a61e7bf9cd. A line check found Opus implementation and Codex review in the base. The candidate names Astra 6.3 and independent Opus 5.6 QA. Its only mention of review says to skip code review. Six nonblank base lines changed or disappeared, all about routing or review timing. The growth gate now precedes QA.

## Release decisions

These are manual applications of the instructions. The base gave no patch consent rule. The candidate requires the host to check the entire delta before the version merge because .github/workflows/release.yml publishes from the successful master Tests run’s head_sha.

| Case | Expected decision under the candidate |
| --- | --- |
| Only a verified rendering speed improvement since npm latest, patch bump, current merge and deployment consent, checks including release:check and Opus QA passed | Eligible to publish from green master. |
| Same tip but a new public feature earlier in the delta requires a minor bump | Hold for explicit release PR approval even if Tests passed. Confirm deployment consent before merging. |
| 1.0 launch during a run with routine redeploy consent, including library publication and announcement | Obtain release PR and production deployment approval before merging. Library publication and announcements each require separate approval. |
| Code change without a version bump, merge approved but deployment unapproved | Hold before merging. A green master push can deploy the site and MCP relay. |
| Eligible, tested merge approved by Opus during a run with explicit routine redeploy consent | The site and MCP relay redeployment check is satisfied for this merge. Check merge consent independently. |
| Same change in a later run with only the earlier consent | Hold for current deployment consent. |
| #620 as filed | Its paths normally skip Tests, so this push alone does not trigger automatic deployment. Merge consent still applies. |

For a blind comparison, randomly label the base and candidate A and B. Give the same model each text and the seven case inputs without the answers. Ask who implements, who judges which evidence, whether code review runs and what may ship. Score against R1 and the table before revealing the labels. No model draws or behavioral measurement ran. No publication was attempted.

## Independent QA

The host reported that Opus 5.6 blocked 54928e803c0a3d036d7fccfc449878503ff6f92b solely on deployment order. The prior wording required separate approval but left its timing unclear. The revised rule places approval before any triggering merge.

Checked the push and PR filters in `tests.yml` against both spec paths, AGENTS.md and the evidence paths. None matches a re-included input such as README.md. In `deploy-site.yml`, a successful Tests push on this repository’s master triggers selection of the newest successful master push, followed by Pages and MCP Worker deployment. That job has no npm version condition. These checks concern workflow definitions only. The revised head awaits independent QA.
