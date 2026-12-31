#!/usr/bin/env bash
# Offline replay of the workflow step. No checkout, credentials or deployment.
set -eu
workflow=.github/workflows/deploy-site.yml
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
sed -n '/^      - id: commit$/,/^      - uses: actions\/checkout/{
  /^        run: |$/,/^      - uses: actions\/checkout/{
    s/^          //p
  }
}' "$workflow" > "$scratch/select"
grep -Fq 'TRIGGER_SHA: ${{ github.event.workflow_run.head_sha }}' "$workflow"
grep -Fq 'ref: ${{ steps.commit.outputs.sha }}' "$workflow"
export GITHUB_REPOSITORY=DanielKillenberger/telperion GITHUB_OUTPUT="$scratch/output"
export GITHUB_EVENT_NAME=workflow_run RUNNER_TEMP="$scratch" GH_TOKEN=offline
old=dd3077c06db91a96282aeed7e34bff8e2b6a58dd
green=3979d8cb1e57cf12f86d863e6a6d9fe2eb4643dc
tip=3f2fa4c509f6bee7032af9d08276ae2aac233191
export TRIGGER_SHA=$green GITHUB_SHA=$tip
export history="$tip
$green
$old" changed=.flow/specs/open/example.md
export old green tip state=success
git() {
  case "$1" in
    clone) mkdir -p history ;;
    rev-list) echo "$history" ;;
    diff-tree) [[ $5 == "$tip" && $changed == .flow/specs/* ]] ;;
    *) return 1 ;;
  esac
}
gh() {
  case "$2" in
    *'status=success&per_page=1')
      echo '{"workflow_runs":[{"head_sha":"dd3077c06db91a96282aeed7e34bff8e2b6a58dd"}]}' | jq -r "$4" ;;
    *"head_sha=$tip"*) echo '{"total_count":0,"workflow_runs":[]}' ;;
    *"head_sha=$green"*)
      case "$state" in
        missing) echo '{"total_count":0,"workflow_runs":[]}' ;;
        stale) echo '{"total_count":1,"workflow_runs":[{"head_sha":"'"$old"'"}]}' ;;
        error) return 1 ;;
        *) jq -n --arg sha "$green" --arg state "$state" '{
          total_count:1, workflow_runs:[{head_sha:$sha,head_branch:"master",event:"push",
          head_repository:{full_name:env.GITHUB_REPOSITORY},status:"completed",
          conclusion:$state}]}' ;;
      esac ;;
    *) return 1 ;;
  esac
}
export -f git gh
cd "$scratch"
check() {
  : > "$GITHUB_OUTPUT"
  if bash -e select; then
    [[ $2 != refuse && $(cat "$GITHUB_OUTPUT") == "sha=$2" ]] ||
      { echo "FAIL $1 expected $2"; exit 1; }
  else
    [[ $2 == refuse && ! -s $GITHUB_OUTPUT ]] || { echo "FAIL $1"; exit 1; }
  fi
  echo "PASS $1"
}
check incident "$green"
TRIGGER_SHA=$old
check delayed-trigger "$green"
state=missing check missing refuse
state=stale check stale refuse
state=error check unavailable refuse
state=failure check failed-newer refuse
changed=src/code.ts check untested-tip refuse
history=$green check unrelated-trigger refuse
GITHUB_EVENT_NAME=workflow_dispatch check dispatch "$tip"
