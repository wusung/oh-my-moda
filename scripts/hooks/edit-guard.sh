#!/bin/bash
# PreToolUse(Edit|Write|MultiEdit|NotebookEdit|Read) hook。規則 0、1c、1d 只在 moda agent 工作階段生效；規則 3（codemod 導向）所有工作階段都生效，
# coordinator 與使用者自己的 Claude Code 也一樣（使用者 2026-12-09 核准；其他 repo 以 git common dir 判定，不受影響）。
# 規則（依序）：
# 0 受保護路徑（lib-hook.sh hook_pathclass）：憑證讀寫都擋（cred）；主 tree 防護與建置設定（guard）、PR 核准登記（approved）寫入擋。Read 到此為止。
# 1c review tab（OMMD_AGENT_ROLE=review，沒有 Bash）只准寫開工紀錄那個 PR 的 handoff/PR-<n>-review.md，其他檔一律擋（review-readonly）。
# 1d ~/.local/state/oh-my-moda/release/ 只由 release.sh／backport-register.sh 寫（release-state）。
# 3 codemod（使用者 2026-12-09）：Edit／Write／MultiEdit／NotebookEdit 寫 repo 或 worktree（正規化後在 oh-my-moda/、oh-my-moda-wt/ 底下，或 git common dir 是主 repo 的 .git）一律擋，
#   改由 LLM 寫 Python 腳本以 scripts/py/codemod.py 套用（precheck＋語法檢查＋全有或全無，看最後一行 CODEMOD OK 即完成）。
#   起因（2026-12-09 同一天）：docs/usage.md 被寫成字面 $(cat …)、main.rs 出現未閉合的大括號、公告反引號被吃掉、backlog 一列被拆成多份。
#   repo 外（scratchpad、/tmp、~/.claude memory）照舊放行。
# 已併入規則 3、不再執行的舊規則（擋下紀錄 DENY edit/<類別> 判讀用；2026-12-09 前的紀錄仍會出現）：
#   main-tree（1，主 tree 程式碼）、changelog-not-pm／changelog-path（1b，changelog 只准 PM 在 changelog-* worktree）、
#   plan-not-pm（1d，docs/releases/next.md 只准 PM）、review-file-not-review（1c，非 review 角色寫 review 單）、old-not-found（2，Edit 的 old_string 不在檔案中）。
#   這些限制（含逃出 root、憑證、主 tree 程式碼與防護設定、changelog／next.md 只准 PM、review 單只准 review）改由 scripts/py/codemod.py policy_error 執行；
#   本 hook 只負責把寫檔導到 codemod。Bash 直接寫檔（sed、重導向…）仍是「只防出錯」的既知缺口（guards.md 殘餘風險）。
set -u
export HOOK_LIB_FULL=1   # 非 agent 工作階段也要完整載入 lib（規則 3 對所有工作階段生效；fail-closed 內層重跑也讀得到）
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "edit-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }   # 固定 PATH／jq（2026-12-08 審查 H4）
AGENT=0; hook_is_agent_session && AGENT=1   # 不再短路：規則 3 對所有工作階段生效（取代 2026-12-09 審查 Q2 的非 agent 直接放行）
hook_failclosed edit "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
in=$(cat)
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "edit-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
tool=$(jq -r '.tool_name // empty' <<<"$in")
case "$tool" in Edit|Write|MultiEdit|NotebookEdit|Read) ;; *) exit 0 ;; esac   # settings.json 的 matcher 需含這五個工具
ROOT=/home/ubuntu/Workspace/oh-my-moda
p=$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' <<<"$in"); cwd=$(jq -r '.cwd // empty' <<<"$in")
[[ "$p" = /* ]] || p=$cwd/$p
pn=$(hook_norm "$p" "${cwd:-/}")   # 正規化（..、符號連結）後再比對
deny() { hook_deny edit "${2:-}" "$tool $p" "$1"; }   # <理由> <類別>

# 0、1c、1d 只對 moda agent（維持原範圍）
if [ "$AGENT" = 1 ]; then
# 0 受保護路徑（2026-12-08 安全審查）
case $(hook_pathclass "$pn") in
  cred) deny "已攔截：不得讀取或寫入憑證檔（~/.config/gh、~/.config/claude-oauth、~/.config/litellm-moda/master_key；AGENTS.md 產品原則「憑證」）。" "cred" ;;
  guard) [ "$tool" = Read ] || deny "已攔截：主 tree 的 scripts/hooks、scripts/git-hooks、.github、oh-my-moda/rust-toolchain.toml、oh-my-moda/.cargo 是防護與建置設定，moda agent 不得直接寫入；請在自己的 worktree 改、走合併單（skill reference/guards.md）。" "guard" ;;
  approved) [ "$tool" = Read ] || deny "已攔截：~/.local/state/oh-my-moda/pr-approved/ 是 PR 核准登記，只由核准流程寫入，agent 不得寫入（skill reference/guards.md）。" "approved" ;;
esac
[ "$tool" = Read ] && exit 0

# 1c review tab（review-start.sh 以 OMMD_AGENT_ROLE=review 啟動、沒有 Bash）：唯一可寫的是開工紀錄那個 PR 的 review 單（review 判定決定是否合入 main）
if [ "${OMMD_AGENT_ROLE:-}" = review ]; then
  rvn=$(awk '{print $1}' "$ROOT/docs/coordination/.review-started" 2>/dev/null)
  [[ -n "$rvn" && "$pn" == "$ROOT/handoff/PR-$rvn-review.md" ]] && exit 0
  deny "已攔截：review tab 只讀，唯一可寫的檔案是 $ROOT/handoff/PR-${rvn:-<n>}-review.md（判定寫在 Reply 區）。發現的問題寫進判定，不要改程式碼或其他檔案。" "review-readonly"
fi

# 1d 出版狀態只由腳本寫
case "$pn" in "$HOME"/.local/state/oh-my-moda/release/*|/home/ubuntu/.local/state/oh-my-moda/release/*)
  deny "已攔截：~/.local/state/oh-my-moda/release/ 是出版狀態（hold、合併清單 manifest、切點紀錄 cut/、backport 登記），只由 release.sh／backport-register.sh 寫入；暫停出版由 coordinator 處理。" "release-state" ;;
esac
fi
[ "$tool" = Read ] && exit 0

# 3 repo／worktree 內的檔案一律用 codemod 腳本改。本 repo＝路徑在 $ROOT、$ROOT-wt/ 底下，或所在目錄（不存在就往上找）的 git common dir 是 $ROOT/.git
#   （任何位置的 worktree 都算，例：scratchpad 的 wt-*；2026-12-09 審查）
case "$pn" in "$ROOT"|"$ROOT"/*|"$ROOT"-wt/*) ;; *)
  d=$pn; while [ ! -d "$d" ]; do d=${d%/*}; d=${d:-/}; done
  gcd=$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_COMMON_DIR git -C "$d" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
  [ -n "$gcd" ] && [ "$(realpath -m -- "$gcd")" = "$(realpath -m -- "$ROOT/.git")" ] || exit 0 ;;
esac
IFS= read -r -d '' msg <<EOF || true
已攔截：repo 與 worktree 內的檔案（程式碼、assets、設定、文件）不得用 $tool 直接改，一律寫 Python 腳本以 codemod.py 套用（使用者 2026-12-09；coordinator 也適用；skill reference/scripts.md「產生 assets 與程式碼」）。用 Bash 執行：
python3 -I - <<'PY'
import sys; sys.path.insert(0, "$ROOT/scripts/py")
from codemod import Replace, Create, run
sys.exit(run([Replace("<相對 root 的檔>", "<原文>", "<新文>")], root="<你的 worktree；交接單用 $ROOT>"))
PY
暫時腳本請寫到 /tmp/（例：/tmp/ommd-mod-<主題>.py）或用 stdin（如上），不要放進 repo 或 worktree。新檔用 Create("<檔>", "<內容>")；多處修改放進同一個 list（全有或全無）。看最後一行：CODEMOD OK 即完成，不必再 Read 複查；CODEMOD FAIL 就修腳本重跑。.md／.txt 會擋新增的 \$(cat …)、字面 \\n、內容被清空；文件本身確實要寫出這些字樣時，該筆 Replace／Create 加 allow_text_traps=True。
路徑防護由 codemod 執行：逃出 root、憑證、主 tree 的程式碼與防護設定、出版狀態、changelog（只准 PM 在 changelog-* worktree）、docs/releases/next.md（只准 PM）、review 單（只准 review）會回 CODEMOD FAIL 已拒寫；被拒時改在自己的 worktree 做或交給對應角色。
EOF
deny "${msg%$'\n'}" "codemod"
