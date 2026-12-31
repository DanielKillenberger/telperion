# Desktop landscape timeout

On 31 Dec 2026, `node --test tests/browser/landscape-timeout.test.mjs` passed six Node fixtures. Simulated updates moved from 40 to 50 or stayed at 40 while applied and presented stayed at 36 and 32. The fixture checked a null update target alongside 500 total frames, zero mature trees, eight uploads and three skipped frames.

Missing and nonnumeric fields produced null. Rejected and stalled reads reported unavailable metrics without disclosing error text. The stalled case used a virtual clock. The fixtures checked exception identity and unchanged exit status on timeout. Other failures bypassed the diagnostic.

`node --check tests/browser/landscape.mjs` passed. The fixtures supply probe snapshots directly. Browser sampling, adapter handling and GPU performance were outside this run.

## Outcome QA

On 31 Dec 2026, Opus 5.6 passed the harness outcome at `275933d8b60c897627ef89f4b0398dcd2f41ddc0` using the fixtures and source. QA did not run a live browser. Rendered fidelity and botanical accuracy do not apply to this diagnostic. The host closed the one-minute target lookup as recorded in the spec.
