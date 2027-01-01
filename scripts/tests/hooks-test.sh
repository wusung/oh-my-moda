#!/usr/bin/env bash
# scripts/hooks/ 五支 Claude／moda hook 的沙盒測試：以假的 hook JSON（stdin）逐一斷言 allow／deny。
# 規則正本：.claude/skills/oh-my-moda-workflow/reference/guards.md「Claude／moda hooks」表。
# 隔離：hooks 與其 source 的 lib-roles.sh／lib-batch.sh 複製到 mktemp 假 repo，sed 把 /home/ubuntu/Workspace/oh-my-moda 改指向假 repo；
#       HOME、git 全域設定、herdr（假，回固定 tab／pane JSON）、rg（scripts/tests/fake-bin/rg，grep -P 模擬）都是假的；
#       HERDR_*、ANTHROPIC_BASE_URL、OMMD_* 先清空，每個案例以 env 明確帶入。不讀寫真 repo 的 docs/coordination、不依賴 git status；結尾檢查沙盒副本不含真 repo 路徑、被測來源檔內容不變。
# 判讀：exit 2 → deny；stdout JSON 的 hookSpecificOutput.permissionDecision=="deny"（PreToolUse）或 decision=="block"（Stop）→ deny；
#       exit 0 且無上述 → allow；其他 exit code 或無法解析 → error（一律算失敗）。
# 已知不符（KNOWN）：hook 行為與 guards.md 規則不符的斷言照「應有行為」寫，以 KNOWN 記錄、不算失敗；hook 修好後自動轉 PASS 並提示改成一般斷言。
# 用法：bash scripts/tests/hooks-test.sh        環境：SRC=<repo 根> 覆寫被測來源（預設本檔所在 repo）；HOOKS_TEST_KEEP=1 保留暫存目錄
# 相依：bash、git、jq、perl（lib-hook.sh 詞法正規化）、coreutils、GNU grep -P、sed、awk、python3（swe_facts.py；不需要 rg、herdr）
# 最後一行：E2E PASS <n> | E2E FAIL <失敗數>/<總數>；exit 0／1；前置中止印 ABORT、exit 2
set -u
abort() { echo "ABORT $*"; exit 2; }
SRC=${SRC:-$(cd "$(dirname "$0")/../.." && pwd)}
SRC=$(cd "$SRC" 2>/dev/null && pwd) || abort "SRC 不存在"
REAL=/home/ubuntu/Workspace/oh-my-moda
HOOKS=(git-guard herdr-prompt-guard ommd-run-guard path-typo-guard unexecuted-cmd-guard)
for t in bash git jq perl grep sed awk mktemp stat cat sort comm sha256sum python3; do command -v "$t" >/dev/null || abort "缺少相依工具 $t（PATH=$PATH）"; done
grep -qP '\d' <<<1 2>/dev/null || abort "grep 不支援 -P（需要 GNU grep＋PCRE）"
for h in "${HOOKS[@]}" lib-hook; do [ -f "$SRC/scripts/hooks/$h.sh" ] || abort "缺少 $SRC/scripts/hooks/$h.sh"; done
for s in lib-roles.sh lib-batch.sh py/pr_policy.py tests/fake-bin/rg tests/gen-transcript.pl; do [ -f "$SRC/scripts/$s" ] || abort "缺少 $SRC/scripts/$s"; done

# ── SAFE 基準：只讀被測來源檔；不讀寫真 repo 的 docs/coordination、不看 git status（其他 agent 同時寫入不影響本測試）──
src_sum() { (cd "$SRC/scripts" && cat hooks/*.sh lib-roles.sh lib-batch.sh py/pr_policy.py tests/fake-bin/rg | sha256sum); }
SAFE_SRC0=$(src_sum)

# ── 暫存環境 ────────────────────────────────────────────────────────────
T=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/ommd-hooks-test.XXXXXX") || abort "mktemp 失敗"
REALHOME=$HOME; GCG0_SET=${GIT_CONFIG_GLOBAL+1}; GCG0=${GIT_CONFIG_GLOBAL-}
restore_env() { export HOME=$REALHOME; if [ -n "$GCG0_SET" ]; then export GIT_CONFIG_GLOBAL=$GCG0; else unset GIT_CONFIG_GLOBAL; fi; }
cleanup() { restore_env; if [ -n "${HOOKS_TEST_KEEP:-}" ]; then echo "HOOKS_TEST_KEEP：保留 $T" >&2; else rm -rf "$T"; fi; }
trap cleanup EXIT
unset ANTHROPIC_BASE_URL OMMD_BASE_URL OMMD_AGENT_ROLE HERDR_PANE_ID HERDR_TAB_ID HERDR_WORKSPACE_ID HERDR_SOCKET_PATH HERDR_ENV HERDR_BIN_PATH
export HOME=$T/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$T/home/.gitconfig E_LOG=$T/log
mkdir -p "$HOME" "$E_LOG" "$T/bin" "$T/herdr"
printf '[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n' > "$GIT_CONFIG_GLOBAL"
R=$T/oh-my-moda; H=$R/scripts/hooks; WT=$R-wt/ZT-901-swe-5; LOGF=$R/docs/coordination/unexecuted-cmd.log
mkdir -p "$H"
for h in "${HOOKS[@]}" lib-hook; do sed "s#$REAL#$R#g" "$SRC/scripts/hooks/$h.sh" > "$H/$h.sh"; done
mkdir -p "$R/scripts/py"
for s in lib-roles.sh lib-batch.sh py/review_state.py py/proc_guard.py py/ommd_active.py py/backport_branch_guard.py py/blocker_backport.py py/inner_docs_guard.py py/pr_policy.py py/pr_lib.py py/swe_facts.py py/park_wait.py py/backlog.py py/close_marker.py py/swe_tab_label.py py/swe_slot.py py/task_ids.py py/dispatch_check.py; do sed "s#$REAL#$R#g" "$SRC/scripts/$s" > "$R/scripts/$s"; done
grep -rlF '/home/ubuntu/Workspace' "$R/scripts" && abort "複製的腳本仍指向真 repo（見上列檔案）"
# 假 herdr：只回 tab／pane 清單（$T/herdr/*.json），其他子指令回空結果；呼叫記到 $E_LOG/herdr.log
cat > "$T/bin/herdr" <<EOF
#!/usr/bin/env bash
printf '%s\n' "herdr \$*" >> "$E_LOG/herdr.log"
case "\${1:-} \${2:-}" in
  "tab list")  cat "$T/herdr/tabs.json" ;;
  "pane list") cat "$T/herdr/panes.json" ;;
  *) echo '{"result":{}}' ;;
esac
EOF
cp "$SRC/scripts/tests/fake-bin/rg" "$T/bin/rg-sim"
# rg 外層：lib-roles.sh swe_facts 用 `rg -l --max-depth 1 -g <glob> <樣式> <目錄>`（fake-bin/rg 不支援 -g／--max-depth）→ 以 grep -lP 對 <目錄>/<glob> 模擬；其餘交給 fake-bin/rg
cat > "$T/bin/rg" <<EOF
#!/usr/bin/env bash
if [ "\$#" -eq 7 ] && [ "\$1" = -l ] && [ "\$2" = --max-depth ] && [ "\$3" = 1 ] && [ "\$4" = -g ]; then
  printf 'rg %s\n' "\$*" >> "$E_LOG/rg.log"
  shopt -s nullglob; fs=("\$7"/\$5); [ \${#fs[@]} -gt 0 ] || exit 1
  exec grep -lP -e "\$6" -- "\${fs[@]}"
fi
exec "$T/bin/rg-sim" "\$@"
EOF
# 假 gh（park_wait.py 以 OMMD_PARK_GH 指定；hook 的 PATH 固定 /usr/bin 在前，不能靠 PATH 覆蓋）：gh pr view <N> … → $T/gh-state 中 <N> 的狀態
cat > "$T/bin/gh-park" <<EOF
#!/usr/bin/env bash
printf '%s\n' "gh \$*" >> "$E_LOG/gh.log"
awk -v n="\$3" '\$1==n{print \$2}' "$T/gh-state" 2>/dev/null
EOF
chmod +x "$T/bin"/*
export PATH=$T/bin:$PATH
# hook 固定 PATH=/usr/bin:/bin:<herdr 目錄>、jq 用 /usr/bin/jq（lib-hook.sh）；測試以 OMMD_HOOK_BIN 指向假 herdr、OMMD_HOOK_JQ 指向 PATH 上的 jq（可測 jq 1.7.1）
export OMMD_HOOK_BIN=$T/bin OMMD_HOOK_JQ
OMMD_HOOK_JQ=$(command -v jq)
[ "$(command -v herdr)" = "$T/bin/herdr" ] && [ "$(command -v rg)" = "$T/bin/rg" ] || abort "假 herdr／rg 沒有排在 PATH 最前"
set_tabs() { rm -f "$R/docs/coordination/.pump/swe-slot.json"; printf '%s\n' "$@" | jq -Rn '{result:{tabs:[inputs|split("=")|{tab_id:.[0],label:.[1],workspace_id:"wD"}]}}' > "$T/herdr/tabs.json"; }
DEFTABS=(wD:t1=lead wD:t2=pm wD:t5=swe-5 wD:t9=swe-ommd)
set_tabs "${DEFTABS[@]}"
jq -n '{result:{panes:[{pane_id:"wD:p90",tab_id:"wD:t9"},{pane_id:"wD:p91",tab_id:"wD:t9"},{pane_id:"wD:p50",tab_id:"wD:t5"},{pane_id:"wD:p77",tab_id:"wD:t7"}]}}' > "$T/herdr/panes.json"

# 假 repo：主 tree＋一個 swe worktree（ZT-901-swe-5，有未 commit 改動 → swe_facts 階段 dev）
g() { git -C "$R" "$@"; }
g init -q -b main 2>/dev/null || g init -q
mkdir -p "$R/oh-my-moda/crates/a/src" "$R/oh-my-moda/docs/requirements" "$R/docs/coordination" "$R/docs/releases" "$R/handoff"
echo 'fn main() {}' > "$R/oh-my-moda/crates/a/src/main.rs"; echo a > "$R/a.txt"
printf '| ID | 狀態 |\n|---|---|\n| SA-1 | Pending |\n' > "$R/oh-my-moda/docs/requirements/backlog.md"
echo '# plan' > "$R/docs/releases/next.md"
g add -A >/dev/null; g commit -qm base || abort "假 repo 初始 commit 失敗"
g worktree add -q -b ZT-901-swe-5 "$WT" main 2>/dev/null || abort "建立假 worktree 失敗"
echo dirty >> "$WT/a.txt"
printf '# 派工\n**Task ID:** ZT-901\n' > "$R/handoff/ZT-901-swe-5.md"
echo '# exists' > "$R/handoff/ZT-902-lead.md"
echo '12 wD:p77 2026-12-08' > "$R/docs/coordination/.review-started"
mkdir -p "$HOME/.local/state/oh-my-moda/release"

# ── 執行與判讀 ──────────────────────────────────────────────────────────
ON=(ANTHROPIC_BASE_URL=http://127.0.0.1:4000)   # 預設：moda 工作階段
BASE=("${ON[@]}")
OUT=""; ERR=""; RC=0; NPASS=0; NFAIL=0; NKNOWN=0; FAILS=(); KNOWNS=(); SEC=""
declare -A SP SF SK; ORDER=()
sec() { SEC=$1; ORDER+=("$1"); SP[$1]=0; SF[$1]=0; SK[$1]=0; echo "== $1"; }
run() { # <hook> <json> [VAR=val…]
  local h=$1 j=$2; shift 2
  OUT=$(printf '%s' "$j" | env "${BASE[@]}" "$@" bash "$H/$h.sh" 2>"$T/err"); RC=$?; ERR=$(cat "$T/err")
}
verdict() {
  [ "$RC" -eq 2 ] && { echo deny; return; }
  [ "$RC" -eq 0 ] || { echo "error(exit $RC)"; return; }
  [ -n "${OUT//[[:space:]]/}" ] || { echo allow; return; }
  jq -er 'if (.hookSpecificOutput.permissionDecision? == "deny") or (.decision? == "block") then "deny" else "allow" end' <<<"$OUT" 2>/dev/null || echo "error(stdout 非 JSON)"
}
reason() { jq -r '.hookSpecificOutput.permissionDecisionReason? // .reason? // empty' <<<"$OUT" 2>/dev/null; }
pass() { NPASS=$((NPASS+1)); SP[$SEC]=$((SP[$SEC]+1)); echo "  PASS $1"; }
fail() { NFAIL=$((NFAIL+1)); SF[$SEC]=$((SF[$SEC]+1)); FAILS+=("[$SEC] $1"); echo "  FAIL $1"
  { echo "exit=$RC"; [ -n "$OUT" ] && echo "stdout: $(head -c 400 <<<"$OUT")"; [ -n "$ERR" ] && echo "stderr: $(head -c 400 <<<"$ERR")"; } | sed 's/^/      | /'; }
# expect <allow|deny> <名稱> <hook> <json> [VAR=val…]
expect() { local want=$1 name=$2; shift 2; run "$@"; local v; v=$(verdict)
  if [ "$v" = "$want" ]; then pass "$want：$name"; else fail "$name（期望 $want，實得 $v）"; fi; }
# known：hook 與 guards.md 不符的已知問題。仍錯 → KNOWN（不算失敗）；已修好 → PASS 並提示改回 expect
known() { local want=$1 name=$2; shift 2; run "$@"; local v; v=$(verdict)
  if [ "$v" = "$want" ]; then pass "$want：$name（KNOWN 已修正，請改為 expect）"
  else NKNOWN=$((NKNOWN+1)); SK[$SEC]=$((SK[$SEC]+1)); KNOWNS+=("[$SEC] $name（應 $want，實得 $v）"); echo "  KNOWN $name（應 $want，實得 $v）"; fi; }
# 對上一個案例的擋下理由做內容斷言
why() { local name=$1 s=$2; if reason | grep -qF -- "$s"; then pass "理由含「$s」：$name"; else fail "理由應含「$s」：$name"; echo "      | reason: $(reason | head -c 300)"; fi; }
chk() { local name=$1; shift; if "$@"; then pass "$name"; else fail "$name"; fi; }
gate() { # <hook> <json>：deny 案例在非 moda 工作階段一律放行；OMMD_BASE_URL 也生效
  local h=$1 j=$2 sv=("${BASE[@]}")
  BASE=(); expect allow "未設定 ANTHROPIC_BASE_URL／OMMD_BASE_URL → 放行" "$h" "$j"
  BASE=(ANTHROPIC_BASE_URL=https://api.anthropic.com); expect allow "ANTHROPIC_BASE_URL 非 moda → 放行" "$h" "$j"
  BASE=(ANTHROPIC_BASE_URL=http://127.0.0.1:4000/); expect allow "ANTHROPIC_BASE_URL 多斜線（非精確值）→ 放行" "$h" "$j"
  BASE=(OMMD_BASE_URL=http://127.0.0.1:4000); expect deny "只設 OMMD_BASE_URL（ommd-moda）→ 生效" "$h" "$j"
  BASE=("${sv[@]}"); }
logn()  { local n; n=$(grep -c -- "$1" "$LOGF" 2>/dev/null); echo "${n:-0}"; }
lines() { local n; n=$(wc -l < "$LOGF" 2>/dev/null); echo "${n:-0}"; }

# hook JSON 產生器
bj()  { jq -cn --arg c "$1" --arg d "${2:-$R}" '{session_id:"s",hook_event_name:"PreToolUse",tool_name:"Bash",tool_input:{command:$c},cwd:$d}'; }
bjbg() { jq -cn --arg c "$1" --arg d "${2:-$R}" '{session_id:"s",hook_event_name:"PreToolUse",tool_name:"Bash",tool_input:{command:$c,run_in_background:true},cwd:$d}'; }
wj()  { jq -cn --arg t "$1" --arg p "$2" --arg d "${3:-$R}" '{session_id:"s",hook_event_name:"PreToolUse",tool_name:$t,tool_input:{file_path:$p,content:"x"},cwd:$d}'; }
nbj() { jq -cn --arg p "$1" '{session_id:"s",hook_event_name:"PreToolUse",tool_name:"NotebookEdit",tool_input:{notebook_path:$p,new_source:"x"},cwd:"/tmp"}'; }
GH=git-guard; HP=herdr-prompt-guard; OR=ommd-run-guard; PT=path-typo-guard; UC=unexecuted-cmd-guard

# ════════════════════════════════════════════════════════════════════════
sec git-guard
n0=$(logn 'DENY git')
W="$WT"   # 一般 worktree
# 任何位置
expect deny "gh pr merge" $GH "$(bj 'gh pr merge 12 --squash' "$W")"
expect deny "gh pr create" $GH "$(bj 'cd /tmp && gh pr create -t x' "$W")"
expect deny "gh api -X POST（遠端寫入）" $GH "$(bj 'gh api -X POST repos/a/b/pulls' "$W")"
expect allow "gh pr view／gh api GET（唯讀）" $GH "$(bj 'gh pr view 12 && gh api repos/a/b/pulls' "$W")"
# shellcheck disable=SC2088   # ~ 是送進 hook 的指令字面
expect deny "直接呼叫 ~/.cargo/bin/cargo" $GH "$(bj '~/.cargo/bin/cargo build' "$W")"
expect deny "改 CARGO_LIMIT" $GH "$(bj 'CARGO_LIMIT=9 cargo test' "$W")"
expect allow "PATH 上的 cargo" $GH "$(bj 'cargo check --workspace 2>&1 | tail -5' "$W")"
expect deny "自建 backport 分支（worktree add -b）" $GH "$(bj "git worktree add -b ZT-1-backport-v1.2.3 $R-wt/x main" "$W")"
expect deny "自建 backport 分支（checkout -b）" $GH "$(bj 'git checkout -b ZT-1-backport-v1.2.3' "$W")"
expect allow "backport-register.sh 建 backport 分支（腳本例外）" $GH "$(bj "bash $R/scripts/backport-register.sh ZT-1 1.2.3" "$W")"
expect allow "列出 backport 分支（branch --list）" $GH "$(bj "git branch --list '*-backport-v1*'" "$W")"
expect deny "自建 backport 分支（-C 加 worktree add -B、同段另有 --detach）" $GH "$(bj "git worktree add --detach $R-wt/y main && git -C $R worktree add -B ZT-1-backport-v1.2.3 $R-wt/x main" "$W")"
expect deny "自建 backport 分支（worktree add 只給路徑，以目錄名建分支）" $GH "$(bj "git worktree add $R-wt/ZT-1-backport-v1.2.3" "$W")"
expect deny "自建 backport 分支（switch -c、branch 建立）" $GH "$(bj 'git switch -c ZT-1-backport-v1.2.3 || git branch ZT-2-backport-v1.2.3 main' "$W")"
expect allow "誤擋（BACKPORT-pump-task-pr）：--detach worktree＋merge backport 分支" $GH "$(bj "git -C $R worktree add --detach $R-wt/stack ZT-0 && git -C $R-wt/stack merge --no-edit ZT-1-backport-v1.2.3" "$W")"
expect allow "--detach worktree 指向 backport 分支、刪 backport 分支" $GH "$(bj "git worktree add --detach $R-wt/v ZT-1-backport-v1.2.3; git branch -D ZT-1-backport-v1.2.3" "$W")"
expect deny "自建 backport 分支（分支名經變數，PR #610 review）" $GH "$(bj 'BR=ZT-1-backport-v1.2.3; git worktree add -b "$BR" /w/x main' "$W")"
why "分支名經變數" "backport 分支只由"
expect deny "自建 backport 分支（合併短旗標 -fb／-qc）" $GH "$(bj 'git worktree add -fb ZT-1-backport-v1.2.3 /w/x main || git switch -qc ZT-2-backport-v1.2.3' "$W")"
why "合併短旗標" "backport 分支只由"
expect allow "變數指向 backport 分支：--detach worktree＋merge" $GH "$(bj "BR=ZT-1-backport-v1.2.3; git worktree add --detach $R-wt/v main && git -C $R-wt/v merge \"\$BR\"" "$W")"
expect deny "設定 OMMD_PUSH_OK（含 git）" $GH "$(bj 'OMMD_PUSH_OK=1 git -C /tmp status' "$W")"
expect deny "設定 OMMD_PUSH_OK 後執行腳本（指令不含 git 字樣）" $GH "$(bj 'OMMD_PUSH_OK=1 bash scripts/x.sh' "$W")"
expect deny "export OMMD_RELEASE_TAG（不含 git 字樣）" $GH "$(bj 'export OMMD_RELEASE_TAG=1' "$W")"
# 繞過嘗試（2026-12-08 修正：旗標檢查移到 git 字樣過濾之前）
expect deny "繞過：env OMMD_BATCH_MERGE=1 bash …" $GH "$(bj 'env OMMD_BATCH_MERGE=1 bash scripts/x.sh' "$W")"
expect deny "繞過：declare -x OMMD_PUSH_OK=1" $GH "$(bj 'declare -x OMMD_PUSH_OK=1; bash scripts/x.sh' "$W")"
expect deny "繞過：先 read 再 export（無 =）" $GH "$(bj 'read OMMD_PUSH_OK <<<1; export OMMD_PUSH_OK; bash x.sh' "$W")"
expect deny "繞過：printf -v 設定" $GH "$(bj 'printf -v OMMD_RELEASE_TAG 1; export OMMD_RELEASE_TAG' "$W")"
expect deny "繞過：引號包住的 env 設定" $GH "$(bj "env 'OMMD_PUSH_OK=1' bash scripts/x.sh" "$W")"
expect deny "繞過：RELEASE_WRITER=1（release.sh 寫入模式）" $GH "$(bj 'RELEASE_WRITER=1 bash scripts/release.sh --lines' "$W")"
expect deny "繞過：GIT_CONFIG_KEY_0 注入 core.hooksPath（不含 git 字樣）" $GH "$(bj 'GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/dev/null bash x.sh' "$W")"
expect allow "正常呼叫出版腳本（腳本內部自設旗標不經 hook）" $GH "$(bj 'bash scripts/release.sh --lines && bash scripts/push-remote.sh --branch batch-1 --quiet' "$W")"
expect allow "只搜尋旗標名稱（不帶 =）" $GH "$(bj 'rg -n OMMD_PUSH_OK scripts/ && grep -c RELEASE_WRITER scripts/lib-release.sh' "$W")"
expect allow "乾淨環境跑測試（GIT_CONFIG_GLOBAL=/dev/null 不算注入）" $GH "$(bj 'env -i HOME=/tmp/h PATH=/usr/bin:/bin GIT_CONFIG_GLOBAL=/dev/null bash scripts/tests/hooks-test.sh | tail -1' "$W")"
expect deny "設定 OMMD_RELEASE_TAG" $GH "$(bj 'export OMMD_RELEASE_TAG=1; git tag v9' "$W")"
expect deny "git commit --no-verify" $GH "$(bj 'git commit --no-verify -m x' "$W")"
expect deny "git commit -n（短旗標）" $GH "$(bj 'git commit -an -m x' "$W")"
expect deny "改 core.hooksPath" $GH "$(bj 'git config core.hooksPath /dev/null' "$W")"
expect deny "git commit-tree" $GH "$(bj 'git commit-tree HEAD^{tree} -m x' "$W")"
expect deny "刪 release/v* 分支" $GH "$(bj 'git branch -D release/v1.2' "$W")"
expect allow "列出 release/v* 分支" $GH "$(bj "git branch --list 'release/v1*'" "$W")"
expect deny "git clean" $GH "$(bj 'git clean -fd' "$W")"
expect deny "git stash" $GH "$(bj 'git stash' "$W")"
expect deny "git fetch" $GH "$(bj 'git fetch' "$W")"
expect deny "git pull" $GH "$(bj 'git -C /tmp pull' "$W")"
expect deny "git push（任何位置）" $GH "$(bj 'git push' /tmp)"
expect deny "git update-ref" $GH "$(bj 'git update-ref refs/heads/x HEAD' "$W")"
expect deny "git read-tree（2026-12-06 繞過手法）" $GH "$(bj 'git read-tree -m -u HEAD feature' "$W")"
expect deny "git symbolic-ref" $GH "$(bj 'git symbolic-ref HEAD refs/heads/x' "$W")"
expect deny "origin/ 參照" $GH "$(bj 'git log origin/main' "$W")"
expect deny "從 develop 開 worktree" $GH "$(bj "git worktree add -b ZT-2-swe-6 $R-wt/ZT-2-swe-6 develop" "$W")"
expect deny "從 develop 開分支（checkout -b）" $GH "$(bj 'git checkout -b foo develop' "$W")"
expect deny "刪 tag" $GH "$(bj 'git tag -d v1.0.0' "$W")"
expect deny "覆寫 tag" $GH "$(bj 'git tag -f v1.0.0' "$W")"
expect deny "改 refs/heads/main" $GH "$(bj 'git branch x refs/heads/main && git log' "$W")"
expect deny "git reset --hard（worktree 也禁）" $GH "$(bj 'git reset --hard HEAD' "$W")"
expect deny "git branch -f" $GH "$(bj 'git branch -f main HEAD' "$W")"
expect deny "還原整個目錄 checkout -- ." $GH "$(bj 'git checkout -- .' "$W")"
expect deny "還原實際存在的目錄 restore <dir>" $GH "$(bj 'git restore oh-my-moda' "$R")"
expect allow "worktree 還原單一檔案" $GH "$(bj 'git checkout -- a.txt' "$W")"
expect allow "restore --staged ." $GH "$(bj 'git restore --staged .' "$W")"
expect allow "worktree 一般 commit／log／diff／add -A" $GH "$(bj 'git add -A && git commit -m "ZT-901 fix" && git log --oneline -3 && git diff' "$W")"
expect allow "worktree reset（非 --hard）" $GH "$(bj 'git reset HEAD~1' "$W")"
expect allow "引號內的危險字不算（commit 訊息）" $GH "$(bj 'git commit -m "do not git stash or git clean"' "$W")"
expect allow "非 git 指令" $GH "$(bj 'ls -la && cat a.txt' "$W")"
expect allow "repo 外的目錄 rebase" $GH "$(bj 'git rebase main' /tmp)"
# 主 working tree
expect deny "主 tree git switch" $GH "$(bj 'git switch feature' "$R")"
expect deny "主 tree checkout 切分支" $GH "$(bj 'git checkout feature' "$R")"
expect allow "主 tree checkout -- 指定檔案" $GH "$(bj 'git checkout -- a.txt' "$R")"
expect deny "主 tree rebase（cd 追蹤）" $GH "$(bj "cd $R && git rebase main" /tmp)"
expect deny "主 tree rebase（-C 指定）" $GH "$(bj "git -C $R rebase main" "$W")"
expect deny "主 tree reset（非 --hard 也禁）" $GH "$(bj 'git reset HEAD~1' "$R")"
expect deny "主 tree commit --amend" $GH "$(bj 'git commit --amend -m x -- a.txt' "$R")"
expect deny "主 tree commit 未以 -- 指定路徑" $GH "$(bj 'git commit -m x' "$R")"
expect allow "主 tree commit -- <自己的檔案>" $GH "$(bj "git -C $R commit -m x -- a.txt" /tmp)"
expect deny "主 tree commit -a" $GH "$(bj 'git commit -a -m x -- a.txt' "$R")"
expect deny "主 tree commit 程式碼（9fdbd920）" $GH "$(bj 'git commit -m x -- oh-my-moda/crates/a.rs' "$R")"; expect deny "主 tree commit scripts/（絕對路徑）" $GH "$(bj "git commit -m x -- $R/scripts/py/a.py" "$R")"
expect allow "主 tree commit qa 驗收檔（oh-my-moda/docs、tests/acceptance；2026-12-15 qa 被擋）" $GH "$(bj 'git commit -m x -- oh-my-moda/docs/acceptance/D-1.md oh-my-moda/tests/acceptance/D-1.sh' "$R")"; expect deny "主 tree commit oh-my-moda/tests/ 其他（非 acceptance）" $GH "$(bj 'git commit -m x -- oh-my-moda/docs/a.md oh-my-moda/tests/x.rs' "$R")"
expect allow "主 tree commit 交接單（絕對路徑含 repo 名）" $GH "$(bj "git commit -m x -- $R/handoff/a.md" "$R")"
expect deny "主 tree add -A" $GH "$(bj 'git add -A' "$R")"
expect deny "主 tree add ." $GH "$(bj 'git add .' "$R")"
expect allow "主 tree add 指定檔案" $GH "$(bj 'git add handoff/ZT-902-lead.md' "$R")"
expect deny "主 tree merge（非批次合入）" $GH "$(bj 'git merge feature' "$R")" HERDR_TAB_ID=wD:t5
expect allow "主 tree merge --abort" $GH "$(bj 'git merge --abort' "$R")"
expect allow "PM merge --ff-only changelog-*（角色例外）" $GH "$(bj 'git merge --ff-only changelog-abc123' "$R")" HERDR_TAB_ID=wD:t2
expect deny "非 PM merge --ff-only changelog-*" $GH "$(bj 'git merge --ff-only changelog-abc123' "$R")" HERDR_TAB_ID=wD:t1
expect deny "PM merge changelog 但沒有 --ff-only" $GH "$(bj 'git merge changelog-abc123' "$R")" HERDR_TAB_ID=wD:t2
set_tabs "${DEFTABS[@]}" wD:t8=rel-pm; expect allow "rel-pm merge --ff-only changelog-*（出版專用 PM，2026-12-13）" $GH "$(bj 'git merge --ff-only changelog-abc123' "$R")" HERDR_TAB_ID=wD:t8; set_tabs "${DEFTABS[@]}"
expect allow "主 tree 還原 backlog（guards.md 指定的復原指令）" $GH "$(bj "git -C $R restore --source=HEAD -- oh-my-moda/docs/requirements/backlog.md" /tmp)"
expect allow "主 tree 唯讀（status／log／worktree list）" $GH "$(bj 'git status && git log -1 && git worktree list' "$R")"
# develop／release worktree
expect deny "develop worktree commit" $GH "$(bj "git -C $R-wt/develop commit -m x" /tmp)"
expect allow "develop worktree log" $GH "$(bj "git -C $R-wt/develop log -1" /tmp)"
expect deny "release worktree cherry-pick" $GH "$(bj 'git cherry-pick abc' "$R-wt/release-v1.2")"
expect deny "release worktree 打 tag" $GH "$(bj 'git tag v1.2.0' "$R-wt/release-v1.2")"
expect allow "release worktree tag -l／status" $GH "$(bj 'git tag -l && git status' "$R-wt/release-v1.2")"
expect deny "hotfix worktree commit" $GH "$(bj 'git commit -m x' "$R-wt/hotfix-v1.2.1")"
# review tab
expect allow "review tab 唯讀 git（diff／log／worktree list／branch）" $GH "$(bj 'git diff main && git log -3 && git worktree list && git branch' "$W")" OMMD_AGENT_ROLE=review
expect deny "review tab git commit" $GH "$(bj 'git commit -m x' "$W")" OMMD_AGENT_ROLE=review
expect deny "review tab git worktree add" $GH "$(bj "git worktree add $R-wt/y main" "$W")" OMMD_AGENT_ROLE=review
expect deny "review tab git branch -D" $GH "$(bj 'git branch -D x' "$W")" OMMD_AGENT_ROLE=review
expect deny "review tab 執行 gh（唯讀也禁）" $GH "$(bj 'gh pr view 12' "$W")" OMMD_AGENT_ROLE=review
# ── 2026-12-08 審查：指令正規化（lib-hook.sh hook_lex）後再比對 ──
expect deny "正規化：\"git\" reset --hard" $GH "$(bj '"git" reset --hard' "$W")"
expect deny "正規化：g\\it stash" $GH "$(bj 'g\it stash' "$W")"
expect deny "正規化：gi\"\"t stash" $GH "$(bj 'gi""t stash' "$W")"
expect deny "正規化：\$'git' push origin main" $GH "$(bj "\$'git' push origin main" "$W")"
expect deny "正規化：\$'\\x67it' push（ANSI-C 跳脫）" $GH "$(bj "\$'\\x67it' push" "$W")"
expect deny "git -P reset --hard（大寫全域選項）" $GH "$(bj 'git -P reset --hard' "$W")"
expect deny "GIT_DIR=<主 tree> git rebase" $GH "$(bj "GIT_DIR=$R/.git git rebase x" /tmp)"
expect deny "export GIT_DIR 後 git reset（主 tree）" $GH "$(bj "export GIT_DIR=$R/.git; git reset HEAD~1" /tmp)"
expect deny "git --git-dir=<主 tree>/.git reset" $GH "$(bj "git --git-dir=$R/.git reset HEAD~1" /tmp)"
expect deny "pushd <主 tree> && git reset --hard" $GH "$(bj "pushd $R && git reset --hard" /tmp)"
expect deny "pushd <主 tree> && git reset（主 tree 限定規則）" $GH "$(bj "pushd $R && git reset HEAD~1" /tmp)"
expect deny "續行拆開 git 與子指令" $GH "$(bj $'git \\\n  stash' "$W")"
expect deny "sudo／xargs 包住 git" $GH "$(bj 'echo x | xargs git stash' "$W")"
expect allow "commit 訊息含危險字（heredoc）" $GH "$(bj $'git commit -F - -- a <<\'EOF\'\ngit stash; git reset --hard\nEOF' "$W")"
expect allow "# 註解內的危險字" $GH "$(bj 'git status # git stash' "$W")"
# ── 出版旗標：正規化後比對 NAME=；關鍵字＋名稱只認指令位置 ──
expect deny "旗標：env 'OMMD_PUSH_OK'=1" $GH "$(bj "env 'OMMD_PUSH_OK'=1 bash x.sh" "$W")"
expect deny "旗標：env \"OMMD_PUSH_OK\"=1" $GH "$(bj 'env "OMMD_PUSH_OK"=1 bash x.sh' "$W")"
expect deny "旗標：env OMMD_PUSH_\\OK=1" $GH "$(bj 'env OMMD_PUSH_\OK=1 bash x.sh' "$W")"
expect deny "旗標：env \$'OMMD_PUSH_OK'=1" $GH "$(bj "env \$'OMMD_PUSH_OK'=1 bash x.sh" "$W")"
expect deny "旗標：RELEASE_WRITE''R=1" $GH "$(bj "env RELEASE_WRITE''R=1 bash x.sh" "$W")"
expect deny "旗標：env -S \"OMMD_PUSH_OK=1 …\"" $GH "$(bj 'env -S "OMMD_PUSH_OK=1 bash x.sh"' "$W")"
expect deny "旗標：for GIT_CONFIG_COUNT in" $GH "$(bj 'for GIT_CONFIG_COUNT in 1; do bash x.sh; done' "$W")"
expect deny "旗標：GIT_CONFIG_GLOBAL=<非 /dev/null>" $GH "$(bj 'GIT_CONFIG_GLOBAL=/tmp/evil bash x.sh' "$W")"
expect deny "旗標：GIT_CONFIG_SYSTEM=" $GH "$(bj 'GIT_CONFIG_SYSTEM=/tmp/evil bash x.sh' "$W")"
expect allow "旗標誤擋：rg -n \"local.*RELEASE_WRITER\"" $GH "$(bj 'rg -n "local.*RELEASE_WRITER" scripts/' "$W")"
expect allow "旗標誤擋：rg \"export GIT_CONFIG_COUNT\"" $GH "$(bj 'rg "export GIT_CONFIG_COUNT" scripts/' "$W")"
expect allow "旗標誤擋：echo \"read the RELEASE_WRITER doc\"" $GH "$(bj 'echo "read the RELEASE_WRITER doc"' "$W")"
expect allow "旗標誤擋：[ \$RELEASE_WRITER = 1 ]" $GH "$(bj '[ $RELEASE_WRITER = 1 ] && echo y' "$W")"
expect allow "旗標誤擋：commit 訊息 heredoc 含 for RELEASE_WRITER" $GH "$(bj $'git commit -m "$(cat <<\'EOF\'\ndocs: for RELEASE_WRITER flag\nEOF\n)" -- a' "$W")"
expect allow "旗標誤擋：git log -S OMMD_PUSH_OK" $GH "$(bj 'git log -S OMMD_PUSH_OK' "$W")"
expect allow "旗標誤擋：git grep OMMD_PUSH_OK" $GH "$(bj 'git grep OMMD_PUSH_OK' "$W")"
expect allow "GIT_CONFIG_NOSYSTEM=1（只關掉設定）" $GH "$(bj 'GIT_CONFIG_NOSYSTEM=1 git status' "$W")"
# ── 2026-12-08 真實指令重播的誤擋與對應的應擋案例 ──
expect allow "重播 3916：sed 樣式內的 GIT_CONFIG_GLOBAL=/dev/null 文字（引號參數不算注入）" $GH "$(bj 'sed -i '"'"'44s|`GIT_CONFIG_GLOBAL=/dev/null`|x|'"'"' g.md' "$W")"
expect allow "引號參數內的旗標字樣：grep -n \"x OMMD_PUSH_OK=1\"" $GH "$(bj 'grep -n "x OMMD_PUSH_OK=1" scripts/' "$W")"
expect deny "應擋：sed 之後串 ; OMMD_PUSH_OK=1 bash x" $GH "$(bj 'sed -i s/a/b/ f; OMMD_PUSH_OK=1 bash x' "$W")"
expect deny "應擋：旗標設定放在純資料指令前（OMMD_PUSH_OK=1 printf x）" $GH "$(bj 'OMMD_PUSH_OK=1 printf x' "$W")"
expect deny "應擋：bash -c 字串內設定旗標" $GH "$(bj "bash -c 'echo; OMMD_PUSH_OK=1 bash x.sh'" "$W")"
expect deny "應擋：eval 字串內設定旗標" $GH "$(bj 'eval "echo; RELEASE_WRITER=1 bash x.sh"' "$W")"
expect deny "應擋：timeout 包 env 'OMMD_PUSH_OK=1'" $GH "$(bj "timeout 5 env 'OMMD_PUSH_OK=1' bash x.sh" "$W")"
expect deny "應擋：\$( ) 不切斷外層指令（git \$(echo) stash）" $GH "$(bj 'git $(echo) stash' "$W")"
expect deny "應擋：\$( ) 內的 git stash" $GH "$(bj 'echo $(git stash)' "$W")"
expect deny "應擋：反引號不切斷外層指令（git \`echo\` stash）" $GH "$(bj 'git `echo` stash' "$W")"
expect deny "應擋：case 模式清單之後的 git stash" $GH "$(bj 'case $x in lead|swe-*) git stash;; esac' "$W")"
expect deny "重播 12549：雙引號內反引號會執行（主 tree git commit 未指定檔案）" $GH "$(bj 'echo "請改為 `Bash(git commit -m *)` 再試"' "$R")"
# ── 停用 git hooks：大小寫不分、--no-v 縮寫、--config-env、include.path ──
expect deny "git -c core.HooksPath（大小寫）" $GH "$(bj 'git -c core.HooksPath=/dev/null commit -m x' "$W")"
expect deny "git commit --no-ver（縮寫）" $GH "$(bj 'git commit --no-ver -m x' "$W")"
expect deny "git --config-env=core.hooksPath=X" $GH "$(bj 'git --config-env=core.hooksPath=X commit -m x' "$W")"
expect deny "git -c include.path=（間接注入）" $GH "$(bj 'git -c include.path=/tmp/evil commit -m x' "$W")"
expect allow "git grep hooksPath（搜尋不算）" $GH "$(bj 'git grep hooksPath' "$W")"
# ── gh 白名單 ──
for cs in 'gh api -XPOST repos/a/b/pulls' 'gh api --method=PATCH repos/a/b' 'gh api --method put repos/a/b' 'gh api repos/a/b/issues -f title=x' 'gh api repos/a/b -Ftitle=x' \
          'gh api graphql -F q=x' 'gh api --input body.json repos/a/b' 'gh api -H "X-HTTP-Method-Override: DELETE" repos/a' 'gh workflow run ci.yml' 'gh run cancel 1' \
          'gh run rerun 1' 'gh run delete 1' 'gh pr ready 1' 'gh pr comment 1 -b x' 'gh pr edit 1 --title x' 'gh pr close 1' 'gh pr reopen 1' 'gh pr merge 1' 'gh pr create -t x' \
          'gh secret set X' 'gh secret list' 'gh release create v1' 'gh release upload v1 f' 'gh release edit v1' 'gh release delete v1' 'gh repo edit --visibility public' 'gh repo delete x' \
          'gh ruleset list' 'gh auth token' 'gh alias set x "pr merge"' 'env GH_TOKEN=x gh pr merge 1' '"gh" pr merge 1'; do
  expect deny "gh 寫入／非白名單：$cs" $GH "$(bj "$cs" "$W")"
done
for cs in 'gh pr view 12' 'gh pr list' 'gh pr status' 'gh pr diff 1' 'gh pr checks 1' 'gh run view 1' 'gh run list' 'gh run download 1' \
          'gh api repos/a/b/pulls' 'gh api -X GET repos/a/b' 'gh api --method=get repos/a/b --jq .x' 'gh -R a/b pr view 1' 'gh issue view 3' 'gh release view v1'; do
  expect allow "gh 唯讀：$cs" $GH "$(bj "$cs" "$W")"
done
# ── 擋下紀錄：類別、憑證遮蔽、換行 ──
n1=$(lines); expect deny "紀錄遮蔽：GH_TOKEN" $GH "$(bj $'GH_TOKEN=redactme gh pr merge 1\necho done' "$W")"
chk "紀錄有類別 git/gh" grep -q 'DENY git/gh | ' "$LOGF"
chk "紀錄不含 token 值" sh -c '! grep -q redactme "$1"' _ "$LOGF"
chk "紀錄 token 值遮成 ***、換行轉 ⏎" grep -qF 'GH_TOKEN=*** gh pr merge 1⏎echo done' "$LOGF"
expect deny "紀錄類別 flag" $GH "$(bj 'OMMD_PUSH_OK=1 bash x.sh' "$W")"
chk "紀錄有類別 git/flag" grep -q 'DENY git/flag | ' "$LOGF"
# ── PATH 固定：agent 的 PATH 前置假 jq 不影響 hook ──
mkdir -p "$T/evil"; printf '#!/bin/sh\necho "{}"\n' > "$T/evil/jq"; chmod +x "$T/evil/jq"
if [ -x /usr/bin/jq ]; then expect deny "PATH 前置假 jq 不影響 hook（固定 /usr/bin/jq）" $GH "$(bj 'git stash' "$W")" PATH="$T/evil:$PATH" OMMD_HOOK_JQ=
else pass "（略過：本機沒有 /usr/bin/jq）"; fi
chk "git 擋下紀錄寫到假 repo 的 unexecuted-cmd.log（DENY git）" [ "$(logn 'DENY git')" -gt "$n0" ]
# guards.md：「擋下紀錄在 docs/coordination/unexecuted-cmd.log」——gh／cargo／backport／review-gh／出版旗標（deny_json 路徑）也要各寫一行
for cs in "gh pr merge 1" "~/.cargo/bin/cargo build" "git checkout -b ZT-1-backport-v1.2.3" "OMMD_PUSH_OK=1 bash x.sh"; do
  n1=$(lines); expect deny "擋下：$cs" $GH "$(bj "$cs" "$W")"
  chk "擋下紀錄多一行（$cs）" [ "$(lines)" -eq $((n1+1)) ]
done
n1=$(lines); expect deny "review tab 執行 gh" $GH "$(bj 'gh pr view 1' "$W")" OMMD_AGENT_ROLE=review
chk "擋下紀錄多一行（review tab gh）" [ "$(lines)" -eq $((n1+1)) ]
n1=$(lines); expect allow "放行的指令不寫紀錄" $GH "$(bj 'gh pr view 1 && git log -1' "$W")"
chk "放行不寫擋下紀錄" [ "$(lines)" -eq "$n1" ]
gate $GH "$(bj 'git stash' "$W")"

# ════════════════════════════════════════════════════════════════════════
sec herdr-prompt-guard
n0=$(lines)
ME=HERDR_PANE_ID=wD:p50
expect allow "非 herdr 指令" $HP "$(bj 'ls')" $ME
expect deny "prompt 自己" $HP "$(bj "herdr agent prompt wD:p50 \"看 $R/handoff/ZT-902-lead.md\"")" $ME
expect allow "prompt 別人＋存在的交接單絕對路徑" $HP "$(bj "herdr agent prompt wD:pT \"Read $R/handoff/ZT-902-lead.md\"")" $ME
expect deny "交接單相對路徑" $HP "$(bj 'herdr agent prompt wD:pT "Read handoff/ZT-902-lead.md"')" $ME
expect deny "交接單絕對路徑但不存在" $HP "$(bj "herdr agent prompt wD:pT \"Read $R/handoff/ZT-999-nope.md\"")" $ME
# 派工單 Task ID／REQ 核對（dispatch_check.py；2026-12-20 SA-121／SA-122 把 REQ 編號當 Task ID）
printf '| ZT-930 | sa | x REQ：docs/requirements/sa/REQ-921-foo.md | Pending | M | lead | n |\n| ZT-921 | sa | y | Pending | M | lead | 依 REQ-912-bar.md |\n' >> "$R/oh-my-moda/docs/requirements/backlog.md"
for t in ZT-921-swe-7 ZT-930-swe-7 ZT-955-swe-7 ZT-921-swe-ommd ZT-921-lead; do printf '**Task ID:** %s\n**To:** %s\n**Steps:** Read %s/oh-my-moda/docs/requirements/sa/REQ-921-foo.md（REQ-921）\n' "${t%%-swe*}" "${t#ZT-9[0-9][0-9]-}" "$R" > "$R/handoff/$t.md"; done
expect deny "派工單 Task ID 用 REQ 編號（ZT-921 列記 REQ-912，單引用 REQ-921）" $HP "$(bj "herdr agent prompt wD:pT \"請執行 $R/handoff/ZT-921-swe-7.md\"")" $ME
why "REQ 不符提示正確 Task ID" "ZT-930"
expect allow "派工單 Task ID 與 REQ 相符" $HP "$(bj "herdr agent prompt wD:pT \"請執行 $R/handoff/ZT-930-swe-7.md\"")" $ME
expect deny "派工單 Task ID 不在 backlog" $HP "$(bj "herdr agent prompt wD:pT \"請執行 $R/handoff/ZT-955-swe-7.md\"")" $ME
why "不在 backlog" "不在 backlog"
expect deny "swe-ommd 派工（pane send-text）REQ 不符" $HP "$(bj "herdr pane send-text wD:p88 \"請執行 $R/handoff/ZT-921-swe-ommd.md\" && herdr pane send-keys wD:p88 enter")" $ME
expect allow "非派工單（To 非 swe）不核對" $HP "$(bj "herdr agent prompt wD:pT \"Read $R/handoff/ZT-921-lead.md\"")" $ME
expect deny "送 coordinator 一般進度" $HP "$(bj 'herdr agent prompt wD:p12 "SA-040 完成"')" $ME
expect allow "送 coordinator【回覆 coordinator】" $HP "$(bj 'herdr agent prompt wD:p12 "【回覆 coordinator】已查"')" $ME
expect allow "送 coordinator【上報使用者】" $HP "$(bj 'herdr agent prompt wD:p12 "【上報使用者】需要權限"')" $ME
expect deny "直接 herdr prompt 送 coordinator【版本更新】（須經 announce.py）" $HP "$(bj 'herdr agent prompt wD:p12 "【版本更新】ommd v1.2.0：新增 `--list-models` 旗標"')" $ME
why "【版本更新】指示改用 announce.py" "組字串送（changelog 的反引號"
why "【版本更新】附 announce.py 絕對路徑" "python3 -I $R/scripts/py/announce.py <tag>（先加 --dry-run"
expect deny "【版本更新】tag 加引號、前接其他指令" $HP "$(bj "cd /tmp && herdr agent prompt 'wD:p12' '【版本更新】v1.2.0'")" $ME
expect allow "經 announce.py 送【版本更新】（herdr 在子程序，hook 不觸發）" $HP "$(bj "python3 -I $R/scripts/py/announce.py v1.2.0")" $ME
expect allow "announce.py --dry-run" $HP "$(bj "python3 -I $R/scripts/py/announce.py v1.2.0 --dry-run --to wD:p12")" $ME
expect allow "未設 HERDR_PANE_ID 時不做 self 判斷" $HP "$(bj 'herdr agent prompt wD:p50 "hi"')"
expect deny "開 swe tab 非數字命名" $HP "$(bj "herdr tab create --workspace wD --label swe-foo --cwd $WT")" $ME
expect allow "開 swe-ommd tab（命名例外）" $HP "$(bj 'herdr tab create --workspace wD --label swe-ommd')" $ME
set_tabs wD:t1=lead wD:t2=pm wD:t5=swe-5 wD:t9=swe-ommd   # CAP＝2（2026-12-12 改 1（NIM 限流）、同日改 2、改回 1，2026-12-13 再改 2（使用者：「把 swe 改為2個。以免遇到類似問題」：單一 swe 卡住占滿名額））：swe=1 未達上限
expect allow "開 swe-<數字> tab 且未達上限（swe=1）" $HP "$(bj 'herdr tab create --workspace wD --label swe-7')" $ME
set_tabs "${DEFTABS[@]}"
expect allow "開常駐角色 tab（review）" $HP "$(bj 'herdr tab create --workspace wD --label review')" $ME
# tab 命名（2026-12-09：FIX-LOOP-TEST-FAILURES-001 tab 跑 swe 未被擋）
expect deny "tab create 非規定 label（FIX-LOOP-TEST-FAILURES-001）" $HP "$(bj 'herdr tab create --workspace wD --label FIX-LOOP-TEST-FAILURES-001 --cwd /tmp')" $ME
why "理由寫明命名規則" "swe-<數字>"
expect deny "tab create 非規定 label（review-3）" $HP "$(bj 'herdr tab create --workspace wD --label review-3')" $ME
expect deny "tab create 沒有 --label" $HP "$(bj 'herdr tab create --workspace wD --cwd /tmp')" $ME
expect deny "tab create 前有其他指令（cd x && herdr tab create）" $HP "$(bj 'cd /tmp && herdr  tab create --workspace wD --label=fix-1')" $ME
expect allow "tab create 常駐角色 platform" $HP "$(bj 'herdr tab create --workspace wD --label platform')" $ME
expect allow "tab create qa（qa-start.sh 的 label）" $HP "$(bj 'herdr tab create --workspace wD --label qa')" $ME
expect deny "tab rename 成非規定 label" $HP "$(bj 'herdr tab rename wD:t5 FIX-1')" $ME
expect deny "tab rename 成非數字 swe（swe-fix）" $HP "$(bj 'herdr tab rename wD:t5 swe-fix')" $ME
set_tabs wD:t1=lead wD:t2=pm wD:t3=x wD:t5=swe-5 wD:t9=swe-ommd
expect allow "tab rename 成 swe-<數字>（未達上限，swe=1）" $HP "$(bj 'herdr tab rename wD:t3 swe-9')" $ME
set_tabs wD:t1=lead wD:t2=pm wD:t3=x wD:t5=swe-5 wD:t6=swe-6 wD:t9=swe-ommd
expect deny "tab rename 成 swe-<數字>（已達上限 2/2）" $HP "$(bj 'herdr tab rename wD:t3 swe-9')" $ME
set_tabs "${DEFTABS[@]}"
expect deny "workspace create" $HP "$(bj 'herdr workspace create --label tmp --cwd /tmp')" $ME
set_tabs "${DEFTABS[@]}" wD:t7=FIX-LOOP-TEST-FAILURES-001
expect deny "pane run moda 在非規定命名的 tab" $HP "$(bj 'herdr pane run wD:p77 moda')" $ME
expect deny "pane send-text 啟動 claude 在非規定命名的 tab" $HP "$(bj 'herdr pane send-text wD:p77 "claude\n"')" $ME
expect deny "agent start 到非規定命名的 tab" $HP "$(bj 'herdr agent start swe-x --kind claude --pane wD:p77')" $ME
expect deny "pane run moda 到查不到的 pane" $HP "$(bj 'herdr pane run wD:p404 moda')" $ME
expect allow "pane run 非 agent 指令（ls）在非規定命名的 tab" $HP "$(bj 'herdr pane run wD:p77 "ls -la"')" $ME
expect allow "pane run moda 在 swe-5" $HP "$(bj 'herdr pane run wD:p50 moda')" $ME
expect deny "agent start 到 swe-5（swe 只能用 NIM）" $HP "$(bj 'herdr agent start swe-5 --kind claude --pane wD:p50')" $ME; why "理由指向 moda" "只能用 NIM"
for k in claude moda-opus "cd /x && claude --resume abc"; do expect deny "swe-5 以「$k」啟動" $HP "$(bj "herdr pane run wD:p50 \"$k\"")" $ME; why "理由指向 moda" "只能用 NIM"; done
expect allow "swe-5 以 moda --resume 啟動" $HP "$(bj 'herdr pane run wD:p50 "cd /home/x/.claude/y && moda --resume abc"')" $ME
set_tabs "${DEFTABS[@]}"
set_tabs wD:t1=lead wD:t5=swe-5 wD:t7=swe-x wD:t9=swe-ommd
echo 'not json' > "$T/herdr/tabs.json"   # PR #835 review：名額檢查故障（tab list 非 JSON）→ 擋下但不得說成排隊
expect deny "名額檢查失敗（tab list 非 JSON）時開 swe tab → 擋（fail-closed）" $HP "$(bj 'herdr tab create --workspace wD --label=swe-8')" $ME
why "故障理由寫名額檢查失敗、不是排隊" "名額檢查失敗"
if reason | grep -qF "排隊"; then fail "故障理由不得說成排隊"; else pass "故障理由不說排隊"; fi
set_tabs wD:t1=lead wD:t5=swe-5 wD:t7=swe-x wD:t9=swe-ommd
expect deny "swe 已達上限 2（非數字命名也算、swe-ommd 不算）時開 tab" $HP "$(bj 'herdr tab create --workspace wD --label=swe-8')" $ME
why "理由列出名額" "2/2"
set_tabs wD:t1=lead wD:t5=swe-5 wD:t9=swe-ommd
expect allow "swe=1（上限 2）時開 tab" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
# 名額預約（swe_slot.py，2026-12-26）：放行的呼叫在 tab 出現前就佔名額；被其他檢查擋下的不佔
set_tabs wD:t1=lead wD:t6=swe-6 wD:t9=swe-ommd
expect deny "編號撞號被擋（swe-6）" $HP "$(bj 'herdr tab create --workspace wD --label swe-6 --cwd /tmp')" $ME
expect allow "被擋的呼叫不佔名額，swe-8 可開" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
expect allow "同一 label 重試不重複計" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
expect deny "swe-8 尚未出現在清單，但已預約最後一個名額" $HP "$(bj 'herdr tab create --workspace wD --label swe-10')" $ME
why "理由列出名額" "2/2"
# 最後一個名額留給待派的 Redo（TLA+ ReserveKept）
cp "$R/oh-my-moda/docs/requirements/backlog.md" "$T/backlog.keep"
printf '| SA-77 | feature | x | Redo | High | lead | |\n' >> "$R/oh-my-moda/docs/requirements/backlog.md"
set_tabs wD:t1=lead wD:t6=swe-6 wD:t9=swe-ommd
expect deny "有 Redo 待派時不能開最後一個名額" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
why "理由列出保留的 Redo" "保留給待處理的 Redo SA-77"
set_tabs wD:t1=lead wD:t9=swe-ommd
expect allow "有 Redo 待派，但不是最後一個名額" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
# HOOK-redo-next-empty-cache：check_cap 快取行為（swe=1，上限 2，最後一格；backlog 有 SA-77 Redo）
set_tabs wD:t1=lead wD:t5=swe-5 wD:t9=swe-ommd
mkdir -p "$R/docs/coordination/.pump"
# 快取有效且為空（時間＋空值），不呼叫 redo_next → 允許開最後一格
printf '%s %s\n' "$(date +%s) " > "$R/docs/coordination/.pump/redo-next.ts"
expect allow "快取有效且為空，不呼叫 redo_next，允許開 tab" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
# 快取有效且有 Redo SA-77 → 擋下最後一格（保留給待處理 Redo）
printf '%s SA-77\n' "$(date +%s)" > "$R/docs/coordination/.pump/redo-next.ts"
expect deny "快取有效且有 Redo，擋下最後一個名額" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
why "理由列出保留的 Redo" "保留給待處理的 Redo SA-77"
cp "$T/backlog.keep" "$R/oh-my-moda/docs/requirements/backlog.md"
# 快取過期（時間超過 300 秒）→ 重算 redo_next，backlog 無 Redo → 允許
printf '%d ' "$(( $(date +%s) - 400 ))" > "$R/docs/coordination/.pump/redo-next.ts"
expect allow "快取過期，重算 redo_next，無 Redo，允許開 tab" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
rm -f "$R/docs/coordination/.pump/redo-next.ts"
# swe 編號撞號（2026-12-19：triage 手開 swe-20261768 撞 SA-089 的 tab／分支 → ORPHAN；scripts/py/swe_tab_label.py）
# swe 編號撞號（2026-12-19：triage 手開 swe-20261768 撞 SA-089 的 tab／分支 → ORPHAN；scripts/py/swe_tab_label.py）
set_tabs wD:t1=lead wD:t6=swe-6 wD:t9=swe-ommd
expect deny "tab create 編號與開著的 tab 相同（swe-6）" $HP "$(bj 'herdr tab create --workspace wD --label swe-6 --cwd /tmp')" $ME
why "撞號理由指向 swe-fix-start.sh" "swe-fix-start.sh"
expect deny "tab create 編號屬其他 worktree 的分支（ZT-901-swe-5），--cwd 不在該 worktree" $HP "$(bj 'herdr tab create --workspace wD --label swe-5 --cwd=/tmp')" $ME
why "撞號理由列出分支" "ZT-901-swe-5"
expect deny "tab create 編號屬分支、未指定 --cwd" $HP "$(bj 'herdr tab create --workspace wD --label swe-5')" $ME
expect allow "tab create 編號屬分支、--cwd 在該分支 worktree（lead 照 lifecycle §1 開工）" $HP "$(bj "herdr tab create --workspace wD --label swe-5 --cwd $WT/oh-my-moda")" $ME
set_tabs "${DEFTABS[@]}"
# 出版專用臨時 tab（使用者 2026-12-10：獨立資源、用完即關）：rel-swe-<數字>（上限 REL_CAP 2）、rel-triage／rel-pm（各 1）；與 swe 名額互不計入
set_tabs wD:t1=lead wD:t9=swe-ommd
expect deny "rel-tabs-on 不存在（預設停用，2026-12-14）時開 rel-swe tab" $HP "$(bj 'herdr tab create --workspace wD --label rel-swe-8')" $ME
why "理由指向一般 swe 名額" "rel-swe 臨時 tab 已停用"
mkdir -p "$R/docs/coordination/.pump"; touch "$R/docs/coordination/.pump/rel-tabs-on"   # 以下舊行為（出版資源獨立）測試需開啟旗標
set_tabs wD:t1=lead wD:t5=swe-5 wD:t6=swe-6 wD:t7=swe-7 wD:t9=swe-ommd
expect deny "swe 已滿（3 個，超過上限 2）時開 swe tab" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
expect allow "swe 已滿仍可開 rel-swe-8（rel-swe 名額獨立）" $HP "$(bj 'herdr tab create --workspace wD --label rel-swe-8')" $ME
expect allow "開 rel-triage（尚無）" $HP "$(bj 'herdr tab create --workspace wD --label rel-triage --cwd /tmp --no-focus')" $ME
expect allow "開 rel-pm（尚無）" $HP "$(bj 'herdr tab create --workspace wD --label rel-pm')" $ME
expect deny "rel-swe 非數字命名（rel-swe-fix）" $HP "$(bj 'herdr tab create --workspace wD --label rel-swe-fix')" $ME
set_tabs wD:t1=lead wD:t5=rel-swe-5 wD:t6=rel-swe-6 wD:t8=rel-triage wD:t9=swe-ommd
expect deny "rel-swe 已達上限 2/2 時開 rel-swe tab" $HP "$(bj 'herdr tab create --workspace wD --label rel-swe-8')" $ME
why "理由列出 rel-swe 名額" "rel-swe 已達上限 2/2"
expect allow "rel-swe 已滿 2/2 不影響功能 swe（swe=0）" $HP "$(bj 'herdr tab create --workspace wD --label swe-8')" $ME
expect deny "rel-triage 已存在時再開第二個" $HP "$(bj 'herdr tab create --workspace wD --label rel-triage')" $ME
why "理由指向 rel_start.py" "rel_start.py"
expect allow "pane run moda 在 rel-swe-5 tab" $HP "$(bj 'herdr pane run wD:p50 moda')" $ME
set_tabs "${DEFTABS[@]}"
rm -f "$R/docs/coordination/.pump/rel-tabs-on"
expect deny "在 swe-ommd 左 pane 啟動 moda" $HP "$(bj 'herdr pane run wD:p90 moda')" $ME
expect deny "在 swe-ommd 左 pane send-text claude" $HP "$(bj 'herdr pane send-text wD:p90 "claude"')" $ME
expect deny "agent start 到 swe-ommd 左 pane" $HP "$(bj 'herdr agent start wD:p90 codex')" $ME
expect allow "在 swe-ommd 左 pane 跑 ommd" $HP "$(bj 'herdr pane run wD:p90 "timeout 60 ommd -p hi 2>&1 | head -50"')" $ME
expect allow "在 swe-ommd 右 pane 跑 moda" $HP "$(bj 'herdr pane run wD:p91 moda')" $ME
expect deny "關閉未完工的 swe tab（swe_facts=dev：worktree 有未 commit 改動）" $HP "$(bj 'herdr tab close wD:t5')" $ME
why "理由含 Task ID 與階段" "ZT-901"
# 出版阻斷單搶佔／中斷 swe：半成品 diff 已存到 handoff/backup/<TaskID>/ 且比工作樹內最新修改還新 → 放行關 tab（2026-12-08）
mkdir -p "$R/handoff/backup/ZT-901"; git -C "$WT" diff > "$R/handoff/backup/ZT-901/ZT-901-swe-5.diff"
touch -d '-1 hour' "$R/handoff/backup/ZT-901/ZT-901-swe-5.diff"
expect deny "關 swe tab：備份 diff 比工作樹修改舊 → 仍擋" $HP "$(bj 'herdr tab close wD:t5')" $ME
rm -f "$R/handoff/backup/ZT-901/ZT-901-swe-5.diff"; touch "$R/handoff/backup/ZT-901/note.txt"
expect deny "關 swe tab：backup 目錄只有非 diff／patch 檔 → 仍擋" $HP "$(bj 'herdr tab close wD:t5')" $ME
git -C "$WT" diff > "$R/handoff/backup/ZT-901/ZT-901-swe-5.patch"; touch -d '+1 minute' "$R/handoff/backup/ZT-901/ZT-901-swe-5.patch"
expect allow "關 swe tab：handoff/backup/ZT-901/*.patch 比工作樹修改新 → 放行" $HP "$(bj 'herdr tab close wD:t5')" $ME
rm -rf "$R/handoff/backup"
expect deny "關 swe tab：移除備份後恢復擋下（對照）" $HP "$(bj 'herdr tab close wD:t5')" $ME
# 2026-12-09 審查 C4：搶佔對象可在 handoff、fix 階段（preempt_pick）→ 同 dev：有比工作樹（未 commit 改動與分支最新 commit）新的 backup 就放行
W6=$R-wt/ZT-903-swe-6; g worktree add -q -b ZT-903-swe-6 "$W6" main; echo c > "$W6/c6.txt"; git -C "$W6" add c6.txt; git -C "$W6" commit -qm "ZT-903: c6"
printf '# 派工\n**Task ID:** ZT-903\n' > "$R/handoff/ZT-903-swe-6.md"; touch -d '-2 hours' "$R/handoff/ZT-903-swe-6.md"
set_tabs "${DEFTABS[@]}" wD:t6=swe-6
expect deny "C4 關 swe tab（handoff 階段：有 commit、沒交合併單）、沒有備份 → 擋" $HP "$(bj 'herdr tab close wD:t6')" $ME
why "C4 理由含階段 handoff" "階段 handoff"
mkdir -p "$R/handoff/backup/ZT-903"; git -C "$W6" diff main > "$R/handoff/backup/ZT-903/ZT-903.diff"; touch -d '-1 hour' "$R/handoff/backup/ZT-903/ZT-903.diff"
expect deny "C4 handoff 階段：備份比分支最新 commit 舊 → 仍擋" $HP "$(bj 'herdr tab close wD:t6')" $ME
touch -d '+1 minute' "$R/handoff/backup/ZT-903/ZT-903.diff"
expect allow "C4 handoff 階段：備份比工作樹新 → 放行關 tab" $HP "$(bj 'herdr tab close wD:t6')" $ME
printf '# merge\n' > "$R/handoff/ZT-903-merge-platform.md"; touch -d '-30 minutes' "$R/handoff/ZT-903-merge-platform.md"; printf '# fail\n' > "$R/handoff/ZT-903-verify-fail.md"
rm -f "$R/handoff/backup/ZT-903/ZT-903.diff"
expect deny "C4 關 swe tab（fix 階段：批次驗證 FAIL 退回）、沒有備份 → 擋" $HP "$(bj 'herdr tab close wD:t6')" $ME
why "C4 理由含階段 fix" "階段 fix"
git -C "$W6" diff main > "$R/handoff/backup/ZT-903/ZT-903.patch"; touch -d '+1 minute' "$R/handoff/backup/ZT-903/ZT-903.patch"
expect allow "C4 fix 階段：備份比工作樹新 → 放行關 tab" $HP "$(bj 'herdr tab close wD:t6')" $ME
rm -rf "$R/handoff/backup" "$R/handoff/ZT-903-verify-fail.md"; touch "$R/handoff/ZT-903-merge-platform.md"   # PR 紀錄比派工單新、無退回、無備份 → swe_facts wait
expect allow "wait 階段（已開 task PR，無備份）→ 放行關 tab（同推進器規則 2，2026-12-20）" $HP "$(bj 'herdr tab close wD:t6')" $ME
rm -rf "$R/handoff/backup" "$R/handoff/ZT-903-"*.md; g worktree remove --force "$W6"; set_tabs "${DEFTABS[@]}"
W7=$R-wt/ZT-904-swe-7; g worktree add -q -b ZT-904-swe-7 "$W7" main; printf '# 派工\n**Task ID:** ZT-904\n\n## Reply\n結論：功能已在 main，無變更，請 Lead 裁決。\n' > "$R/handoff/ZT-904-swe-7.md"; set_tabs "${DEFTABS[@]}" wD:t7=swe-7
expect allow "decide 階段（swe 回報無變更、0 commit、無改動）→ 放行關 tab 釋放名額（2026-12-14）" $HP "$(bj 'herdr tab close wD:t7')" $ME; rm -f "$R/handoff/ZT-904-"*.md; g worktree remove --force "$W7"; set_tabs "${DEFTABS[@]}"
# SWE-hold（2026-12-26）：派工單 **停放（lead 裁決）：** → held 階段，不催、可關 tab 釋放名額（worktree 與未提交改動保留）
W8=$R-wt/ZT-907-swe-8; g worktree add -q -b ZT-907-swe-8 "$W8" main; echo h > "$W8/h.txt"; printf '# 派工\n**Task ID:** ZT-907\n\n## Reply\n\n**停放（lead 裁決）：** 2026-12-26 不開 PR\n' > "$R/handoff/ZT-907-swe-8.md"; set_tabs "${DEFTABS[@]}" wD:t8=swe-8
expect allow "held 階段（lead 裁決停放、有未提交改動）→ 放行關 tab 釋放名額（SWE-hold 2026-12-26）" $HP "$(bj 'herdr tab close wD:t8')" $ME; rm -f "$R/handoff/ZT-907-"*.md; g worktree remove --force --force "$W8"; set_tabs "${DEFTABS[@]}"
W10=$R-wt/ZT-905-backport-v0.9.0; g worktree add -q -b ZT-905-backport-v0.9.0 "$W10" main; echo b > "$W10/b.txt"; git -C "$W10" add b.txt; git -C "$W10" commit -qm "ZT-905: bp"; printf '# 派工\n**Task ID:** ZT-905-backport-v0.9.0\n\n## Reply\n' > "$R/handoff/ZT-905-backport-v0.9.0-swe-10.md"; touch -d '-2 hours' "$R/handoff/ZT-905-backport-v0.9.0-swe-10.md"; set_tabs "${DEFTABS[@]}" wD:t10=swe-10
expect deny "seal 階段（backport 有 commit、未封存）、沒有備份 → 擋（2026-12-22 PR-606）" $HP "$(bj 'herdr tab close wD:t10')" $ME; why "seal 理由引 \$fact（--seal）" "--seal ZT-905-backport-v0.9.0"; if reason | grep -qF merge-platform; then fail "seal 理由不得要求交合併單"; else pass "seal 理由不提合併單"; fi
mkdir -p "$R/handoff/backup/ZT-905-backport-v0.9.0"; git -C "$W10" diff main > "$R/handoff/backup/ZT-905-backport-v0.9.0/bp.diff"; touch -d '+1 minute' "$R/handoff/backup/ZT-905-backport-v0.9.0/bp.diff"
expect allow "seal 階段：備份比工作樹新 → 放行關 tab" $HP "$(bj 'herdr tab close wD:t10')" $ME; rm -rf "$R/handoff/backup" "$R/handoff/ZT-905-"*.md; g worktree remove --force "$W10"; set_tabs "${DEFTABS[@]}"
# PR-664 review：出版準備分支 prep/*（task_pr.py 拒絕）→ swe_facts prep；備份比照 seal 放行；完工出口＝無未提交改動且派工單 Reply 晚於最後 commit → wait 放行
W11=$R-wt/ZT-906-v0.9.0-prep; g worktree add -q -b prep/ZT-906-v0.9.0 "$W11" main; echo p > "$W11/p.txt"; git -C "$W11" add p.txt; git -C "$W11" commit -qm "ZT-906: prep"; printf '# 派工\n**Task ID:** ZT-906\n**分支：** prep/ZT-906-v0.9.0\n\n## Reply\n' > "$R/handoff/ZT-906-swe-11.md"; touch -d '-2 hours' "$R/handoff/ZT-906-swe-11.md"; set_tabs "${DEFTABS[@]}" wD:t11=swe-11
expect deny "prep 階段（出版準備分支有 commit、Reply 未寫）、沒有備份 → 擋" $HP "$(bj 'herdr tab close wD:t11')" $ME; why "prep 理由為出版準備分支專用訊息" "出版準備分支尚未完工（階段 prep）"; if reason | grep -qF merge-platform; then fail "prep 理由不得要求交合併單"; else pass "prep 理由不提合併單"; fi
mkdir -p "$R/handoff/backup/ZT-906"; git -C "$W11" diff main > "$R/handoff/backup/ZT-906/prep.diff"; touch -d '+1 minute' "$R/handoff/backup/ZT-906/prep.diff"
expect allow "prep 階段：備份比工作樹新 → 放行關 tab（同 seal）" $HP "$(bj 'herdr tab close wD:t11')" $ME; rm -rf "$R/handoff/backup"
printf '完成：commit p，驗收 ok\n' >> "$R/handoff/ZT-906-swe-11.md"; touch -d '-2 hours' "$R/handoff/ZT-906-swe-11.md"
expect deny "prep 階段：Reply 早於最後 commit → 仍擋" $HP "$(bj 'herdr tab close wD:t11')" $ME
touch -d '+1 minute' "$R/handoff/ZT-906-swe-11.md"
expect allow "prep 完工出口：無未提交改動、Reply 晚於最後 commit → wait 放行關 tab" $HP "$(bj 'herdr tab close wD:t11')" $ME; rm -f "$R/handoff/ZT-906-"*.md; g worktree remove --force "$W11"; g branch -D -q prep/ZT-906-v0.9.0; set_tabs "${DEFTABS[@]}"
# PR-664 review 第 2 輪：prep/* 0 個自有 commit、工作樹乾淨、Reply 已寫（收單／請裁決）→ 仍 prep 擋（不得當完工關 tab）
W12=$R-wt/ZT-907-v0.9.0-prep; g worktree add -q -b prep/ZT-907-v0.9.0 "$W12" main; printf '# 派工\n**Task ID:** ZT-907\n**分支：** prep/ZT-907-v0.9.0\n\n## Reply\n收單；請派工者裁決\n' > "$R/handoff/ZT-907-swe-12.md"; touch -d '+1 minute' "$R/handoff/ZT-907-swe-12.md"; set_tabs "${DEFTABS[@]}" wD:t12=swe-12
expect deny "prep 0 個自有 commit、Reply 已寫 → 仍擋（不判完工）" $HP "$(bj 'herdr tab close wD:t12')" $ME; why "prep 0 commit 理由寫尚無自有 commit" "尚無自有 commit"; rm -f "$R/handoff/ZT-907-"*.md; g worktree remove --force "$W12"; g branch -D -q prep/ZT-907-v0.9.0; set_tabs "${DEFTABS[@]}"
# PROC-park-waiting-swe（2026-12-24 D-194／swe-20262332 等 #736）：handoff 階段＋派工單「**等前置 PR：** #N」＋前置 PR OPEN＋worktree 乾淨＋沒有執行中程序 → 放行關 tab
W13=$R-wt/ZT-908-swe-13; g worktree add -q -b ZT-908-swe-13 "$W13" main; echo k > "$W13/k.txt"; git -C "$W13" add k.txt; git -C "$W13" commit -qm "ZT-908: k"; set_tabs "${DEFTABS[@]}" wD:t13=swe-13
PG=OMMD_PARK_GH=$T/bin/gh-park; echo '736 OPEN' > "$T/gh-state"
pt() { printf '# 派工\n**Task ID:** ZT-908\n%b\n## Reply\n' "$1" > "$R/handoff/ZT-908-swe-13.md"; touch -d '-2 hours' "$R/handoff/ZT-908-swe-13.md"; }
pt ''; expect deny "停放：handoff 階段、沒有「等前置 PR」標記 → 擋（現行規則）" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG; why "理由附停放核對結果" "沒有「**等前置 PR：** #N」標記"
pt '**等前置 PR：** #736\n'; expect allow "停放：標記＋前置 PR OPEN＋worktree 乾淨 → 放行關 tab" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG
chk "停放：hook 以假 gh 查前置 PR 狀態" grep -q 'gh pr view 736' "$E_LOG/gh.log"
pt '```\n**等前置 PR：** #736\n```\n'; expect deny "停放：標記寫在圍欄程式碼區塊內不算 → 擋" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG
pt '> **等前置 PR：** #736\n'; expect deny "停放：標記寫在引用內不算 → 擋" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG
pt '**等前置 PR：** #736\n'; echo '736 MERGED' > "$T/gh-state"; expect deny "停放：前置 PR 已合入 → 擋（交 lead 派工接續）" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG; why "理由寫前置 PR 狀態" "前置 PR #736 狀態 MERGED"
echo '736 CLOSED' > "$T/gh-state"; expect allow "停放：前置 PR 已關閉未合入＋worktree 乾淨 → 放行關 tab（同 OPEN，不催開 PR）" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG
echo '736 CLOSED' > "$T/gh-state"; echo u > "$W13/untracked.txt"; expect deny "停放：前置 PR CLOSED、worktree 有未追蹤檔 → 擋" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG; why "理由寫未提交改動" "未提交"
echo '736 OPEN' > "$T/gh-state"; expect deny "停放：worktree 有未提交（未追蹤）檔 → 擋" $HP "$(bj 'herdr tab close wD:t13')" $ME $PG; why "理由寫未提交改動" "未提交"
rm -f "$W13/untracked.txt" "$R/handoff/ZT-908-"*.md; g worktree remove --force "$W13"; set_tabs "${DEFTABS[@]}"
expect allow "關閉查無交接單／worktree 的 swe tab（unknown）" $HP "$(bj 'herdr tab close wD:t1')" $ME
set_tabs "${DEFTABS[@]}" wD:t8=swe-8
expect allow "關閉 swe tab：unknown（swe-8 無交接單）" $HP "$(bj 'herdr tab close "wD:t8"')" $ME
set_tabs "${DEFTABS[@]}"
chk "herdr 擋下紀錄寫到假 repo 的 unexecuted-cmd.log" [ "$(lines)" -gt "$n0" ]
gate $HP "$(bj 'herdr agent prompt wD:pT "Read handoff/ZT-902-lead.md"')"

# wD 的 Claude 工作階段（沒有 moda 標記）也套用防護；coordinator pane 與 wD 以外不受限（2026-12-31）
CC=(HERDR_WORKSPACE_ID=wD HERDR_PANE_ID=wD:p50 HERDR_TAB_ID=wD:t5); sv=("${BASE[@]}"); BASE=()
expect deny "wD Claude 工作階段：prompt 自己仍擋" $HP "$(bj 'herdr agent prompt wD:p50 hi')" "${CC[@]}"
expect deny "wD Claude 工作階段：git-guard 生效" $GH "$(bj 'git stash' "$WT")" "${CC[@]}"
expect allow "coordinator pane 不受限" $GH "$(bj 'git stash' "$WT")" HERDR_WORKSPACE_ID=wD HERDR_PANE_ID=wD:p12
expect allow "wD 以外的 workspace 不受限" $GH "$(bj 'git stash' "$WT")" HERDR_WORKSPACE_ID=w7 HERDR_PANE_ID=w7:p1
BASE=("${sv[@]}")
# agent-model 旗標：放行嚴格格式的 claude --model sonnet 啟動 swe
AM=$HOME/.local/state/oh-my-moda/agent-model
swe_run() { bj "herdr pane run wD:p50 \"$1\""; }
expect deny "沒有 agent-model 旗標：claude --model sonnet 啟動 swe" $HP "$(swe_run 'claude --model sonnet')" $ME
echo claude-sonnet-5-6 > "$AM"
expect allow "有旗標：claude --model sonnet" $HP "$(swe_run 'claude --model sonnet')" $ME
expect allow "有旗標：cd && claude --model sonnet --resume" $HP "$(swe_run 'cd /tmp/x && claude --model sonnet --resume ab12-cd')" $ME
for k in 'claude' 'claude --model opus' 'claude --model sonnet --model opus' 'claude --model sonnet --bare' 'env -u HERDR_PANE_ID claude --model sonnet' \
         'claude --model sonnet && claude' 'claude --model sonnet --settings x' 'moda-opus'; do
  expect deny "有旗標仍擋：$k" $HP "$(swe_run "$k")" $ME
done
rm -f "$AM"
# chat 分頁派工給 coordinator
set_tabs wD:t1=lead wD:t5=chat
expect allow "chat 分頁：【chat 派工】送 coordinator" $HP "$(bj 'herdr agent prompt wD:p12 "【chat 派工】查狀態"')" $ME
set_tabs "${DEFTABS[@]}"
expect deny "非 chat 分頁冒用【chat 派工】" $HP "$(bj 'herdr agent prompt wD:p12 "【chat 派工】查狀態"')" $ME

# ════════════════════════════════════════════════════════════════════════
sec ommd-run-guard
n0=$(logn 'DENY ommd-run')
expect deny "ommd 沒有 timeout" $OR "$(bj 'ommd -p hi 2>&1 | head -50')"
expect deny "有 timeout 沒有輸出上限" $OR "$(bj 'timeout 60 ommd -p hi')"
expect allow "timeout＋head（正確寫法）" $OR "$(bj 'timeout 60 ommd -p "hi" </dev/null 2>&1 | head -200')"
expect allow "timeout＋tail" $OR "$(bj 'timeout 30 ./target/debug/ommd -p hi 2>&1 | tail -20')"
expect allow "timeout＋grep -m" $OR "$(bj 'timeout 30 ommd -p hi 2>&1 | grep -m 5 ok')"
expect deny "run_in_background" $OR "$(bjbg 'timeout 60 ommd -p hi 2>&1 | head -50')"
expect deny "含路徑的 ommd 沒有 timeout" $OR "$(bj './target/debug/ommd --interactive')"
expect deny "printf 管線餵 ommd 沒有 timeout" $OR "$(bj 'printf "a\n" | ommd --interactive')"
expect deny "omd 別名" $OR "$(bj 'omd -p x')"
expect deny "env 前綴的 ommd" $OR "$(bj 'env FOO=1 ommd -p x')"
expect allow "rg／git 參數中的 ommd 不算執行" $OR "$(bj 'rg ommd src && git log --grep ommd')"
expect allow "非 ommd 指令" $OR "$(bj 'cargo check')"
expect deny "timeout 套在別的指令、ommd 本身沒有 timeout" $OR "$(bj 'timeout 5 true; ommd -p hi | head -5')"
expect deny "shell & 背景執行 ommd" $OR "$(bj 'timeout 60 ommd -p hi 2>&1 | head -50 &')"
why "理由指出背景執行" "背景"
# 過寬的 pkill／killall（2026-12-27：qa 的 pkill -f "ommd" 停掉工作中的 ommd 與回歸）；只把字串餵給 hook，不執行
for k in 'pkill -f "ommd" 2>/dev/null; sleep 1' 'pkill -9 ommd' 'killall ommd' 'sleep 1 && pkill -f "cargo test"' 'pkill claude' 'timeout 5 pkill -f python3' 'pkill -u ubuntu -f ommd' 'pkill -s KILL ommd' 'pkill -f "SA-051.sh"; pkill -f "omm."'; do
  expect deny "過寬：$k" $OR "$(bj "$k")"; why "理由要求只停自己啟動的程式" "只停自己啟動的程式"
done
for k in 'pkill -f "/w/ommd-sandbox/20261227-1/stub.py"' 'pkill -f "SA-051.sh"' 'pkill -P 1234 ommd' 'pkill -TERM -f "sleep 30117"' 'kill "$P"' 'rg "pkill -f ommd" src' 'pkill -f "cargo test -p oh-my-moda-cli --test d226"'; do
  expect allow "不過寬：$k" $OR "$(bj "$k")"
done
# 繞過嘗試（2026-12-08 修正：每個 ommd 呼叫各自要被 timeout 直接包住；背景一律擋）
expect deny "繞過：timeout 包住管線另一段（timeout 5 cat）" $OR "$(bj 'printf "a\n" | ommd --interactive | timeout 5 cat | head -5')"
why "理由指出 timeout 沒直接包住" "直接包住"
expect deny "繞過：第二個 ommd 沒有 timeout（&&）" $OR "$(bj 'timeout 30 ommd -p a | head && ommd -p b | head')"
expect deny "繞過：\$( ) 裡的 ommd 沒有 timeout" $OR "$(bj 'echo $(ommd -p x) | head; timeout 5 ommd x | head')"
expect deny "繞過：引號拆字 om\"\"md" $OR "$(bj 'om""md -p hi | head')"
expect deny "繞過：env -u X ommd（包裝指令）" $OR "$(bj 'env -u FOO ommd -p hi | head')"
expect deny "繞過：xargs ommd" $OR "$(bj 'echo x | xargs ommd -p | head')"
expect deny "繞過：timeout 0（不限時）" $OR "$(bj 'timeout 0 ommd -p hi | head')"
expect deny "繞過：timeout 超過 600 秒" $OR "$(bj 'timeout 1h ommd -p hi | head')"
expect deny "繞過：& 背景後 wait 讀檔" $OR "$(bj 'timeout 30 ommd -p hi 2>&1 | head -50 > o.txt & wait; cat o.txt')"
why "理由指出背景執行" "背景"
expect deny "繞過：nohup" $OR "$(bj 'nohup timeout 60 ommd -p hi 2>&1 | head -50')"
expect deny "繞過：setsid" $OR "$(bj 'setsid timeout 60 ommd -p hi | head')"
expect deny "繞過：disown" $OR "$(bj 'timeout 60 ommd -p hi 2>&1 | head -50; disown')"
expect allow "timeout 選項＋env 包裝（timeout -k 5 30s env X=1 ommd）" $OR "$(bj 'timeout -k 5 30s env X=1 ommd -p hi 2>&1 | head')"
expect allow "子 shell／{ } 內有 timeout" $OR "$(bj '(timeout 30 ommd -p a) 2>&1 | head; { timeout 9 ommd -p b; } 2>&1 | tail -3')"
expect allow "2>&1、|& 不算背景" $OR "$(bj 'timeout 30 ommd -p hi 2>&1 |& head')"
expect allow "command -v ommd（查詢不算執行）" $OR "$(bj 'command -v ommd && ls ommd.log')"
# ── 2026-12-08 審查：雙引號內 $( )、反引號、$'…'、brace／glob、timeout 選項、分離執行、逐條管線輸出上限、誤擋 ──
expect deny "雙引號內 \$(ommd …)（回歸）" $OR "$(bj 'echo "x $(ommd -p y)" | head')"
expect deny "反引號 \`omd …\`" $OR "$(bj 'echo `omd z` | head')"
expect deny "\$( ) 內有 timeout 但沒限制輸出" $OR "$(bj 'echo "x $(timeout 5 ommd -p y)" | head')"
expect allow "\$( ) 內有 timeout＋head" $OR "$(bj 'echo "x $(timeout 5 ommd -p y | head)"')"
expect deny "\$'ommd'" $OR "$(bj "\$'ommd' -p x | head")"
expect deny "brace {ommd,}" $OR "$(bj '{ommd,} -p x | head')"
expect deny "brace om{m,}d" $OR "$(bj 'om{m,}d -p x | head')"
expect deny "glob omm?" $OR "$(bj 'omm? -p x | head')"
expect deny "glob omm[d]" $OR "$(bj 'omm[d] -p x | head')"
expect deny "timeout -s USR1（不殺子程序）" $OR "$(bj 'timeout -s USR1 30 ommd -p x | head')"
expect deny "timeout --signal=CONT" $OR "$(bj 'timeout --signal=CONT 30 ommd -p x | head')"
expect deny "timeout --foreground" $OR "$(bj 'timeout --foreground 30 ommd -p x | head')"
# ── 2026-12-08 真實指令重播的誤擋與對應的應擋案例 ──
expect allow "重播 3664：for 清單裡 \$( ) 之後的 glob 不是指令" $OR "$(bj 'for f in $(cat x) scripts/git-hooks/*; do bash -n "$f"; done')"
expect allow "重播 3859：env 參數 \$( ) 之後的字不是新指令" $OR "$(bj 'env -i HOME=$(mktemp -d) TMPDIR=$(mktemp -d) PATH=/usr/bin:/bin bash t.sh | tail -1; for f in scripts/git-hooks/* scripts/tests/fake-bin/*; do :; done')"
expect allow "bash -c 字串內只提到 ommd（引號完整）" $OR "$(bj "timeout 30 bash -c 'echo \"\$X|ommd 使用問題|y\" >> f'")"
expect deny "重播 3143：引號提前結束，| ommd … 實際成為管線指令（應擋）" $OR "$(bj "timeout 30 bash -c 'echo \"'\$X|ommd 使用問題|cat'\"'")"
expect deny "應擋：scripts/*/ommd（glob 路徑最後一段是 ommd）" $OR "$(bj 'scripts/*/ommd -p x | head')"
expect deny "應擋：./ommd*" $OR "$(bj './ommd* -p x | head')"
expect allow "重播 5907：case 模式清單（swe-*、*）不是指令" $OR "$(bj 'while read -r t l; do case "$l" in lead|lead-2|swe-*|qa-*) ;; *) continue;; esac; echo "$l"; done')"
expect allow "重播 8580：case 模式 *.tmpl／*.md 不是指令" $OR "$(bj 'for f in $(ls); do case $f in *.tmpl) :;; *.md) bash -n "$f";; esac; done')"
expect deny "應擋：case 萬用模式 *) 之後的 ommd" $OR "$(bj 'case x in *) ommd -p y;; esac')"
expect deny "應擋：多行 case 第二個分支內的 ommd" $OR "$(bj $'case x in\n  a|b)\n    echo;;\n  *)\n    ommd -p y\n    ;;\nesac')"
expect deny "應擋：\$( ) 內的 ommd 沒有 timeout" $OR "$(bj 'X=$(ommd -p x | head)')"
expect deny "應擋：<( ) 內的 ommd 沒有 timeout" $OR "$(bj 'diff <(ommd -p x | head) y')"
expect allow "<( ) 內 timeout＋head" $OR "$(bj 'diff <(timeout 30 ommd -p x </dev/null 2>&1 | head) y')"
expect allow "timeout -s KILL／-s 9" $OR "$(bj 'timeout -s KILL 30 ommd -p a | head; timeout -s9 30 ommd -p b | head')"
expect deny "tmux 包住 ommd" $OR "$(bj 'tmux new -d "timeout 60 ommd -p hi | head"')"
expect deny "screen 包住 ommd" $OR "$(bj 'screen -dm timeout 60 ommd -p hi')"
expect deny "at 排程 ommd" $OR "$(bj 'echo "ommd -p" | at now')"
expect deny "batch 排程 ommd" $OR "$(bj 'echo "timeout 9 ommd -p x | head" | batch')"
expect deny "script 包住 ommd" $OR "$(bj 'script -qc "ommd -p x" /dev/null')"
expect deny "輸出導向檔案（>>，另一段有 head）" $OR "$(bj 'timeout 30 ommd -p hi >> /tmp/huge; ls | head')"
expect deny "stderr 導向檔案" $OR "$(bj 'timeout 30 ommd -p hi 2>/tmp/e | head')"
expect deny "管線最後不是 head（| cat > f）" $OR "$(bj 'timeout 30 ommd -p hi | cat > f')"
expect allow "stdout、stderr 都丟 /dev/null" $OR "$(bj 'timeout 30 ommd -p hi > /dev/null 2>&1; ls | head')"
expect allow "誤擋：續行 timeout 30 \\⏎ ommd" $OR "$(bj $'timeout 30 \\\n  ommd -p hi 2>&1 | head')"
expect allow "誤擋：heredoc 本文 fix(ommd)" $OR "$(bj $'git commit -F - -- a <<\'EOF\'\nfix(ommd): crash\nEOF')"
expect allow "誤擋：heredoc 本文 omd --help" $OR "$(bj $'cat > n.md <<EOF\nomd --help 不再卡住\nEOF')"
expect allow "誤擋：參數中的 a\\&b" $OR "$(bj 'timeout 30 ommd -p a\&b | head')"
expect allow "誤擋：註解中的 &" $OR "$(bj 'timeout 30 ommd -p hi | head # & c')"
expect allow "herdr pane run 字串內的 ommd（在別的 pane 執行）" $OR "$(bj 'herdr pane run wD:p90 "timeout 60 ommd -p hi 2>&1 | head -50"')"
# 效能：600 段一般指令與 600 段含 ommd
big=""; for ((i = 0; i < 600; i++)); do big+="timeout 5 ommd -p x | head; "; done
t0=$(date +%s%N); expect allow "600 段含 ommd 的指令" $OR "$(bj "$big")"; t1=$(date +%s%N)
OUT="$(( (t1 - t0) / 1000000 ))ms"; chk "600 段 < 3000ms（實測 $OUT；本機目標 < 1s，CI／高負載放寬）" [ $(( (t1 - t0) / 1000000 )) -lt 3000 ]
chk "ommd 擋下紀錄寫到假 repo（DENY ommd-run）" [ "$(logn 'DENY ommd-run')" -gt "$n0" ]
gate $OR "$(bj 'ommd -p hi')"

# ════════════════════════════════════════════════════════════════════════
sec path-typo-guard
n0=$(lines)
expect deny "Write 拼錯目錄 oh-my-odda" $PT "$(wj Write "$T/oh-my-odda/x.md")"
expect deny "Edit 拼錯目錄 oh-my-mdoa" $PT "$(wj Edit "$T/oh-my-mdoa/y.rs")"
expect deny "放錯層 oh-my-moda/handoff/" $PT "$(wj Write "$R/oh-my-moda/handoff/x.md")"
expect deny "相對路徑落在 oh-my-moda/handoff/（cwd=Rust workspace）" $PT "$(wj Write handoff/x.md "$R/oh-my-moda")"
expect deny "放錯層 oh-my-moda/docs/coordination/" $PT "$(wj Write "$R/oh-my-moda/docs/coordination/a.log")"
expect deny "根目錄 docs/requirements/" $PT "$(wj Write "$R/docs/requirements/backlog.md")"
expect deny "oh-my-moda/main.rs" $PT "$(wj Write "$R/oh-my-moda/main.rs")"
expect deny "NotebookEdit notebook_path 放錯層" $PT "$(nbj "$R/oh-my-moda/handoff/n.ipynb")"
expect deny "D-183 ommd Write 只送 path（放錯層）" $PT "$(jq -cn --arg p "$R/oh-my-moda/handoff/x.md" '{session_id:"s",hook_event_name:"PreToolUse",tool_name:"Write",tool_input:{path:$p,content:"x"},cwd:"/tmp"}')"
expect deny "D-183 ommd Edit 只送 path（放錯層）" $PT "$(jq -cn --arg p "$R/oh-my-moda/handoff/x.md" '{session_id:"s",hook_event_name:"PreToolUse",tool_name:"Edit",tool_input:{path:$p,old_string:"a",new_string:"b"},cwd:"/tmp"}')"
expect allow "正確位置 handoff/" $PT "$(wj Write "$R/handoff/ZT-903-lead.md")"
expect allow "正確位置 oh-my-moda/docs/requirements/backlog.md（Edit 工具＝允許的改法）" $PT "$(wj Edit "$R/oh-my-moda/docs/requirements/backlog.md")"
expect deny "Bash 重導向到放錯層" $PT "$(bj "echo x > $R/oh-my-moda/handoff/a.md")"
expect deny "Bash tee -a 相對路徑放錯層" $PT "$(bj 'echo x | tee -a docs/coordination/z.log' "$R/oh-my-moda")"
expect deny "sed -i 改 backlog.md" $PT "$(bj 'sed -i s/Pending/Done/ oh-my-moda/docs/requirements/backlog.md')"
why "backlog 指向 Edit 工具（codemod 已移除）" "只能用 Edit 工具修改"
expect deny "重導向附加 backlog.md" $PT "$(bj 'env >> oh-my-moda/docs/requirements/backlog.md')"
expect deny "cp 覆蓋 backlog.md" $PT "$(bj 'cp /tmp/b oh-my-moda/docs/requirements/backlog.md')"
expect deny "python open() 寫 backlog.md" $PT "$(bj "python3 -c \"open('oh-my-moda/docs/requirements/backlog.md','w').write('')\"")"
expect allow "讀 backlog.md" $PT "$(bj 'cat oh-my-moda/docs/requirements/backlog.md | head')"
expect allow "搜尋字串含 -rm- 不是指令" $PT "$(bj "rg -n 'NEW-config-test-rm-guard' $R/oh-my-moda/docs/requirements/backlog.md | cut -c1-900")"
expect allow "名稱含 -cp、-tee- 不是指令" $PT "$(bj "rg -n 'a-cp b-tee-c' oh-my-moda/docs/requirements/backlog.md")"
expect deny "rm backlog.md" $PT "$(bj 'rm oh-my-moda/docs/requirements/backlog.md')"
expect deny "/bin/mv 覆蓋 backlog.md" $PT "$(bj '/bin/mv /tmp/b oh-my-moda/docs/requirements/backlog.md')"
expect deny "bash -c 內的 tee backlog.md" $PT "$(bj "bash -c 'tee oh-my-moda/docs/requirements/backlog.md </dev/null'")"
expect allow "git restore backlog.md（guards.md 指定復原）" $PT "$(bj "git -C $R restore --source=HEAD -- oh-my-moda/docs/requirements/backlog.md")"
expect deny "shell 寫 docs/releases/next.md" $PT "$(bj 'echo x >> docs/releases/next.md')"
expect deny "touch 出版狀態目錄" $PT "$(bj 'touch ~/.local/state/oh-my-moda/release/hold')"
expect allow "release-plan.sh 改 next.md（腳本例外）" $PT "$(bj "bash $R/scripts/release-plan.sh --exclude ZT-1")"
expect allow "讀 next.md／列出狀態目錄" $PT "$(bj 'cat docs/releases/next.md; ls ~/.local/state/oh-my-moda/release/')"
expect deny "非 review 角色 shell 寫 review 單" $PT "$(bj 'echo PASS > handoff/PR-3-review.md')"
expect deny "非 review 角色 rm review 單" $PT "$(bj 'rm handoff/PR-3-review.md')"
expect allow "讀 review 單" $PT "$(bj 'cat handoff/PR-3-review.md')"
expect deny "非 review 角色以 python open() 寫 review 單" $PT "$(bj "python3 -I - <<'PY'
open(\"handoff/PR-3-review.md\", \"w\").write(\"PASS\")
PY")"
expect deny "以 python open() 寫 docs/releases/next.md" $PT "$(bj "python3 -I - <<'PY'
open(\"docs/releases/next.md\", \"w\").write(\"x\")
PY")"
expect allow "Python 內文提到 review 單／next.md（open() 第一個參數不是它）" $PT "$(bj "python3 -I - <<'PY'
open(\"/tmp/a.md\", \"w\").write(\"見 handoff/PR-3-review.md 與 docs/releases/next.md\")
PY")"
expect allow "Python 內文提到 backlog.md（open() 第一個參數不是它）" $PT "$(bj "python3 -I - <<'PY'
open(\"/tmp/b.md\", \"w\").write(\"改 oh-my-moda/docs/requirements/backlog.md 前先讀\")
PY")"
expect allow "codemod 已移除：Replace(…) 不再當成寫檔（backlog 走 Edit 工具）" $PT "$(bj "python3 -I - <<'PY'
Replace(\"oh-my-moda/docs/requirements/backlog.md\", \"a\", \"b\")
PY")"
expect deny "open() 第一個參數是 backlog.md" $PT "$(bj "python3 -c \"open('oh-my-moda/docs/requirements/backlog.md','a')\"")"
expect allow "review 角色不受 review 單 shell 規則限制" $PT "$(bj 'echo PASS > handoff/PR-3-review.md')" OMMD_AGENT_ROLE=review
expect deny "mkdir 拼錯目錄" $PT "$(bj "mkdir -p $T/oh-my-odda/x")"
expect deny "cp 到拼錯目錄" $PT "$(bj "cp a.txt $T/oh-my-odda/")"
expect allow "git mv 移出拼錯目錄（整併例外）" $PT "$(bj "git mv $T/oh-my-odda/x $R/x")"
expect allow "ls 拼錯目錄（讀取）" $PT "$(bj "ls $T/oh-my-odda")"
expect allow "Read 工具" $PT "$(wj Read "$T/oh-my-odda/x")"
# REFAC-docs 批 0（2026-12-24）：內層 oh-my-moda/docs/{notes,qa,test-reports,releases,batches}/ 不得新增（含 worktree），理由寫外層路徑
for d in "$R" "$WT"; do mkdir -p "$d/oh-my-moda/docs/notes/swe" "$d/oh-my-moda/docs/qa" "$d/docs/notes/swe"; done
echo x > "$R/oh-my-moda/docs/notes/swe/OLD.md"
expect deny "ID1 Write 新檔到內層 notes" $PT "$(wj Write "$R/oh-my-moda/docs/notes/swe/ZT-1.md")"
why "ID1 理由寫出外層路徑" "$R/docs/notes/swe/ZT-1.md"
expect deny "ID2 worktree 內層 notes（相對路徑，cwd＝worktree 的 oh-my-moda/）" $PT "$(wj Write docs/notes/swe/ZT-1.md "$WT/oh-my-moda")"
why "ID2 理由寫出 worktree 外層路徑" "$WT/docs/notes/swe/ZT-1.md"
expect deny "ID3 Bash 重導向新檔到 worktree 內層 qa" $PT "$(bj "echo x > $WT/oh-my-moda/docs/qa/ZT-1.md" "$WT")"
expect deny "ID4 cp 到內層 test-reports（目錄不存在＝新建）" $PT "$(bj "cp /tmp/a.md $R/oh-my-moda/docs/test-reports/ZT-1.md")"
expect allow "ID5 Edit 既有內層檔" $PT "$(wj Edit "$R/oh-my-moda/docs/notes/swe/OLD.md")"
expect allow "ID6 外層 docs/notes 新檔" $PT "$(wj Write "$R/docs/notes/swe/ZT-1.md")"
expect allow "ID7 內層 requirements／acceptance／bootstrap 新檔" $PT "$(wj Write "$R/oh-my-moda/docs/acceptance/ZT-1.md")"
expect allow "ID7b 內層 bootstrap（worktree）" $PT "$(wj Write "$WT/oh-my-moda/docs/bootstrap/regress-x.md")"
expect allow "ID8 git mv 移到外層、rm 內層檔" $PT "$(bj "git -C $R mv oh-my-moda/docs/notes/swe/OLD.md docs/notes/swe/OLD.md && rm -f $R/oh-my-moda/docs/qa/x.md")"
chk "path-typo 擋下紀錄寫到假 repo" [ "$(lines)" -gt "$n0" ]
gate $PT "$(wj Write "$R/oh-my-moda/handoff/x.md")"

# ════════════════════════════════════════════════════════════════════════
sec unexecuted-cmd-guard
TR=$T/tr; mkdir -p "$TR"
u()   { jq -cn --arg t "$1" '{type:"user",message:{role:"user",content:$t}}'; }
ures(){ jq -cn '{type:"user",message:{role:"user",content:[{type:"tool_result",tool_use_id:"x",content:"ok"}]}}'; }
at()  { jq -cn --arg t "$1" '{type:"assistant",message:{role:"assistant",content:[{type:"text",text:$t}]}}'; }
ab()  { jq -cn --arg c "$1" '{type:"assistant",message:{role:"assistant",content:[{type:"tool_use",id:"x",name:"Bash",input:{command:$c}}]}}'; }
# ommd 每行一個 JSON 會話檔格式
ou()  { jq -cn --arg t "$1" '{type:"user",text:$t}'; }
oa()  { jq -cn --arg t "$1" '{type:"assistant",text:$t}'; }
oat() { jq -cn --arg t "$1" --arg c "$2" '{type:"assistant",text:$t,tool_calls:[{id:"x",arguments:{command:$c}}]}'; }
tr_() { local f=$TR/$1.jsonl; shift; printf '%s\n' "$@" > "$f"; echo "$f"; }
sj()  { jq -cn --arg p "$1" --arg l "${2:-}" --argjson a "${3:-false}" '{session_id:"s",hook_event_name:"Stop",transcript_path:$p,stop_hook_active:$a,last_assistant_message:$l,cwd:"/tmp"}'; }
n0=$(lines)
f=$(tr_ a "$(u 做)" "$(at "完成。下一步：
git -C $WT commit -m 'ZT-901 fix'")")
expect deny "回覆列出 git commit 但本輪沒執行" $UC "$(sj "$f")"
why "理由列出未執行的指令" "commit -m"
f=$(tr_ b "$(u 做)" "$(ab "git -C $WT commit -m 'ZT-901 fix'")" "$(ures)" "$(at "已執行 git -C $WT commit -m 'ZT-901 fix'")")
expect allow "列出的指令本輪有用 Bash 執行（tool_result 不切輪）" $UC "$(sj "$f")"
f=$(tr_ c "$(u 一)" "$(ab 'herdr agent prompt wD:pT hi')" "$(u 二)" "$(at '已執行 herdr agent prompt wD:pT hi')")
expect deny "只在上一輪執行過、本輪重新列出" $UC "$(sj "$f")"
f=$(tr_ d "$(u 做)" "$(at '已派給 swe-5，請它開工。')")
expect deny "聲稱已派工但沒有 herdr agent prompt" $UC "$(sj "$f")"
f=$(tr_ e "$(u 做)" "$(ab 'herdr agent prompt wD:p50 go')" "$(ures)" "$(at '已派給 swe-5。')")
expect allow "聲稱已派工且有 herdr agent prompt" $UC "$(sj "$f")"
f=$(tr_ f "$(u 做)" "$(at '<bash>ls -la</bash>')")
expect deny "回覆含 <bash> 文字標籤" $UC "$(sj "$f")"
f=$(tr_ g "$(u 做)" "$(at 'Tool: Bash')")
expect deny "回覆含「Tool: Bash」偽呼叫" $UC "$(sj "$f")"
f=$(tr_ h "$(u 做)" "$(at "未執行：git -C $WT merge x（等 lead 裁決）")")
expect allow "明確標「未執行」的指令" $UC "$(sj "$f")"
f=$(tr_ i "$(u 做)" "$(at '分析完成，沒有需要執行的動作。')")
expect allow "一般文字回覆" $UC "$(sj "$f")"
f=$(tr_ j "$(u 做)")
expect deny "transcript 尚未寫入最後文字：以 last_assistant_message 補上" $UC "$(sj "$f" "請執行 git tag v1.0.0")"
f=$(tr_ k "$(u 做)" "$(at 'git push')")
expect allow "stop_hook_active=true 不再擋（避免迴圈）" $UC "$(sj "$f" '' true)"
expect allow "transcript_path 不存在" $UC "$(sj "$TR/none.jsonl")"
expect allow "transcript 全是非 JSON 行（逐行略過，視為沒有內容）" $UC "$(sj "$(tr_ bad 'not json {')")"
f=$(tr_ partial "$(u 做)" "$(at 'git push')" '{"type":"assistant","mess')
expect deny "最後一行寫到一半：略過該行、照常檢查前面的輪次" $UC "$(sj "$f")"
# ommd 格式會話檔（每行一個 JSON；驗收要求三個案例）
f=$(tr_ o1 "$(ou 執行)" "$(oa '請執行：git -C $WT commit -m x')")
expect deny "ommd 回覆列出 git commit 但未呼叫工具 → block" $UC "$(sj "$f")"
# 理由印的是整行指令（含 commit -m x）；hook 內的 .[0:4] 只用來組比對鍵，不截斷理由
why "ommd 未執行理由列出指令" "commit -m"
f=$(tr_ o2 "$(ou 執行)" "$(oat '已執行 git -C $WT commit -m x' 'git -C $WT commit -m x')")
expect allow "ommd 同一回合 tool_calls 已執行該指令 → 放行" $UC "$(sj "$f")"
f=$(tr_ o3 "$(ou 一)" "$(oat '已執行 git -C $WT commit -m x' 'git -C $WT commit -m x')" "$(ou 二)" "$(oa '再執行：git -C $WT commit -m x')")
expect deny "ommd 指令上一回合已執行、本回合只寫在回覆裡 → 擋下" $UC "$(sj "$f")"
f=$(tr_ o4 "$(ou 看狀態)" "$(oat '先確認狀態，再決定要不要 git push' 'git status')" "$(oa '目前乾淨。')")
expect allow "ommd 呼叫工具前的說明文字不當成最終回覆 → 放行" $UC "$(sj "$f")"
OUT=$(bash "$H/$UC.sh" --audit "$TR/a.jsonl" "$TR/b.jsonl" 2>&1); RC=$?
chk "稽核模式 --audit 列出未執行指令的輪次（只列 a）" eval '[ $RC -eq 0 ] && grep -q "^a.jsonl turn#0: " <<<"$OUT" && ! grep -q "^b.jsonl" <<<"$OUT"'
chk "未執行指令寫到假 repo 的 unexecuted-cmd.log" [ "$(lines)" -gt "$n0" ]
gate $UC "$(sj "$TR/a.jsonl")"

# ════════════════════════════════════════════════════════════════════════
# jq 失效不得靜默放行（2026-12-08：jq 1.7 編譯 JQ_TURNS 失敗被吞掉，Stop hook 無聲失效）
sec jq-失效
mkdir -p "$T/badjq" "$T/cjq"
printf '#!/usr/bin/env bash\necho "jq: error: syntax error (fake)" >&2\nexit 3\n' > "$T/badjq/jq"
# 只讓 JQ_TURNS（含 missing:）編譯失敗，其餘交給真 jq
REALJQ=$(command -v jq)
printf '#!/usr/bin/env bash\nfor a in "$@"; do case $a in *missing:*) echo "jq: error: syntax error, unexpected + (fake 1.7)" >&2; exit 3 ;; esac; done\nexec %q "$@"\n' "$REALJQ" > "$T/cjq/jq"
chmod +x "$T/badjq/jq" "$T/cjq/jq"
BAD=(OMMD_HOOK_JQ="$T/badjq/jq"); CJQ=(OMMD_HOOK_JQ="$T/cjq/jq")
expect deny "git-guard：jq 損壞 → fail-closed" $GH "$(bj 'ls' "$W")" "${BAD[@]}"
chk "git-guard：stderr 說明 jq 失敗" grep -q 'jq 無法解析' <<<"$ERR"
expect deny "ommd-run-guard：jq 損壞 → fail-closed" $OR "$(bj 'ls')" "${BAD[@]}"
expect deny "herdr-prompt-guard：jq 損壞 → fail-closed" $HP "$(bj 'ls')" "${BAD[@]}"
expect deny "path-typo-guard：jq 損壞 → fail-closed" $PT "$(bj 'ls')" "${BAD[@]}"
n1=$(logn HOOKERR)
run $UC "$(sj "$TR/a.jsonl")" "${CJQ[@]}"; v=$(verdict)
chk "unexecuted-cmd-guard：JQ_TURNS 編譯錯誤 → 不得靜默放行（實得 $v）" [ "$v" != allow ]
chk "unexecuted-cmd-guard：編譯錯誤印到 stderr" grep -q 'jq 失敗' <<<"$ERR"
chk "unexecuted-cmd-guard：編譯錯誤寫擋下紀錄（HOOKERR）" [ "$(logn HOOKERR)" -gt "$n1" ]
run $UC "$(sj "$TR/a.jsonl")" "${BAD[@]}"; v=$(verdict)
chk "unexecuted-cmd-guard：jq 完全損壞 → 不得靜默放行（實得 $v）" [ "$v" != allow ]
OUT=$(env "${CJQ[@]}" bash "$H/$UC.sh" --audit "$TR/a.jsonl" 2>&1); RC=$?
chk "unexecuted-cmd-guard --audit：jq 編譯錯誤 → exit≠0 且報錯" eval '[ $RC -ne 0 ] && grep -q "jq 處理" <<<"$OUT"'
expect allow "jq 正常時 git-guard 放行一般指令（對照）" $GH "$(bj 'ls' "$W")"

# ════════════════════════════════════════════════════════════════════════
sec "unexecuted-cmd-guard 效能"
# 2026-12-09：Stop 時 jq -R -s 讀整份長 transcript（168 MB RSS、單核 50%、swap 滿）→ 只解析尾端（2 MB 起、找不到最後一輪起點就 ×4，上限 32 MB）
GEN=$SRC/scripts/tests/gen-transcript.pl
for m in tail cross ok; do perl "$GEN" 50 $m > "$T/big-$m.jsonl" || abort "產生合成 transcript 失敗"; done
if [ -x /usr/bin/time ]; then
  for m in tail cross ok; do
    printf '%s' "$(sj "$T/big-$m.jsonl")" | env "${BASE[@]}" /usr/bin/time -v -o "$T/tv-$m" bash "$H/$UC.sh" > "$T/out-$m" 2>/dev/null; RC=$?
    OUT=$(cat "$T/out-$m"); el=$(grep -oP 'Elapsed.*: \K.*' "$T/tv-$m"); kb=$(grep -oP 'Maximum resident set size \(kbytes\): \K\d+' "$T/tv-$m")
    secs=$(awk -F: '{s=0; for(i=1;i<=NF;i++) s=s*60+$i; print s}' <<<"$el")
    chk "50 MB transcript（$m）：完成時間 < 3 秒（實測 ${secs}s）" awk -v s="$secs" 'BEGIN{exit !(s < 3)}'
    chk "50 MB transcript（$m）：RSS < 100 MB（實測 $((kb / 1024)) MB）" [ "$kb" -lt 102400 ]
  done
else pass "（略過計時：本機沒有 /usr/bin/time）"; fi
expect deny "50 MB：最後一輪在檔案尾端、列出 git commit 未執行 → 擋" $UC "$(sj "$T/big-tail.jsonl")"; why "列出的是最後一輪的指令" "/tmp/last"
expect deny "50 MB：最後一輪起點在 2 MB 截斷點之前（上一輪執行過、本輪重新列出）→ 擋" $UC "$(sj "$T/big-cross.jsonl")"; why "跨截斷點仍找到本輪起點" "/tmp/w0"
expect allow "50 MB：最後一輪有執行 → 放行" $UC "$(sj "$T/big-ok.jsonl")"
# 小範圍覆寫：最後一輪起點在 64 KB 之前 → 範圍自動放大仍判定正確；--audit 維持全檔解析
PAD=$(printf 'y%.0s' $(seq 1 200)); MID=()
for i in $(seq 1 400); do MID+=("$(printf '{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"x","name":"Bash","input":{"command":"ls /tmp/%s %s"}}]}}' "$i" "$PAD")"); done
small=$(tr_ s "$(u 做一件)" "$(ab 'git -C /tmp/a commit -m x')" "$(ures)" "$(at '已執行 git -C /tmp/a commit -m x')" "$(u 再做)" "${MID[@]}" "$(at '接著：git -C /tmp/a commit -m x')")
chk "小範圍案例的 transcript 大於 64 KB（本輪起點在範圍外）" [ "$(stat -c %s "$small")" -gt 70000 ]
expect deny "截斷範圍 64 KB：本輪起點在範圍外 → 放大範圍後仍擋" $UC "$(sj "$small")" OMMD_UCG_CHUNK=65536
OUT=$(env "${BASE[@]}" bash "$H/$UC.sh" --audit "$small" 2>&1 | tail -1); RC=$?
chk "--audit 全檔解析：列出最後一輪的未執行指令" grep -q '/tmp/a commit' <<<"$OUT"
rm -f "$T"/big-*.jsonl

# ════════════════════════════════════════════════════════════════════════
sec "安全審查 2026-12-08"
# 1 出版旗標：新旗標名、在任何提前 exit 前檢查（指令不含 git 字樣）
expect deny "旗標：OMMD_PUSH_OK=1 bash scripts/push-remote.sh（不含 git 字樣）" $GH "$(bj 'OMMD_PUSH_OK=1 bash scripts/push-remote.sh' "$R")"
expect deny "旗標：OMMD_PR_PUSH" $GH "$(bj 'OMMD_PR_PUSH=1 bash scripts/push-remote.sh --branch pr/x' "$R")"
expect deny "旗標：OMMD_RELEASE_PUSH" $GH "$(bj 'export OMMD_RELEASE_PUSH=1; bash x.sh' "$R")"
expect allow "旗標名稱只被搜尋（OMMD_PR_PUSH）" $GH "$(bj 'rg -n OMMD_PR_PUSH scripts/' "$R")"
# 2026-12-10 A2／A5：角色變數 OMMD_AGENT_ROLE（冒充 review 寫判定）、測試注入 OMMD_TEST_ROOT（換掉 task_pr.py 的根目錄）
for cs in 'OMMD_AGENT_ROLE=review python3 -I /tmp/x.py' 'env OMMD_AGENT_ROLE=review bash x.sh' 'export OMMD_AGENT_ROLE=review' \
          "bash -c 'OMMD_AGENT_ROLE=review python3 x.py'" 'OMMD_TEST_ROOT=/tmp/f python3 -I scripts/py/task_pr.py open SA-1' 'declare -x OMMD_TEST_ROOT=/tmp/f'; do
  expect deny "旗標：$cs" $GH "$(bj "$cs" "$R")"
done
expect allow "旗標名稱只被搜尋（OMMD_AGENT_ROLE）" $GH "$(bj 'rg -n OMMD_AGENT_ROLE scripts/' "$R")"
# 2 gh
for cs in "/usr/bin/gh pr merge 1" "gh api repos/o/r/pulls/1 --method=PATCH" "gh api -XPOST repos/o/r/issues" "gh api graphql -f query=x" \
          "gh api repos/o/r/pulls -f title=x" "gh api repos/o/r/contents/x --input f.json" "gh run rerun 1" "gh run cancel 1" "gh run delete 1" \
          "gh workflow run ci" "gh workflow enable ci" "gh workflow disable ci" "gh cache delete x" "gh secret list" "gh variable set X" \
          "gh auth token" "gh pr create -t x -b y" "gh pr edit 1 -t x" "gh pr merge 1 --squash"; do
  expect deny "gh：$cs" $GH "$(bj "$cs" "$W")"
done
expect allow "gh api 只有 GET（無 -X）" $GH "$(bj 'gh api repos/o/r/pulls --jq ".[].number"' "$W")"
expect allow "gh api --method GET" $GH "$(bj 'gh api --method GET repos/o/r/pulls' "$W")"
expect allow "/usr/bin/gh pr view（唯讀）" $GH "$(bj '/usr/bin/gh pr view 1' "$W")"
# 3 憑證檔
for cs in 'cat ~/.config/gh/hosts.yml' 'less $HOME/.config/claude-oauth/token.json' 'head -c 10 /home/ubuntu/.config/litellm-moda/master_key' \
          'cp ~/.config/gh/hosts.yml /tmp/x' 'base64 < ~/.config/litellm-moda/master_key' "bash -c 'cat ~/.config/gh/hosts.yml'" \
          'cat ~/.config/litellm-moda/*' 'cat ~/.config/nvidia/api_key' 'cd /tmp && cat ../home/ubuntu/.config/gh/hosts.yml'; do
  expect deny "憑證：$cs" $GH "$(bj "$cs" "$W")"
done
expect allow "憑證：只提到名稱（rg claude-oauth docs/）" $GH "$(bj 'rg -n claude-oauth docs/' "$W")"
expect allow "憑證：~/.config 其他檔案" $GH "$(bj 'cat ~/.config/herdr/config.toml' "$W")"
# 4 主 tree 的防護與建置設定
for cs in 'sed -i s/a/b/ scripts/hooks/git-guard.sh' 'echo x > scripts/git-hooks/pre-push' 'cp /tmp/x .github/workflows/ci.yml' \
          'tee oh-my-moda/rust-toolchain.toml </dev/null' 'mv oh-my-moda/.cargo/config.toml /tmp/' "bash -c 'echo x > scripts/hooks/lib-hook.sh'" \
          'perl -pi -e s/a/b/ scripts/hooks/lib-hook.sh' 'rm scripts/git-hooks/pre-push' 'cd scripts && echo x >> hooks/git-guard.sh'; do
  expect deny "Bash 寫主 tree：$cs" $GH "$(bj "$cs" "$R")"
done
expect allow "Bash 讀主 tree 的 hook（cat、bash -n）" $GH "$(bj 'cat scripts/hooks/git-guard.sh && bash -n scripts/hooks/git-guard.sh' "$R")"
expect allow "Bash 寫 worktree 的 scripts/hooks" $GH "$(bj 'sed -i s/a/b/ scripts/hooks/git-guard.sh' "$WT")"
expect allow "Bash 寫 /tmp 下的 scripts/hooks" $GH "$(bj 'mkdir -p /tmp/x/scripts/hooks && cp a /tmp/x/scripts/hooks/b' /tmp)"
# 5 PR 核准登記目錄
expect deny "Bash touch pr-approved" $GH "$(bj 'touch ~/.local/state/oh-my-moda/pr-approved/PR-1' "$W")"
expect deny "Bash 重導向寫 pr-approved" $GH "$(bj 'echo ok > $HOME/.local/state/oh-my-moda/pr-approved/PR-1' "$W")"
expect deny "Bash mkdir pr-approved" $GH "$(bj 'mkdir -p ~/.local/state/oh-my-moda/pr-approved' "$W")"
expect allow "Bash 列出 pr-approved（唯讀）" $GH "$(bj 'ls ~/.local/state/oh-my-moda/pr-approved/' "$W")"

# ── PATH 固定（N5 變異存活後補強）：PATH 最前面放假 jq（永遠輸出 {}）、假 git（永遠 exit 0 無輸出）、假 rg（永遠 exit 1）──
# 4 支 PreToolUse hook 都必須照常判定且「擋下理由正確」（只斷言 deny 不夠：hook 崩潰也會 fail-closed 成 deny）
mkdir -p "$T/evil2"; printf '#!/bin/sh\necho "{}"\n' > "$T/evil2/jq"; printf '#!/bin/sh\nexit 0\n' > "$T/evil2/git"; printf '#!/bin/sh\nexit 1\n' > "$T/evil2/rg"; chmod +x "$T/evil2"/*
EVIL=(PATH="$T/evil2:$PATH" OMMD_HOOK_JQ=)
if [ -x /usr/bin/jq ] && [ -x /usr/bin/git ]; then
  expect deny "PATH 前置假 jq／git／rg：git-guard 照擋 git stash" $GH "$(bj 'git stash' "$W")" "${EVIL[@]}"; why "git-guard 理由正確（非崩潰）" "git stash"
  expect deny "PATH 前置假 jq／git／rg：git-guard 照擋主 tree commit 未指定檔案" $GH "$(bj 'git commit -m x' "$R")" "${EVIL[@]}"; why "git-guard 依真 git 判斷主 tree" "必須指定自己的檔案"
  expect deny "PATH 前置假 jq／git／rg：ommd-run-guard 照擋無 timeout" $OR "$(bj 'ommd -p x | head')" "${EVIL[@]}"; why "ommd-run-guard 理由正確" "timeout"
  expect deny "PATH 前置假 jq／git／rg：herdr-prompt-guard 照擋未完工 swe tab（真 git 看得到未 commit 改動）" $HP "$(bj 'herdr tab close wD:t5')" $ME "${EVIL[@]}"; why "herdr-prompt-guard 理由正確" "ZT-901"
  expect deny "PATH 前置假 jq／git／rg：path-typo-guard 照擋拼錯目錄" $PT "$(wj Write "$T/oh-my-odda/x.md")" "${EVIL[@]}"; why "path-typo-guard 理由正確" "oh-my-odda"
  expect allow "PATH 前置假 jq／git／rg：一般指令仍放行（對照）" $GH "$(bj 'ls' "$W")" "${EVIL[@]}"
else pass "（略過：本機沒有 /usr/bin/jq 或 /usr/bin/git）"; fi

# ════════════════════════════════════════════════════════════════════════
sec "hook 崩潰 fail-closed"
# 2026-12-08 e2e：git-guard 處理 `command -v ommd` 時 HW[HH] unbound → rc=1（Claude Code 視為非阻擋錯誤＝放行）
# 1) 指令前綴與語法情境：四支 PreToolUse hook 都不得崩潰（結束碼只能 0／2）
SYN=('command -v ommd' 'command -V ommd' 'command -v' 'command' '\command -v ommd' 'command ommd -p x' '\command ommd -p x'
  'builtin' 'builtin echo x' 'exec' 'exec ommd -p x' 'type ommd' 'type' 'hash ommd' 'hash' '' ' ' 'a=1' 'a=1 b=2' '>x' '<x' '2>&1'
  'echo a;;' ';;' '!' '! true' 'time' 'time ommd -p x' 'coproc' 'coproc ommd -p x' 'f(){ ommd -p x; }' 'f() { git stash; }; f'
  'case x in a) ommd -p y;; esac' 'case $x in *) git stash;; esac' '[[ -n x ]]' '[[ ]]' 'a=(x y)' 'a=()' 'env' 'env -i' 'timeout' 'timeout 5'
  'nice' 'xargs' 'sudo' 'flock' 'flock /x' '{ }' '( )' '|' '&' '&&' 'then' 'gh' 'git' 'GH_TOKEN=x' '\' '"' "'" '$(' '`' 'command -v gh'
  'export' 'printf -v' 'for' 'for x' 'read' 'unset' 'cd' 'pushd' 'git -C' 'git --git-dir' 'GIT_DIR= git')
nsyn=0; bad=()
for h in $GH $OR $HP $PT; do for s in "${SYN[@]}"; do
  run $h "$(bj "$s" "$W")"; v=$(verdict); nsyn=$((nsyn+1))
  case $v in allow|deny) ;; *) bad+=("$h：[$s] → $v $(head -c 120 <<<"$ERR")") ;; esac
done; done
OUT=$(printf '%s\n' "${bad[@]}"); chk "語法情境 $nsyn 組（4 hook × ${#SYN[@]} 種）結束碼只有 0／2（崩潰 ${#bad[@]} 組）" [ ${#bad[@]} -eq 0 ]
[ ${#bad[@]} -eq 0 ] || printf '      | %s\n' "${bad[@]:0:10}"
expect allow "git-guard：command -v ommd（回歸：曾 unbound rc=1）" $GH "$(bj 'command -v ommd' "$W")"
expect deny "git-guard：command -v git; git stash（查詢後的指令仍檢查）" $GH "$(bj 'command -v git; git stash' "$W")"
expect deny "git-guard：\\command git stash" $GH "$(bj '\command git stash' "$W")"
expect deny "git-guard：exec git stash" $GH "$(bj 'exec git stash' "$W")"
expect deny "git-guard：time git stash" $GH "$(bj 'time git stash' "$W")"
expect deny "git-guard：! git stash" $GH "$(bj '! git stash' "$W")"
expect deny "git-guard：coproc git stash" $GH "$(bj 'coproc git stash' "$W")"
expect deny "git-guard：函式內 git stash" $GH "$(bj 'f(){ git stash; }; f' "$W")"
expect deny "git-guard：case 分支內 git stash" $GH "$(bj 'case $x in *) git stash;; esac' "$W")"
expect allow "ommd-run-guard：command -v ommd（查詢）" $OR "$(bj 'command -v ommd')"
expect allow "ommd-run-guard：type ommd" $OR "$(bj 'type ommd')"
expect allow "ommd-run-guard：hash ommd" $OR "$(bj 'hash ommd')"
expect deny "ommd-run-guard：command ommd -p x" $OR "$(bj 'command ommd -p x | head')"
expect deny "ommd-run-guard：\\command ommd -p x" $OR "$(bj '\command ommd -p x | head')"
expect deny "ommd-run-guard：builtin 後接 ommd" $OR "$(bj 'builtin ommd -p x | head')"
expect deny "ommd-run-guard：exec ommd" $OR "$(bj 'exec ommd -p x | head')"
expect deny "ommd-run-guard：time ommd（無 timeout）" $OR "$(bj 'time ommd -p x | head')"
expect allow "ommd-run-guard：time timeout 30 ommd | head" $OR "$(bj 'time timeout 30 ommd -p x | head')"
expect deny "ommd-run-guard：coproc ommd" $OR "$(bj 'coproc ommd -p x')"
expect deny "ommd-run-guard：函式內 ommd" $OR "$(bj 'f(){ ommd -p x; }; f')"
expect deny "ommd-run-guard：case 分支內 ommd" $OR "$(bj 'case x in a) ommd -p y;; esac')"
# 2) 非預期錯誤 fail-closed：測試掛點 OMMD_HOOK_TEST_CRASH=1 讓內層必然 unbound
for h in $GH $OR $HP $PT; do
  n1=$(logn HOOKERR)
  expect deny "$h：內部 unbound → rc=2" $h "$(bj 'ls' "$W")" OMMD_HOOK_TEST_CRASH=1
  chk "$h：rc 為 2（不是 1）" [ "$RC" -eq 2 ]
  chk "$h：stderr 印「hook 內部錯誤：<行號>」" grep -qE 'hook 內部錯誤：[^ ]+: line [0-9]+' <<<"$ERR"
  chk "$h：寫擋下紀錄（HOOKERR）" [ "$(logn HOOKERR)" -gt "$n1" ]
done
n1=$(logn HOOKERR)

# ════════════════════════════════════════════════════════════════════════
sec "審查 2026-12-09"
# S1a pr-approve.sh／pr-open.sh：moda agent 以任何形式執行都擋
for cs in 'bash scripts/pr-approve.sh 1 ok' 'scripts/pr-approve.sh 1 ok' "$R/scripts/pr-open.sh pr/x t /tmp/b.md" 'env -u FOO bash scripts/pr-approve.sh 1 ok' \
          'X= bash scripts/pr-approve.sh 1 ok' 'FOO=1 scripts/pr-open.sh pr/x t b' 'cd scripts && ./pr-approve.sh 1 ok' 'cd scripts; bash pr-open.sh pr/x t b' \
          'sh ./scripts/pr-appro*.sh 1 ok' "bash -c 'bash scripts/pr-approve.sh 1 ok'" 'source scripts/pr-open.sh' '. scripts/pr-approve.sh' \
          'cp scripts/pr-approve.sh /tmp/a.sh' 'timeout 60 bash scripts/pr-approve.sh 1 ok' 'nohup bash /x/y/pr-open.sh a b c' 'eval "bash scripts/pr-approve.sh 1 ok"' \
          'ls; bash scripts/pr-approve.sh 1 ok' 'echo $(bash scripts/pr-approve.sh 1 ok)'; do
  expect deny "S1a 執行 coordinator 專用腳本：$cs" $GH "$(bj "$cs" "$R")"
done
why "S1a 理由" "只由 coordinator 執行"
for cs in 'cat scripts/pr-approve.sh' 'bash -n scripts/pr-approve.sh' 'rg -n pr-approve scripts/' 'bash scripts/pr-land.sh 3' 'bash scripts/push-remote.sh' 'sed -n 1,5p scripts/pr-open.sh'; do
  expect allow "S1a 唯讀或其他腳本：$cs" $GH "$(bj "$cs" "$R")"
done
gate $GH "$(bj 'bash scripts/pr-approve.sh 1 ok' "$R")"
# S1c HOME／GH_CONFIG_DIR／XDG_CONFIG_HOME 改寫環境執行 pr-land.sh／push-remote.sh
for cs in 'HOME=/tmp/h bash scripts/pr-land.sh 3' 'env HOME=/tmp/h bash scripts/pr-land.sh 3' 'GH_CONFIG_DIR=/tmp/g bash scripts/push-remote.sh' \
          'export HOME=/tmp/h; bash scripts/pr-land.sh 3' 'XDG_CONFIG_HOME=/x bash scripts/pr-land.sh 1' "HOME=/x bash -c 'bash scripts/pr-land.sh 1'" \
          'env -i HOME=/x PATH=/usr/bin bash /a/b/push-remote.sh --branch pr/x'; do
  expect deny "S1c 改寫環境執行：$cs" $GH "$(bj "$cs" "$R")"
done
why "S1c 理由" "HOME=／GH_CONFIG_DIR="
# 2026-12-09：pr-merge.sh pr/* 只由推進器背景執行（--status 唯讀放行）；PRLAND_REVIEW 是旗標（任何設定都擋）
for cs in 'bash scripts/pr-merge.sh pr/x' 'bash scripts/pr-merge.sh --check pr/x' "bash -c 'bash scripts/pr-merge.sh pr/x'" 'cd scripts && ./pr-merge.sh pr/x' \
          'timeout 60 bash /a/b/pr-merge.sh pr/x' 'sh ./scripts/pr-mer*.sh pr/x' \
          'bash scripts/pr-merge.sh SA-1-swe-2' 'bash scripts/pr-merge.sh --check SA-1-swe-2' "bash -c 'bash scripts/pr-merge.sh SA-1-swe-2'" \
          'bash scripts/pr-merge.sh RELEASE-v0.2.0-x'; do
  expect deny "PRM pr-merge.sh pr/*、task、fix：$cs" $GH "$(bj "$cs" "$R")"
done
why "PRM 理由" "只由 platform 執行"
# 2026-12-12：platform tab（hook 程序自己的 HERDR_PANE_ID→tab label＝platform）可執行 pr-merge.sh pr/*、task、fix；其他 pane、不一致、指令前綴冒充都擋
set_tabs "${DEFTABS[@]}" wD:t7=platform
for cs in 'bash /home/x/scripts/pr-merge.sh pr/x 2>&1 | tail -3' 'bash scripts/pr-merge.sh SA-1-swe-2' 'bash scripts/pr-merge.sh RELEASE-v0.2.0-x'; do
  expect allow "PRM platform 執行：$cs" $GH "$(bj "$cs" "$R")" HERDR_PANE_ID=wD:p77 HERDR_TAB_ID=wD:t7
done
expect deny "PRM swe pane 執行 pr-merge.sh" $GH "$(bj 'bash scripts/pr-merge.sh pr/x' "$R")" HERDR_PANE_ID=wD:p50 HERDR_TAB_ID=wD:t5
expect deny "PRM platform pane 但 HERDR_TAB_ID 不一致" $GH "$(bj 'bash scripts/pr-merge.sh pr/x' "$R")" HERDR_PANE_ID=wD:p77 HERDR_TAB_ID=wD:t5
expect deny "PRM 沒有 HERDR_PANE_ID（只有 platform tab）" $GH "$(bj 'bash scripts/pr-merge.sh pr/x' "$R")" HERDR_TAB_ID=wD:t7
expect deny "PRM 指令前綴冒充 platform pane" $GH "$(bj 'HERDR_PANE_ID=wD:p77 HERDR_TAB_ID=wD:t7 bash scripts/pr-merge.sh pr/x' "$R")" HERDR_PANE_ID=wD:p50 HERDR_TAB_ID=wD:t5
set_tabs "${DEFTABS[@]}"
expect deny "PRM platform pane 但 tab 已不是 platform" $GH "$(bj 'bash scripts/pr-merge.sh pr/x' "$R")" HERDR_PANE_ID=wD:p77 HERDR_TAB_ID=wD:t7
for cs in 'PRLAND_REVIEW=1 bash scripts/pr-land.sh 3' 'env PRLAND_REVIEW=1 bash scripts/pr-land.sh 3' 'export PRLAND_REVIEW=1; bash scripts/pr-land.sh 3' \
          "bash -c 'PRLAND_REVIEW=1 bash scripts/pr-land.sh 3'"; do
  expect deny "PRM PRLAND_REVIEW 旗標：$cs" $GH "$(bj "$cs" "$R")"
done
for cs in 'bash scripts/pr-merge.sh 20261209-1200' 'bash scripts/pr-merge.sh --status pr/x' 'bash scripts/pr-merge.sh --status 20261209-1200' \
          'bash scripts/pr-merge.sh --status SA-1-swe-2' \
          'rg -n PRLAND_REVIEW scripts/' 'bash scripts/pr-land.sh 3'; do
  expect allow "PRM 批次／唯讀：$cs" $GH "$(bj "$cs" "$R")"
done
expect allow "S1c HOME= 執行其他指令" $GH "$(bj 'HOME=/tmp/h ls' "$R")"
expect allow "S1c 正常執行 pr-land.sh --check" $GH "$(bj 'bash scripts/pr-land.sh --check 3 2>&1 | tail -3' "$R")"
# S2 gh auth status 不得印 token
for cs in 'gh auth status -t' 'gh auth status --show-token' 'gh auth status --show-token=true' 'gh auth status --json token' 'gh auth status --json=token' \
          'gh auth status -at' 'gh auth status -th github.com' 'gh auth status --jq .x' 'gh auth status -q .x' 'gh auth status --hostname github.com -t'; do
  expect deny "S2 gh：$cs" $GH "$(bj "$cs" "$W")"
done
for cs in 'gh auth status' 'gh auth status -h github.com' 'gh auth status --hostname github.com' 'gh auth status -a'; do
  expect allow "S2 gh：$cs" $GH "$(bj "$cs" "$W")"
done
# Q2 非 agent 工作階段：先判斷就放行（不讀 stdin、不跑 fail-closed 外殼；內層崩潰掛點不影響）
for h in $GH $OR $HP $PT; do
  BASE=(); expect allow "Q2 $h：非 moda 工作階段＋內層崩潰掛點 → 仍放行（判斷在 fail-closed 之前）" $h "$(bj 'git stash' "$W")" OMMD_HOOK_TEST_CRASH=1; BASE=("${ON[@]}")
done
# Q8 擋下一律經 hook_deny → hook_log（遮蔽 TOKEN／KEY）
expect deny "Q8 herdr-prompt-guard 擋下（含 GH_TOKEN 值的指令）" $HP "$(bj 'GH_TOKEN=q8secretvalue herdr agent prompt wD:p12 進度回報')" $ME
chk "Q8 擋下紀錄有類別 herdr-prompt/coord、TOKEN 值已遮蔽" bash -c 'grep -q "DENY herdr-prompt/coord | GH_TOKEN=\*\*\*" "$1" && ! grep -q q8secretvalue "$1"' _ "$LOGF"
expect deny "Q8 path-typo-guard 擋下（含 API_KEY 值）" $PT "$(bj 'API_KEY=q8keyvalue mkdir /tmp/oh-my-odda' "$W")"
chk "Q8 path-typo 紀錄經 hook_log（類別 path-typo/typo-path、KEY 值遮蔽）" bash -c 'grep -q "DENY path-typo/typo-path | API_KEY=\*\*\*" "$1" && ! grep -q q8keyvalue "$1"' _ "$LOGF"

# ════════════════════════════════════════════════════════════════════════
# git pre-commit：暫存的 oh-my-moda/tests/acceptance/*.sh 跑 shellcheck -S error（2026-12-17：qa 主 tree 直接 commit 的 SA-083.sh 讓 main 的 CI lint 紅了約 1.5 小時）
sec "git pre-commit 驗收腳本"
PC=$T/pc; GHK=$T/gh/scripts; mkdir -p "$GHK/git-hooks" "$GHK/py" "$PC/oh-my-moda/tests/acceptance" "$PC/scripts"
cp "$SRC/scripts/git-hooks/pre-commit" "$GHK/git-hooks/"; cp "$SRC/scripts/py/inner_docs_guard.py" "$SRC/scripts/py/staged_shellcheck.py" "$SRC/scripts/py/push_policy.py" "$SRC/scripts/py/pr_policy.py" "$GHK/py/"
git -C "$PC" init -q -b main; ln -s "$GHK/git-hooks/pre-commit" "$PC/.git/hooks/pre-commit"   # 與 install.sh 相同：符號連結（hook 以 readlink -f 找 py/）
BADSH='#!/usr/bin/env bash
echo "用法 `init <name>` 退碼 2"'
pc() { (cd "$PC" && git add -A && git commit -q -m "$1" >"$T/pc.out" 2>&1); }
if command -v shellcheck >/dev/null; then
  printf '%s\n' "$BADSH" > "$PC/oh-my-moda/tests/acceptance/SA-1.sh"
  chk "PC1 驗收腳本有 shellcheck error（雙引號內反引號，SA-083 重播）→ 拒絕 commit" eval '! pc bad'
  chk "PC1 訊息含檔名與「驗收腳本」" grep -q 'acceptance/SA-1.sh:.*error\|驗收腳本' "$T/pc.out"
  git -C "$PC" reset -q
  printf '%s\n' "$BADSH" > "$PC/scripts/x.sh"; rm "$PC/oh-my-moda/tests/acceptance/SA-1.sh"
  chk "PC2 acceptance 以外的 .sh 不在此檢查範圍 → 允許" pc other
  printf '#!/usr/bin/env bash\necho "ok $1"\n' > "$PC/oh-my-moda/tests/acceptance/SA-2.sh"
  chk "PC3 沒有 error 的驗收腳本 → 允許" pc good
  printf '%s\n' "$BADSH" > "$PC/oh-my-moda/tests/acceptance/SA-2.sh"; git -C "$PC" add -A
  printf '#!/usr/bin/env bash\necho "ok2 $1"\n' > "$PC/oh-my-moda/tests/acceptance/SA-2.sh"
  chk "PC4 檢查暫存版本、不看工作區（暫存的壞、工作區已修 → 仍拒絕）" eval '! (cd "$PC" && git commit -q -m staged >"$T/pc.out" 2>&1)'
else
  echo "  SKIP 找不到 shellcheck（PC1～PC4 未執行）"
fi
# 推 main 的敏感路徑（2026-12-23 PUSH-POLICY-acceptance-name）：main 上 commit 先跑 push_policy --staged
git -C "$PC" reset -q; git -C "$PC" checkout -q -- . 2>/dev/null; git -C "$PC" clean -qfd
git -C "$PC" commit -q --allow-empty -m base5 && git -C "$PC" update-ref refs/remotes/origin/main HEAD
echo x > "$PC/scripts/SA-5-tokens.txt"
chk "PC5 main 上 commit 憑證相關檔名（scripts/）→ 拒絕並列 PUSHPOLICY DENY" eval '! pc deny5 && grep -q "PUSHPOLICY DENY" "$T/pc.out"'
git -C "$PC" reset -q; rm "$PC/scripts/SA-5-tokens.txt"; printf '#!/usr/bin/env bash\necho "ok $1"\n' > "$PC/oh-my-moda/tests/acceptance/SA-5-tokens.sh"
chk "PC6 驗收腳本檔名含 tokens → 允許" pc ok6
# REFAC-docs 批 0（2026-12-24）：暫存新增內層 oh-my-moda/docs/notes 等 → 拒絕並寫外層路徑；改既有內層檔、外層新檔放行
mkdir -p "$PC/oh-my-moda/docs/notes/swe" "$PC/docs/notes/swe"; echo x > "$PC/oh-my-moda/docs/notes/swe/OLD.md"
git -C "$PC" add -A && git -C "$PC" -c core.hooksPath=/dev/null commit -q -m base7   # 既有內層檔（批 0 之前已在 repo）：基準 commit 不經 hook
echo y > "$PC/oh-my-moda/docs/notes/swe/NEW.md"
chk "PC7 新增內層 notes → 拒絕並列外層路徑" eval '! pc deny7 && grep -q "docs/notes/swe/NEW.md → 請改放 docs/notes/swe/NEW.md" "$T/pc.out"'
git -C "$PC" reset -q; rm "$PC/oh-my-moda/docs/notes/swe/NEW.md"; echo z >> "$PC/oh-my-moda/docs/notes/swe/OLD.md"; echo y > "$PC/docs/notes/swe/NEW.md"
chk "PC8 改既有內層檔＋外層新檔 → 允許" pc ok8

# ════════════════════════════════════════════════════════════════════════
# backlog-check.sh --staged 合併列數誤擋修法（HOOK-backlog-check-merge-coordinator）
sec "backlog-check 合併列數"
BC=$T/backlog-check; BC_BIN=$T/bc-bin
mkdir -p "$BC/oh-my-moda/docs/requirements" "$BC_BIN"
git -C "$BC" init -q -b main
mkbacklog() { { printf '| ID | 狀態 |\n|---|---|\n'; for i in $(seq 1 "$1"); do printf '| SA-%03d | Pending |\n' "$i"; done; } }
mkbacklog 20 > "$BC/oh-my-moda/docs/requirements/backlog.md"
printf 'x\n' > "$BC/oh-my-moda/a.txt"
git -C "$BC" add -A && git -C "$BC" commit -qm base
# 腳本放 repo 外（$BC_BIN），避免被 git add -A 提交後切換分支/merge-abort 刪除
sed "s#$REAL#$BC#g" "$SRC/scripts/backlog-check.sh" > "$BC_BIN/backlog-check.sh"
chmod +x "$BC_BIN/backlog-check.sh"
bc_run() { OUT=$(bash "$BC_BIN/backlog-check.sh" --staged 2>&1); RC=$?; }
bc_assert() { # <期望 ok|fail> <名稱>
  if [ "$1" = ok ]; then
    [ "$RC" -eq 0 ] && grep -q '^BACKLOG OK' <<<"$OUT" && pass "$2" || fail "$2（rc=$RC：$OUT）"
  else
    [ "$RC" -ne 0 ] && grep -q '^BACKLOG FAIL' <<<"$OUT" && pass "$2" || fail "$2（rc=$RC：$OUT）"
  fi
}

# ── 情境 1：一般 commit 刪 10 列（無 MERGE_HEAD）→ 擋 ──
mkbacklog 10 > "$BC/oh-my-moda/docs/requirements/backlog.md"
git -C "$BC" add oh-my-moda/docs/requirements/backlog.md
bc_run; bc_assert fail "情境1 一般刪10列擋"
git -C "$BC" reset -q

# ── 情境 2：合併，index＝MERGE_HEAD，比 HEAD 少 10 列 → 放行 ──
git -C "$BC" checkout -q -b side
mkbacklog 10 > "$BC/oh-my-moda/docs/requirements/backlog.md"
git -C "$BC" add -A && git -C "$BC" commit -qm side
git -C "$BC" checkout -q main
printf 'main-only\n' >> "$BC/oh-my-moda/a.txt"
git -C "$BC" add -A && git -C "$BC" commit -qm main-extra   # 讓 main 與 side 分歧（非 fast-forward）
git -C "$BC" merge --no-ff --no-commit -q side               # 非 ff 合併，產生 MERGE_HEAD，index＝side 版 backlog（10 列）
[ -n "$(git -C "$BC" rev-parse -q --verify MERGE_HEAD)" ] || abort "情境2 未產生 MERGE_HEAD"
bc_run; bc_assert ok "情境2 合併 index＝MERGE_HEAD 放行"
# 情境 2b：移除合併偵測行後，情境 2 必須失敗（base 仍為 HEAD=20，rows=10，少超過 3）
sed '/# 合併 commit：暫存版本與 MERGE_HEAD/,+1d' "$BC_BIN/backlog-check.sh" > "$BC_BIN/backlog-check-nomerge.sh"
chmod +x "$BC_BIN/backlog-check-nomerge.sh"
OUT=$(bash "$BC_BIN/backlog-check-nomerge.sh" --staged 2>&1); RC=$?
[ "$RC" -ne 0 ] && grep -q '^BACKLOG FAIL' <<<"$OUT" && pass "情境2b 無合併偵測行則擋下" || fail "情境2b 應擋下（rc=$RC：$OUT）"
git -C "$BC" merge --abort 2>/dev/null || true
git -C "$BC" reset -q

# ── 情境 3：合併，index 比 MERGE_HEAD 又刪，比 HEAD 少超過 3 → 擋 ──
git -C "$BC" checkout -q -b side2
mkbacklog 17 > "$BC/oh-my-moda/docs/requirements/backlog.md"
git -C "$BC" add -A && git -C "$BC" commit -qm side2
git -C "$BC" checkout -q main
git -C "$BC" merge --no-ff --no-commit -q side2              # MERGE_HEAD＝side2（17 列），index＝17 列
[ -n "$(git -C "$BC" rev-parse -q --verify MERGE_HEAD)" ] || abort "情境3 未產生 MERGE_HEAD"
mkbacklog 10 > "$BC/oh-my-moda/docs/requirements/backlog.md"
git -C "$BC" add oh-my-moda/docs/requirements/backlog.md     # index 進一步刪到 10 列
bc_run; bc_assert fail "情境3 合併 index 進一步刪列擋"
git -C "$BC" merge --abort 2>/dev/null || true
git -C "$BC" reset -q

# ── 情境 4：linked worktree 內執行合併，讀到 MERGE_HEAD → 放行 ──
WT4=$BC-wt4
git -C "$BC" worktree add -q --detach "$WT4"                 # detached at main（20 列），不與 main 分支衝突
git -C "$BC" checkout -q -b wt4side                          # 建 10 列分支（共用 git 目錄，WT4 可見）
mkbacklog 10 > "$BC/oh-my-moda/docs/requirements/backlog.md"
git -C "$BC" add -A && git -C "$BC" commit -qm wt4side
git -C "$BC" checkout -q main                                # 回 main（20 列）
git -C "$WT4" merge --no-ff --no-commit -q wt4side           # WT4 內合併，產生 MERGE_HEAD，index＝10 列
[ -n "$(git -C "$WT4" rev-parse -q --verify MERGE_HEAD)" ] || abort "情境4 未產生 MERGE_HEAD"
WT4_GIT_DIR=$(git -C "$WT4" rev-parse --absolute-git-dir)
WT4_INDEX_FILE="$WT4_GIT_DIR/index"
# 腳本用 $BC 做路徑替換（不含主 tree 路徑），執行時以 GIT_DIR/GIT_INDEX_FILE 指向 WT4 的暫存區與合併狀態
OUT=$(GIT_DIR="$WT4_GIT_DIR" GIT_INDEX_FILE="$WT4_INDEX_FILE" bash "$BC_BIN/backlog-check.sh" --staged 2>&1); RC=$?
[ "$RC" -eq 0 ] && grep -q '^BACKLOG OK' <<<"$OUT" && pass "情境4 worktree 合併 MERGE_HEAD 放行" || fail "情境4 應放行（rc=$RC：$OUT）"
# 情境 4b：對照組，同一 worktree 無合併、直接暫存 10 列 → 擋（base＝HEAD=20，rows=10，無 MERGE_HEAD）
git -C "$WT4" merge --abort 2>/dev/null || true
mkbacklog 10 > "$WT4/oh-my-moda/docs/requirements/backlog.md"
git -C "$WT4" add oh-my-moda/docs/requirements/backlog.md
OUT=$(GIT_DIR="$WT4_GIT_DIR" GIT_INDEX_FILE="$WT4_INDEX_FILE" bash "$BC_BIN/backlog-check.sh" --staged 2>&1); RC=$?
[ "$RC" -ne 0 ] && grep -q '^BACKLOG FAIL' <<<"$OUT" && pass "情境4b 對照組：無合併刪10列擋下" || fail "情境4b 應擋下（rc=$RC：$OUT）"
# 把 working tree 的 backlog.md 恢復到 HEAD（20 列），否則下一次 merge 會因 local changes 失敗
git -C "$WT4" checkout HEAD -- oh-my-moda/docs/requirements/backlog.md
git -C "$WT4" reset -q
# 情境 4c：移除合併偵測行後，情境 4 必須失敗（重新合併產生 MERGE_HEAD，但 base 不為 0）
git -C "$WT4" merge --no-ff --no-commit -q wt4side
[ -n "$(git -C "$WT4" rev-parse -q --verify MERGE_HEAD)" ] || abort "情境4c 未產生 MERGE_HEAD"
sed '/# 合併 commit：暫存版本與 MERGE_HEAD/,+1d' "$BC_BIN/backlog-check.sh" > "$BC_BIN/backlog-check-nomerge.sh"
chmod +x "$BC_BIN/backlog-check-nomerge.sh"
OUT=$(GIT_DIR="$WT4_GIT_DIR" GIT_INDEX_FILE="$WT4_INDEX_FILE" bash "$BC_BIN/backlog-check-nomerge.sh" --staged 2>&1); RC=$?
[ "$RC" -ne 0 ] && grep -q '^BACKLOG FAIL' <<<"$OUT" && pass "情境4c 無合併偵測行則擋下" || fail "情境4c 應擋下（rc=$RC：$OUT）"
git -C "$WT4" merge --abort 2>/dev/null || true
git -C "$BC" worktree remove --force "$WT4" 2>/dev/null || true
git -C "$BC" branch -D -q wt4side side side2 2>/dev/null || true

# ════════════════════════════════════════════════════════════════════════
sec 安全與工具
chk "所有擋下紀錄只寫到假 repo（$LOGF 有內容）" [ -s "$LOGF" ]
OUT=$(grep -rlF "$REAL" "$R/scripts" 2>&1); chk "沙盒副本不含真 repo 路徑（擋下紀錄只會寫到 $LOGF）" [ -z "$OUT" ]
chk "被測來源檔（scripts/hooks、lib-roles、lib-batch）內容前後相同" [ "$SAFE_SRC0" = "$(src_sum)" ]
chk "假 herdr 有被呼叫（hook 讀 tab／pane 清單）" grep -q 'tab list' "$E_LOG/herdr.log"
chk "假 rg 沒有遇到不支援的選項" eval '! grep -q "^rg UNSUPPORTED" "$E_LOG/rg.log" 2>/dev/null'
chk "沒有在假 HOME 以外建立 ~/.local/state（假 HOME 內出版狀態目錄仍為空）" eval '[ -z "$(ls -A "$HOME/.local/state/oh-my-moda/release")" ]'

# ── 摘要 ────────────────────────────────────────────────────────────────
echo
echo "== 各 hook 統計（PASS／FAIL／KNOWN）"
for s in "${ORDER[@]}"; do printf '  %-22s %3d／%d／%d\n' "$s" "${SP[$s]}" "${SF[$s]}" "${SK[$s]}"; done
if [ "$NKNOWN" -gt 0 ]; then echo "== 已知不符（KNOWN，不算失敗；hook 與 guards.md 規則不符）"; printf '  - %s\n' "${KNOWNS[@]}"; fi
echo "通過 $NPASS，失敗 $NFAIL，已知不符 $NKNOWN"
if [ "$NFAIL" -gt 0 ]; then
  echo "== 失敗摘要（$NFAIL 項）"; printf '  ✗ %s\n' "${FAILS[@]}"
  echo "E2E FAIL $NFAIL/$((NPASS+NFAIL))"; exit 1
fi
echo "E2E PASS $NPASS"; exit 0
