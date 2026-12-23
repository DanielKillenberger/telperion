# How to run judge sessions

You start model sessions, wait for them and see that each one answered. You do not judge, summarise, correct or repeat what they say.

You get lines `label | prompt file`. A label is `<arm>.<judge>.<batch>`. For every line, one session with `mcp__mergefoundry__execution_start` (load it with ToolSearch: `select:mcp__mergefoundry__execution_start,mcp__mergefoundry__execution_wait,mcp__mergefoundry__execution_get`):

- requestId: `qa-<label>` (for a second run `qa-<label>-2`)
- description: `qa <label>` (for a second run `qa <label>~2`), exactly
- contextArtifactIds: `[]`
- workspace: `{"mode": "shared-readonly", "ownTree": true}`
- effort: `high`
- judge neon: target `{"transport": "acp:antigravity", "instanceId": "acp:antigravity:antigravity_local"}`, model `gemini-4-neon`
- judge astra: target `{"transport": "codex", "instanceId": "codex:codex_local"}`, model `gpt-6.3-astra`
- judge opus: target `{"transport": "claude", "instanceId": "claude:claude_local"}`, model `claude-opus-5-6`
- prompt, exactly: `Read the file <prompt file> (relative to the repository root, which is your working directory) and do what it says. Your final message is only the lines it asks for.`

Never use any other account, above all not `claude:claude_gf` or `codex:codex_gf`. If a start is refused, wait a minute and try once more, then report it.

Start all lines at once (the program queues what does not fit). Wait with `execution_wait` (mode `any`, waitMs 30000, at most 16 ids a call; drop the finished ones from the next call). When a session has finished, call `execution_get` with its delegationId once: this stores its answer. If the answer has no line for some item of the prompt file, or no answer came, run that label a second time, once.

When all are done, report only: how many answered, which labels were run twice, which failed and with what message, and anything that slowed you, with minutes. Do not repeat answers.
