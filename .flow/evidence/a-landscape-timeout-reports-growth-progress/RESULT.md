# Desktop landscape timeout

On 31 Dec 2026, `node --test tests/browser/landscape-timeout.test.mjs` passed six Node fixtures. Simulated updates moved from 40 to 50 or stayed at 40 while applied and presented stayed at 36 and 32. The fixture checked a null update target alongside 500 total frames, zero mature trees, eight uploads and three skipped frames.

Missing and nonnumeric fields produced null. Rejected and stalled reads reported unavailable metrics without disclosing error text. The stalled case used a virtual clock. The fixtures checked exception identity and unchanged exit status on timeout. Other failures bypassed the diagnostic.

`node --check tests/browser/landscape.mjs` passed. The fixtures supply probe snapshots directly. Browser sampling, adapter handling and GPU performance were outside this run.
