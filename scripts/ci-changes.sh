#!/usr/bin/env bash
# CI 用（ci.yml 的 changes job）：判斷本次事件要不要跑 Rust 工作、scripts-e2e、依賴稽核。需要 fetch-depth: 0。
# 用法：EVENT=<github.event_name> REF=<github.ref> BEFORE=<github.event.before> HEAD_REF=<github.head_ref> bash scripts/ci-changes.sh
#   比較基準＝scripts/ci-diff-base.sh（push main＝最近實跑 cargo test 通過的祖先〔ci_tested_base.py〕；其他＝merge-base HEAD origin/main；workflow_dispatch／schedule＝空）。
# 輸出（設了 GITHUB_OUTPUT 時另寫入，並多寫 base=<比較基準或空>，lint 的 gitleaks／bash-lint 共用，不再各自查）：code=true|false、scripts=true|false、deps=true|false 各一行，之後是說明行（# 開頭）。
#   code   ：false＝基準以來只改 handoff/**、docs/**、tasks/**、**/*.md（oh-my-moda/crates/ 內的 .md 不算文件）。
#            build-test、lint 的 Rust 步驟、fmt、windows-build 以 if: 跳過實際工作，但 job 仍以 success 結束
#            （不用 workflow 層 paths-ignore：ci-result.sh／batch-done 要等得到 run；ci-result.sh 以「略過：只改文件」步驟判定 PASS）。
#   scripts：scripts/、.github/workflows/、.claude/skills/ 有變動；pr/<slug> 的 PR 一律 true（pr-land.sh 要求 scripts-e2e 實跑，2026-12-08）。
#   deps   ：任何 Cargo.toml／Cargo.lock 有變動。
#   一律 true（全跑）：沒有比較基準（workflow_dispatch、schedule、新分支無 merge-base、before 無效）、差異為空、
#            出版分支 release/v*、hotfix/v*（release-bin 與 release.sh 的 CI 判定要實際 build／test，code 一律 true）。
set -uo pipefail
cd "$(dirname "$0")/.." || { echo "code=true"; echo "scripts=true"; echo "deps=true"; echo "# 找不到 repo 目錄：全跑"; exit 0; }
out() { # <code> <scripts> <deps> <說明>
  printf 'code=%s\nscripts=%s\ndeps=%s\n' "$1" "$2" "$3"
  [ -n "${GITHUB_OUTPUT:-}" ] && printf 'code=%s\nscripts=%s\ndeps=%s\nbase=%s\n' "$1" "$2" "$3" "${base:-}" >> "$GITHUB_OUTPUT"
  echo "# $4"; exit 0; }
base=$(bash scripts/ci-diff-base.sh)   # stderr（ci_tested_base.py 的說明行）留在 job log
[ -n "$base" ] || out true true true "沒有比較基準（${EVENT:-?}）：全跑"
changed=$(git diff --name-only "$base" HEAD 2>/dev/null) || out true true true "git diff 失敗（基準 ${base:0:7}）：全跑"
[ -n "$changed" ] || out true true true "基準 ${base:0:7} 以來沒有差異：全跑"
printf '%s\n' "$changed" | head -20 | sed 's/^/# 變動：/'
docs_only() { grep -vE '^(handoff|docs|tasks)/|\.md$' <<<"$changed" | grep -q . && return 1
              grep -qE '^oh-my-moda/crates/' <<<"$changed" && return 1; return 0; }
code=true; docs_only && code=false
case "${REF:-}" in refs/heads/release/*|refs/heads/hotfix/*) code=true ;; esac
scripts=false; grep -qE '^(scripts/|\.github/workflows/|\.claude/skills/)' <<<"$changed" && scripts=true
[ "${EVENT:-}" = pull_request ] && [[ ${HEAD_REF:-} == pr/* ]] && scripts=true
deps=false; grep -qE '(^|/)Cargo\.(toml|lock)$' <<<"$changed" && deps=true
out "$code" "$scripts" "$deps" "基準 ${base:0:7}：$(grep -c . <<<"$changed") 個檔案變動$([ "$code" = false ] && echo "，只改文件（Rust 工作略過，job 仍 success）")"
