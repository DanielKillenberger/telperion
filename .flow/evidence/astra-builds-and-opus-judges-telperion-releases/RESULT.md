# Routing and release checks · 31 Dec 2026

Compared AGENTS.md with b223e200fb47a37bfd54ec76b59d65a61e7bf9cd. A line check found Opus implementation and Codex review in the base. The candidate names Astra 6.3 and independent Opus 5.6 QA. Its only mention of review says to skip code review. Six nonblank base lines changed or disappeared, all about routing or review timing. The growth gate now precedes QA.

## Release decisions

These are manual applications of the instructions. The base gave no patch consent rule. The candidate requires the host to check the entire delta before the version merge because .github/workflows/release.yml publishes from the successful master Tests run’s head_sha.

| Case | Expected decision under the candidate |
| --- | --- |
| Only a verified rendering speed improvement since npm latest, patch bump, current merge consent, checks including release:check and Opus QA passed | Eligible to publish from green master. |
| Same tip but a new public feature earlier in the delta requires a minor bump | Hold for explicit release PR approval even if Tests passed. |
| 1.0 launch with library publication, deployment and announcement | Require approval for that release PR and separately for each launch action. |

For a blind comparison, randomly label the base and candidate A and B. Give the same model each text and the three case inputs without the answers. Ask who implements, who judges which evidence, whether code review runs and what may ship. Score against R1 and the table before revealing the labels. No model draws or behavioral measurement ran. No publication was attempted.
