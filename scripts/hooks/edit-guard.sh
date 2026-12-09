#!/bin/bash
# PreToolUse(Edit|Write|MultiEdit) hook。只在 moda 工作階段生效。
# 1 禁止改主 working tree 的程式碼（lib-batch.sh is_code_path：crates/、Cargo.toml／Cargo.lock、*.rs，任何層級）：swe 必須在自己的 worktree 改。
#   起因：2026-12-05 swe-1047、swe-1048 的 cwd 在主 tree，用相對路徑 crates/... 同時改主 tree 的 session.rs，
#   互相改動造成 Edit 一再 "String to replace not found"，並污染主 tree（推進器規則 8 反覆觸發）。
# 2 Edit 的 old_string 不在檔案中：提前擋下並附檔案中最接近的實際內容，要求先 Read 再逐字複製
#   （模型常憑記憶寫 old_string：縮排不同、把換行寫成字面 \n）。
# 1b changelog 只准 PM 在 changelog-* worktree 改（2026-12-06），改完 ff 合入 main。
# 1c review 單 handoff/PR-<n>-review.md 只由 review tab（OMMD_AGENT_ROLE=review）寫、且限開工紀錄的 PR；review tab 不能寫其他檔案。
set -u
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "edit-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }   # 固定 PATH／jq（2026-12-08 審查 H4）
hook_is_agent_session || exit 0   # 先判斷工作階段：非 moda／ommd-moda 直接放行（不讀 stdin、不跑 fail-closed 外殼；2026-12-09 審查 Q2）
hook_failclosed edit "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
. "${BASH_SOURCE[0]%/*}/../lib-batch.sh" 2>/dev/null || { echo "edit-guard：lib-batch.sh 載入失敗，為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }   # is_code_path（程式碼定義與 pr_path_class 共用）
in=$(cat)
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "edit-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
tool=$(jq -r '.tool_name // empty' <<<"$in")
case "$tool" in Edit|Write|MultiEdit|NotebookEdit|Read) ;; *) exit 0 ;; esac   # Read／NotebookEdit 只做下面的受保護路徑檢查（settings.json 的 matcher 需含這兩個工具才會生效）
ROOT=/home/ubuntu/Workspace/oh-my-moda
p=$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' <<<"$in"); cwd=$(jq -r '.cwd // empty' <<<"$in")
[[ "$p" = /* ]] || p=$cwd/$p
deny() { hook_deny edit "${2:-}" "$tool $p" "$1"; }   # <理由> <類別>

# 0 受保護路徑（2026-12-08 安全審查；lib-hook.sh hook_pathclass）：憑證讀寫都擋；主 tree 的防護與建置設定、PR 核准登記寫入擋
cls=$(hook_pathclass "$(hook_norm "$p" "${cwd:-/}")")
case $cls in
  cred) deny "已攔截：不得讀取或寫入憑證檔（~/.config/gh、~/.config/claude-oauth、~/.config/litellm-moda/master_key；AGENTS.md 產品原則「憑證」）。" "cred" ;;
  guard) [ "$tool" = Read ] || deny "已攔截：主 tree 的 scripts/hooks、scripts/git-hooks、.github、oh-my-moda/rust-toolchain.toml、oh-my-moda/.cargo 是防護與建置設定，moda agent 不得直接寫入；請在自己的 worktree 改、走合併單（skill reference/guards.md）。" "guard" ;;
  approved) [ "$tool" = Read ] || deny "已攔截：~/.local/state/oh-my-moda/pr-approved/ 是 PR 核准登記，只由核准流程寫入，agent 不得寫入（skill reference/guards.md）。" "approved" ;;
esac
[ "$tool" = Read ] && exit 0
[ "$tool" = NotebookEdit ] && exit 0

# 1 主 working tree 的程式碼（定義同 lib-batch.sh is_code_path：任何層級的 crates/、Cargo.toml／Cargo.lock、*.rs；2026-12-09 審查 C2）
pn=$(hook_norm "$p" "${cwd:-/}")   # 正規化（..、符號連結）後再比對
case "$pn" in "$ROOT"/*) is_code_path "${pn#"$ROOT"/}" && ISCODE=1 ;; esac
case "${ISCODE:-}" in
  1)
    lbl=$(herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "${HERDR_TAB_ID:-}" '.result.tabs[]|select(.tab_id==$t)|.label')
    wt=$(git -C $ROOT worktree list --porcelain | sed -n 's#^worktree ##p' | grep -E -- "-${lbl:-__none__}(/[^/]+)?\$" | head -1)
    rel=${p#"$ROOT"/}
    if [ -n "$wt" ]; then
      top=$wt; [ -d "$wt/oh-my-moda/crates" ] || top=${wt%/oh-my-moda}   # worktree 建在 <名稱>/oh-my-moda 的情況
      hint="你的 worktree 是 $wt，請改用絕對路徑 $top/$rel（先 Read 該檔）。"
    else
      hint="先用 git -C $ROOT worktree list 找到你自己的 worktree，改用該 worktree 下的絕對路徑（先 Read 該檔）。"
    fi
    deny "已攔截：$rel 在主 working tree（$ROOT），主 tree 的程式碼不得修改（skill reference/lifecycle.md 原 Git Worktree §1；別的 swe 也可能同時在改，會互相覆蓋）。$hint 你的 cwd 是 $cwd，相對路徑會落在主 tree，一律用絕對路徑。" "main-tree" ;;
esac

# 1b changelog 只由 PM 改，在自己從 main 開的 changelog-* worktree 改完直接 ff 合入 main（使用者 2026-12-06：「changelog 統一只能讓 pm 改，在 main 裡面改完 commit。開 WT 改完直接 merge. 不跑其他流程」）
case "$p" in
  */changelog.md|*/CHANGELOG.md)
    lbl=$(herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "${HERDR_TAB_ID:-}" '.result.tabs[]|select(.tab_id==$t)|.label')
    [ "$lbl" = pm ] || deny "已攔截：changelog 只能由 PM 修改（使用者 2026-12-06；skill reference/release.md「changelog 與版本更新」）。你的 tab 是「${lbl:-未知}」：不要改 changelog，需要記錄的使用者可見變化寫在批次報告或交接單，由 PM 統一寫入。" "changelog-not-pm"
    [[ "$p" =~ ^$ROOT-wt/changelog-[A-Za-z0-9._-]+/docs/changelog\.md$ ]] || deny "已攔截：changelog 要在從 main 開的 changelog worktree 改：git -C $ROOT worktree add -b changelog-<部署hash> $ROOT-wt/changelog-<部署hash> main，改 $ROOT-wt/changelog-<部署hash>/docs/changelog.md，commit 後 git -C $ROOT merge --ff-only changelog-<部署hash>，再移除 worktree 與分支；不跑批次／整合（使用者 2026-12-06：「開 WT 改完直接 merge. 不跑其他流程」）。程序見 $ROOT/handoff/RELEASE-NOTES-procedure-pm.md。" "changelog-path" ;;
esac

# 1d 出版計畫 docs/releases/next.md 只由 PM 改（release.sh 只讀 main 上已 commit 的版本；PM 一律用 scripts/release-plan.sh）；
#    出版狀態 ~/.local/state/oh-my-moda/release/（hold、manifest、切點紀錄 cut/、backport 登記）只由腳本寫
case "$p" in
  "$ROOT"/docs/releases/next.md|"$ROOT"-wt/*/docs/releases/next.md)
    lbl=$(herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "${HERDR_TAB_ID:-}" '.result.tabs[]|select(.tab_id==$t)|.label')
    [ "$lbl" = pm ] || deny "已攔截：出版計畫 docs/releases/next.md 只由 PM 以 scripts/release-plan.sh 修改（排除、納入、略過、Hotfix、放棄、版號）。你的 tab 是「${lbl:-未知}」：需要改計畫請寫交接單給 PM。" "plan-not-pm" ;;
  "$HOME"/.local/state/oh-my-moda/release/*|/home/ubuntu/.local/state/oh-my-moda/release/*)
    deny "已攔截：~/.local/state/oh-my-moda/release/ 是出版狀態（hold、合併清單 manifest、切點紀錄 cut/、backport 登記），只由 release.sh／backport-register.sh 寫入；暫停出版由 coordinator 處理。" "release-state" ;;
esac
# 1c review 單 handoff/PR-<n>-review.md 只由 review tab（review-start.sh 以 OMMD_AGENT_ROLE=review 啟動 moda）寫，且只能寫開工紀錄那個 PR 的；
#    review tab 不能寫其他任何檔案（review 判定決定是否合入 main，其他角色寫入等於偽造判定）
rvn=$(awk '{print $1}' "$ROOT/docs/coordination/.review-started" 2>/dev/null)
if [ "${OMMD_AGENT_ROLE:-}" = review ]; then
  [[ -n "$rvn" && "$p" == "$ROOT/handoff/PR-$rvn-review.md" ]] || deny "已攔截：review tab 只讀，唯一可寫的檔案是 $ROOT/handoff/PR-${rvn:-<n>}-review.md（判定寫在 Reply 區）。發現的問題寫進判定，不要改程式碼或其他檔案。" "review-readonly"
elif [[ "$p" =~ /handoff/PR-[0-9]+-review\.md$ ]]; then
  deny "已攔截：$p 是 review agent 的判定單，只有推進器開的 review tab 可以寫（其他角色寫入等於偽造判定）。要退回或放行請在 GitHub 操作或寫 PM 裁決單。" "review-file-not-review"
fi

# 2 Edit 的 old_string 必須逐字存在
[ "$tool" = Edit ] && [ -f "$p" ] || exit 0
old=$(jq -r '.tool_input.old_string // empty' <<<"$in"); [ -n "$old" ] || exit 0
content=$(cat "$p")
[[ "$content" == *"$old"* ]] && exit 0
why=""
if [[ "$old" == *'\n'* ]]; then
  why+="old_string 含字面的 \\n（兩個字元），檔案裡是真正的換行；"
  old=${old//'\n'/$'\n'}
  [[ "$content" == *"$old"* ]] && why+="把 \\n 換成真正的換行後就對得上。"
fi
first=$(grep -m1 -vE '^\s*[{}()]?\s*$' <<<"$old" | sed -E 's/^\s+//; s/\s+$//')
near=""
[ -n "$first" ] && near=$(grep -nF -m3 -- "$first" "$p" | cut -c1-160)
if [ -n "$near" ]; then
  ln=$(head -1 <<<"$near" | cut -d: -f1); s=$(( ln > 3 ? ln - 3 : 1 ))
  ctx=$(sed -n "${s},$((ln + 6))p" "$p" | sed 's/\t/<TAB>/g' | cut -c1-160)
  why+="檔案中「$first」在第 $(cut -d: -f1 <<<"$near" | tr '\n' ' ')行，但前後的縮排／空行與 old_string 不同。第 $s 行起實際內容（行尾無標記；<TAB>=tab）：
$ctx"
else
  why+="檔案中找不到 old_string 的任何一行（「${first:0:80}」），可能改錯檔或內容已被改過。"
fi
deny "已攔截：old_string 不在 $p 中，Edit 會失敗。$why
下一步：Read $p（offset 用上面的行號），old_string 從 Read 輸出逐字複製 1～3 行（不含行號前綴），不要憑記憶或自己重打。" "old-not-found"
