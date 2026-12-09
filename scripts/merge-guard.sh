#!/usr/bin/env bash
# 合併前檢查（platform 批次步驟 2，每個任務分支 merge 前執行；使用者 2026-12-07：「你幫忙修好，包含流程與現況 再出」）。
# 起因（2026-12-06～07）：
#   - SA-016 分支解衝突時把 crates/ 整個採用舊版，合入後遺失 551 行他人程式碼（SA-200／D-023），批次 build／test 全過沒擋到。
#   - SA-016、SA-061 把程式碼寫在不會被編譯的 oh-my-moda/main.rs，crates/ 毫無改動卻通過批次。
# 用法：merge-guard.sh <任務分支> [主幹參照，預設 main]
# 檢查（以主幹（main）與分支的 merge-base 為基準，看分支「淨改動」）：
#   1. crates/ 外的 .rs 檔有新增／修改 → FAIL（不會被編譯，等於沒實作；刪除殘留檔不算）
#   2. crates/ 與 Cargo.* 完全沒有改動 → FAIL（程式碼任務沒有程式碼）；合併單寫「**純文件：** 是」者略過
#   3. crates/ 淨刪除 > GUARD_MAX_DEL（預設 150）行，且刪除行數 > 新增行數 → FAIL（疑似解衝突蓋掉他人程式碼）；
#      合併單寫「**大量刪除：** <理由>」者放行
#   4. 出版線修正分支（RELEASE-v<X.Y.Z>-<slug>、<key>-backport-v<X.Y.Z>；使用者 2026-12-09）：改到 .github/、scripts/，或非新增檔單檔增刪 > GUARD_FIX_MAX_LINES
#      （預設 300，疑似 rustfmt 式整檔格式化）→ FAIL，請拆單（lib-batch.sh fix_scope_check；FIX-LOOP cherry-pick 衝突起因）
#   5. 新增 bash 邏輯（scripts/py/bash_lint.py，merge-base..分支、生效時間後的非 merge commit）→ FAIL，原因列前 5 筆違規
#   分支名：<TaskID>-…，或 RELEASE-v<X.Y.Z>-<slug>（配任何 Task ID；合併單路徑由 batch-merge.sh 以 MERGE_DOC 傳入）
# 最後一行：GUARD PASS <分支> | GUARD FAIL <分支> <原因>
set -uo pipefail
. "$(cd "$(dirname "$0")" && pwd)/lib-batch.sh"
ROOT=/home/ubuntu/Workspace/oh-my-moda; RS=oh-my-moda; HANDOFF_DIR=$ROOT/handoff
br=${1:?用法：merge-guard.sh <任務分支> [main]}; dev=${2:-main}
git -C $ROOT rev-parse -q --verify "$br^{commit}" >/dev/null || { echo "GUARD FAIL $br 分支不存在"; exit 1; }
mb=$(git -C $ROOT merge-base "$dev" "$br")
# backport 分支從出版線（最新 rc／正式版）開出：範圍檢查（4）的基準改用與 release/v<X.Y.Z>（或 hotfix/v<X.Y.Z>）的 merge-base，不把本線既有的 cherry-pick 算進去
sb=$mb
if [[ $br =~ -backport-v([0-9]+\.[0-9]+\.[0-9]+)$ ]]; then
  for x in "release/v${BASH_REMATCH[1]}" "hotfix/v${BASH_REMATCH[1]}"; do
    git -C $ROOT rev-parse -q --verify "refs/heads/$x" >/dev/null && { sb=$(git -C $ROOT merge-base "$x" "$br"); break; }; done
fi
task_id=$(echo "$br" | cut -d'-' -f1-2); mr=${MERGE_DOC:-$HANDOFF_DIR/$task_id-merge-platform.md}   # MERGE_DOC：batch-merge.sh 傳入表格上的合併單（修正分支名不是 <TaskID>-… 時）
fails=()
stray=$(git -C $ROOT diff --name-only --diff-filter=d "$mb" "$br" -- '*.rs' |
       grep -v "^$RS/crates/" |
       grep -v "^$RS/$RS/crates/" || true)
[ -n "$stray" ] && fails+=("crates/ 外的 .rs 有改動（不會被編譯）：$(tr '\n' ' ' <<<"$stray")")
code=$(git -C $ROOT diff --name-only "$mb" "$br" -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock")
if [ -z "$code" ] && ! grep -q '^\*\*純文件：\*\*\s*是' "$mr" 2>/dev/null; then fails+=("crates/ 沒有任何改動（程式碼任務沒有程式碼）"); fi
read -r add del < <(git -C $ROOT diff --numstat "$mb" "$br" -- "$RS/crates" | awk '{a+=$1; d+=$2} END {print a+0, d+0}')
if [ "$del" -gt "${GUARD_MAX_DEL:-150}" ] && [ "$del" -gt "$add" ] && ! grep -q '^\*\*大量刪除：\*\*' "$mr" 2>/dev/null; then
  top=$(git -C $ROOT diff --numstat "$mb" "$br" -- "$RS/crates" | sort -k2,2nr | head -3 | awk '{printf "%s(-%s) ", $3, $2}')
  fails+=("crates/ 淨刪除 $del 行（新增 $add）：$top——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」")
fi
if fix_branch_scoped "$br"; then
  while IFS= read -r x; do [ -n "$x" ] && fails+=("出版線修正分支範圍過大：$x——請拆單：本分支只留讓出版線恢復的最小修正，.github/、scripts/ 與格式化另開任務走 main 的一般流程（不進出版線）"); done < <(fix_scope_check $ROOT "$sb" "$br")
fi
bl=$(python3 -I "$ROOT/scripts/py/bash_lint.py" "$mb" "$br" --repo "$ROOT" --brief 5) || fails+=("新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：$bl")   # 5. merge-base(main, 分支)..分支
if [ ${#fails[@]} -eq 0 ]; then echo "GUARD PASS $br（crates/ +$add −$del）"; exit 0; fi
printf -- '- %s\n' "${fails[@]}"; echo "GUARD FAIL $br ${fails[0]}"; exit 1
