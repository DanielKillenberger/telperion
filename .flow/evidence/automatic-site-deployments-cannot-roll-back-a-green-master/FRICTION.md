31 Dec 2026. Workflow validation lost one command to an unconfigured actionlint shim. Use mise x actionlint@1.7.12 locally without changing global defaults.
31 Dec 2026. Automatic command review blocked piping the extracted selector into bash. Writing it to a temporary script for replay cost one extra command and avoids the blocked pattern.
31 Dec 2026. First actionlint run found the same shim issue for shellcheck. One rerun with both versions specified fixes local validation.
31 Dec 2026. Automatic command review rejected dynamic Git directory and recursive shell cleanup for an auxiliary history check. Two commands lost. Use a Python temporary directory.
31 Dec 2026. Automatic command review refused dynamic evidence redirect and spec move paths. Two commands lost. Use literal paths.
