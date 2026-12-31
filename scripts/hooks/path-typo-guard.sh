#!/bin/bash
# PreToolUse(Write|Edit|Bash) hook：禁止寫入拼錯的目錄（oh-my-odda 等）。只在 moda 工作階段生效。
# 讀取、diff、git rm、git mv（移出錯誤目錄）放行，供整併使用。
# 另擋：非 review 角色以 shell 寫入 review 判定單 handoff/PR-<n>-review.md。
set -u
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "path-typo-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }   # 固定 PATH／jq（2026-12-08 審查 H4）
hook_is_agent_session || exit 0   # 先判斷工作階段：非 moda／ommd-moda 直接放行（不讀 stdin、不跑 fail-closed 外殼；2026-12-09 審查 Q2）
hook_failclosed path-typo "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
in=$(cat)
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "path-typo-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
BAD='oh-my-odda|oh-my-mdoa|oh-my-omoda|oh-my-omda'
tool=$(jq -r '.tool_name // empty' <<<"$in")
deny() { hook_deny path-typo typo-path "$1" "已攔截：路徑含拼錯的目錄名（$(grep -oE "$BAD" <<<"$1" | head -1)）。專案根目錄是 /home/ubuntu/Workspace/oh-my-moda，Rust workspace 是其下的 oh-my-moda/；REQ 文件唯一位置 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/。請改用正確路徑。"; }
# 放錯層的目錄（2026-12-05：cwd 在 Rust workspace oh-my-moda/ 時用相對路徑寫 handoff/、docs/coordination/，
# 產生 oh-my-moda/handoff/、oh-my-moda/docs/coordination/；正確位置在專案根目錄）
R=/home/ubuntu/Workspace/oh-my-moda
cwd=$(jq -r '.cwd // empty' <<<"$in")
deny_inner() { hook_deny path-typo inner-dir "$1" "已攔截：放錯層的路徑。交接單寫 $R/handoff/、coordination 紀錄寫 $R/docs/coordination/、backlog 與 REQ 寫 $R/oh-my-moda/docs/requirements/、CLI 程式碼在 $R/oh-my-moda/crates/oh-my-moda-cli/src/main.rs（$R/oh-my-moda/main.rs 不會被編譯）。一律用絕對路徑。"; }
# 2026-12-07 起另擋：根目錄 docs/requirements/（backlog／REQ 正本在 oh-my-moda/docs/requirements/；c54647d 寫錯層把正本清空）、
# 殘留檔 oh-my-moda/main.rs（不屬任何 crate、不會被編譯；SA-016/061/204/011/062 把實作寫在這裡）
inner() { local x=$1; [[ "$x" == /* ]] || x="$cwd/$x"; [[ "$x" == "$R/oh-my-moda/handoff/"* || "$x" == "$R/oh-my-moda/docs/coordination/"* || "$x" == "$R/docs/requirements/"* || "$x" == "$R/oh-my-moda/main.rs" ]]; }
# 2026-12-24 REFAC-docs 批 0：內層 oh-my-moda/docs/{notes,qa,test-reports,releases,batches}/ 不得新增檔案（含 worktree；改既有檔、刪除、移出放行），
# 理由寫出外層正確路徑。判斷在 scripts/py/inner_docs_guard.py（與 git pre-commit、task_guard 同一份規則）；輸入不含這些字樣不跑 python
if grep -q docs <<<"$in" && grep -qE 'notes|qa|test-reports|releases|batches' <<<"$in"; then
  why=$(python3 -I "${BASH_SOURCE[0]%/*}/../py/inner_docs_guard.py" hook --root "$R" <<<"$in" 2>&1); rc=$?
  what=$(jq -r '.tool_input.file_path // .tool_input.path // .tool_input.notebook_path // .tool_input.command // empty' <<<"$in")
  [ "$rc" = 1 ] && hook_deny path-typo inner-docs "$what" "$why"
  [ "$rc" = 0 ] || hook_deny path-typo inner-docs-err "$what" "path-typo-guard：inner_docs_guard.py 失敗（rc=$rc：${why:0:200}），為安全起見擋下；請回報 coordinator 修 hook"
fi
case "$tool" in
  Write|Edit|MultiEdit|NotebookEdit)
    p=$(jq -r '.tool_input.file_path // .tool_input.path // .tool_input.notebook_path // empty' <<<"$in")   # bash-ok: D-183 ommd 的 Write/Read/Edit 送 path，CC 送 file_path，兩者都讀
    inner "$p" && deny_inner "$p"
    grep -qE "$BAD" <<<"$p" && deny "$p" ;;
  Bash)
    c=$(jq -r '.tool_input.command // empty' <<<"$in")
    # 重導向／tee 寫到放錯層的目錄
    while read -r t; do [ -n "$t" ] && inner "$t" && deny_inner "$c"; done < <(grep -oP '(>>?|\btee(\s+-a)?)\s*\K[^\s;&|]+' <<<"$c" | tr -d "\"'")
    # 共用樣式：WV＝shell 寫入動詞（後接目標路徑）；CM＝Python open() 的第一個參數——只比對路徑參數，內文提到檔名不算（2026-12-09 審查；codemod 於 2026-12-10 移除，不再比對 Replace／Create）
    # 動詞前須為行首、空白、分隔符號、引號或路徑斜線，後面須為空白／重導向／引號：`x-rm-guard` 這類名稱裡的 rm 不是指令（2027-01-01 誤擋唯讀 rg）
    VB="(^|[[:space:];&|({\`\"'/\\])"; VE="([[:space:]<>\"']|$)"
    WV="(>>?|${VB}tee${VE}[^;&|]*|\b(sed|perl)\b[^;&|]*\s-i[^;&|]*|${VB}(cp|mv|install|truncate|touch|ln|rm|dd|rsync)${VE}[^;&|]*)\s*[\"']?\S*"
    CM="\bopen\(\s*[rbuf]*[\"'][^\"']*"
    # backlog.md 只能用 Edit 工具改（使用者 2026-12-10 移除 codemod、回到 Claude Code 原生 Edit／Write；2026-12-07：PM 以 sed 改 backlog，兩次把整張表的 | 刪光、刪掉 SA-210 列，另一次把 env 輸出附加進去）
    if grep -q 'backlog\.md' <<<"$c" && ! grep -qE '^\s*git( -C \S+)? (restore|show|diff|log|add|commit)\b' <<<"$c" \
       && grep -qE "\b(sed|perl)\b[^;&|]*\s-i|${WV}backlog\.md|\bopen\(\s*[rbuf]*[\"'][^\"']*backlog\.md[\"']|write_text" <<<"$c"; then
      hook_deny path-typo backlog-shell "$c" "已攔截：backlog.md 只能用 Edit 工具修改（先 Read，old_string 從 Read 輸出逐字複製一整列，一次改一列）。不得用 sed／awk／重導向／tee／cp／python open() 改寫——2026-12-07 這樣做兩次把整張表的 | 刪光並刪掉 SA-210 列。改壞了：git -C $R restore --source=HEAD -- oh-my-moda/docs/requirements/backlog.md 後用 Edit 逐列重做。"
    fi
    # 出版計畫 next.md 只能用 scripts/release-plan.sh 改；出版狀態目錄只由腳本寫
    if grep -qE 'docs/releases/next\.md|\.local/state/oh-my-moda/release/' <<<"$c" && ! grep -qE '^\s*git( -C \S+)? (show|diff|log|add|commit)\b' <<<"$c" \
       && grep -qE "${WV}(docs/releases/next\.md|\.local/state/oh-my-moda/release/)|${CM}(next\.md[\"']|oh-my-moda/release/)|write_text" <<<"$c"; then
      hook_deny path-typo release-plan-shell "$c" "已攔截：出版計畫 docs/releases/next.md 只能由 PM 以 bash $R/scripts/release-plan.sh 修改（會驗證並 commit；release.sh 只讀 main 上的版本）；~/.local/state/oh-my-moda/release/（hold、manifest、切點紀錄 cut/、backport 登記）只由 release.sh／backport-register.sh 寫入。"
    fi
    # review 單 handoff/PR-<n>-review.md 只由 review tab 寫（review tab 沒有 Bash；其他角色以 shell 寫入等於偽造判定）
    if [ "${OMMD_AGENT_ROLE:-}" != review ] && grep -qE 'PR-[0-9]+-review\.md' <<<"$c" \
       && grep -qE "${WV}PR-[0-9]+-review\.md|${CM}PR-[0-9]+-review\.md[\"']|write_text" <<<"$c"; then
      hook_deny path-typo review-file-shell "$c" "已攔截：handoff/PR-<n>-review.md 是 review agent 的判定單，只有推進器開的 review tab 可以寫；其他角色不得以 shell 寫入、複製、移動或刪除（等於偽造判定）。"
    fi
    grep -qE "$BAD" <<<"$c" || exit 0
    grep -qE "git( -C \S+)? (rm|mv)\b" <<<"$c" && exit 0
    grep -qE "(mkdir|touch|tee)[^;&|]*($BAD)|>>?\s*\S*($BAD)|\b(cp|mv|rsync)\b[^;&|]*\s\S*($BAD)\S*/?\s*($|[;&|])" <<<"$c" && deny "$c" ;;
esac
exit 0
