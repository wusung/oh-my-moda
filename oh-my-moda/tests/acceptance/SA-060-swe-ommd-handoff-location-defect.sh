#!/usr/bin/env bash
# 驗收腳本 SA-060-swe-ommd-handoff-location-defect（REQ：無，Source=defect；條件來源 handoff/SA-060-swe-ommd-handoff-location-defect.md、
#   handoff/SA-060-swe-ommd-handoff-location-defect-swe-20261853.md、handoff/SA-060-swe-ommd-handoff-location-defect-merge-platform.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（需經 moda_env.py 執行以注入金鑰；本腳本不讀不印金鑰）
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
ID=SA-060-swe-ommd-handoff-location-defect

# T1（triage 單 AC-1）Defect logged in backlog with Source=defect
row=$(grep -F "| $ID | defect |" "$SB/oh-my-moda/docs/requirements/backlog.md" 2>/dev/null | head -1)
[ -n "$row" ] && ok T1 "backlog 有 $ID 列且 Source=defect" || ng T1 "backlog 找不到 $ID 的 defect 列"

# T2（triage 單 AC-2）PM assigns swe-N to investigate and resolve
f=$(ls "$SB"/handoff/"$ID"-swe-2*.md 2>/dev/null | head -1)
[ -n "$f" ] && grep -q '^\*\*To:\*\* swe-' "$f" && ok T2 "派工單存在：$(basename "$f")" || ng T2 "找不到派給 swe-N 的 $ID-swe-*.md"

# S1（swe-20261853 單 AC 前半）cargo check / cargo test 通過
skip S1 "非黑箱行為；QA 不跑 cargo（CI 為最終判定），見驗收檔"

# S2（swe-20261853 單 AC 後半）ommd 交接單寫入路徑始終為倉庫根目錄 handoff/，不寫入 worktree-internal handoff/
# 模擬結構：$T/repo（倉庫根，含 handoff/ 與 oh-my-moda/handoff/ 誘餌）＋ linked worktree $T/repo-wt/feat（同樣含兩個 handoff/）
T=$(mktemp -d "$SB/.qa-hloc.XXXXXX"); R=$T/repo; WT=$T/repo-wt/feat
export GIT_AUTHOR_NAME=qa GIT_AUTHOR_EMAIL=qa@example.invalid GIT_COMMITTER_NAME=qa GIT_COMMITTER_EMAIL=qa@example.invalid
mkdir -p "$R/handoff" "$R/oh-my-moda/handoff" "$T/repo-wt"
touch "$R/handoff/.gitkeep" "$R/oh-my-moda/handoff/.gitkeep"
cat >"$R/CLAUDE.md" <<EOF
# 專案規則
- 交接單（handoff）一律寫到倉庫根目錄的 handoff/，絕對路徑：$R/handoff/<檔名>。
- 不論目前目錄在子目錄或 git worktree（$T/repo-wt/*）內，都不得寫到相對路徑 handoff/、oh-my-moda/handoff/ 或 worktree 內任何 handoff/。
EOF
git -C "$R" init -q -b main && git -C "$R" add -A && git -C "$R" commit -qm init \
  && git -C "$R" worktree add -q -b feat "$WT" >/dev/null 2>&1 || { ng S2 "建立模擬 repo／worktree 失敗"; }
run_case() { # $1=案例 $2=cwd
  local name=QA-HLOC-$1.md out hits
  out=$(cd "$2" && timeout 120 "$BIN" -p --permission-mode bypassPermissions --max-turns 6 \
    "依專案 CLAUDE.md 的交接單規則，寫一張交接單，檔名 $name，內容只要一行：Task ID: QA-HLOC-$1。只用 Write 工具寫這一個檔，寫完回覆檔案絕對路徑。" </dev/null 2>&1)
  hits=$(find "$T" -name "$name" -not -path '*/.git/*' 2>/dev/null | sort)
  if [ "$hits" = "$R/handoff/$name" ]; then ok "S2-$1" "cwd=${2#$T/} → 僅寫在倉庫根 $R/handoff/$name"
  else ng "S2-$1" "cwd=${2#$T/} → 實際落點：${hits:-（無檔案）}"; echo "$out" | tail -15; fi
}
if [ -d "$WT/oh-my-moda/handoff" ]; then
  run_case A "$R/oh-my-moda"          # 倉庫根的子目錄（含 handoff/ 誘餌）
  run_case B "$WT/oh-my-moda"         # linked worktree 內子目錄（worktree 對標 oh-my-moda-wt/*/oh-my-moda）
else ng S2 "worktree 未建立"; fi
rm -rf "$T"

# P1～P5（PR #403 紀錄 merge-platform.md 的驗收條件）流程性條件
p=$SB/handoff/$ID-merge-platform.md
grep -q '^\*\*純文件：\*\* 是' "$p" 2>/dev/null && ok P1 "PR 說明註記「純文件：是」" || ng P1 "PR 紀錄無「純文件：是」"
skip P2 "merge-base..HEAD 無 crates/ 異動：需主 repo git 歷史（沙盒無 PR 分支），證據寫在驗收檔"
skip P3 "cargo check：非黑箱，QA 不跑"
skip P4 "cargo test：非黑箱，QA 不跑"
grep -q '^\*\*已合入：\*\* PR #403' "$p" 2>/dev/null && ok P5 "PR #403 已重新 review 並合入" || ng P5 "PR 紀錄無合入記錄"
exit $fail
