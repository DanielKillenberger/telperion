# Pull request format

The body tells the owner what changed, what proves it and where to look, in one screen. GitHub shows the diff; the spec holds the plan; the body repeats neither (owner, 2026-09-20). The reason: earlier PR bodies had grown to 12 to 57 KB before a three-criterion fix could open its PR (fn-72 friction, 2026-09-19).

## Procedure

Keep PR creation minimal: no cognitive-aid artifact, no mermaid diagrams, no generated `pr.html`.

Before staging evidence, follow [evidence-retention.md](evidence-retention.md): keep summaries and reusable verification sources; leave raw output in ignored storage.

1. Pre-flight: `gh auth status` passes, HEAD is ahead of the base (default `origin/master`), and `gh pr view --json state -q .state` is not `OPEN` for this branch.
2. Source the body directly from the spec in `.flow/specs/`, `git diff --stat <base>...HEAD`, and the spec's `.flow/evidence/<spec>/` summary, `FRICTION.md`, and QA verdict when they exist.
3. Write the body below to a scratch file. Title is the spec title verbatim.
4. `git push -u origin HEAD`, then `gh pr create --title … --body-file …`. Open as draft when required criteria remain open, deferred findings exist, or the run is unattended; explicit `--draft` / `--ready` wins.
5. Print the PR URL. Never merge without current consent.

## Stacked mode

When `gh stack view` run on the spec's branch lists a stack, the branch below it in that list is the base: pre-flight compares against `origin/<that branch>`, and the PR is opened with `gh pr create --base <that branch>`, never against master. The body's first line under Change names the stack's place: `Stack: <name> <n> of <m>, above <branch below>`. Nothing in this procedure merges. Each PR merges as soon as it is ready, bottom first, and the rest of the stack is rebased onto master (owner, 2026-09-26).

## Body

```
## Change
## Proof
## Look here
## Decisions
## Open
```

- **Change.** Two to four sentences: the behaviour before, the behaviour after, and what did not change.
- **Proof.** One line per criterion: `✅ <test or command>`, `⏳ claimed, not yet evidenced`, or `⚠️ uncovered`. Then one line for the commands that passed, with counts. Anything untested is said plainly, with the reason.
- **Look here.** The paths that deserve the owner's eyes, one reason each, drawn from the diff (churn, public exports, cross-module changes, security paths). The rest is safe to skim, and the section says so.
- **Decisions.** Key architectural decisions and trade-offs. Omitted when there are none. A trade-off against a design principle names the principle and the sanctioned exception it rests on (`docs/principles.md`), for example "one pipeline; the GPU executor". A shipped file that grew by more than the growth share in `scripts/artifact-budgets.json` is named here, or CI's package job fails.
- **Open.** Open items, deferred findings, the QA verdict, and the count and path of `FRICTION.md` entries. Omitted when empty.

A section with nothing to say is left out, never left as an empty heading.

## Two tiers

| | Small | Large |
|---|---|---|
| Applies when | under 200 changed lines and under 6 files | otherwise |
| Target, cap | 1,500 characters, 3,000 | 4,000 characters, 4,000 |
| Look here | at most 3 paths | at most 5 paths |
| File table | none | one flat table: path, +/−, one-phrase role |

Generated and mechanical files take one row together in the large tier's table. A body over its cap is cut, not spilled to a file.

## Guardrails

Every claim traces to observed code, diff, or test output. No invented paths, SHAs, or results; unknown is written as unknown. No raw diff content and no code snippets. A later review round edits the sections in place and never appends a second body.
