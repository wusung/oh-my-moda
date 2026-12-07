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
# 最後一行：GUARD PASS <分支> | GUARD FAIL <分支> <原因>
set -uo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda; RS=oh-my-moda; HANDOFF_DIR=$ROOT/handoff
br=${1:?用法：merge-guard.sh <任務分支> [main]}; dev=${2:-main}
git -C $ROOT rev-parse -q --verify "$br^{commit}" >/dev/null || { echo "GUARD FAIL $br 分支不存在"; exit 1; }
mb=$(git -C $ROOT merge-base "$dev" "$br")
task_id=$(echo "$br" | cut -d'-' -f1-2); mr=$HANDOFF_DIR/$task_id-merge-platform.md
fails=()
stray=$(git -C $ROOT diff --name-only --diff-filter=d "$mb" "$br" -- '*.rs' |
       awk -v rs="$RS" '
         {
           path = $0
           # Remove leading rs/ if present (to handle nested structure)
           if (index(path, rs "/") == 1) {
             path = substr(path, length(rs) + 2)
           }
           # Check if the (possibly adjusted) path starts with rs/crates/
           if (index(path, rs "/crates/") != 1) {
             print path
           }
         }' || true)
[ -n "$stray" ] && fails+=("crates/ 外的 .rs 有改動（不會被編譯）：$(tr '\n' ' ' <<<"$stray")")
code=$(git -C $ROOT diff --name-only "$mb" "$br" -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock")
if [ -z "$code" ] && ! grep -q '^\*\*純文件：\*\*\s*是' "$mr" 2>/dev/null; then fails+=("crates/ 沒有任何改動（程式碼任務沒有程式碼）"); fi
read -r add del < <(git -C $ROOT diff --numstat "$mb" "$br" -- "$RS/crates" | awk '{a+=$1; d+=$2} END {print a+0, d+0}')
if [ "$del" -gt "${GUARD_MAX_DEL:-150}" ] && [ "$del" -gt "$add" ] && ! grep -q '^\*\*大量刪除：\*\*' "$mr" 2>/dev/null; then
  top=$(git -C $ROOT diff --numstat "$mb" "$br" -- "$RS/crates" | sort -k2,2nr | head -3 | awk '{printf "%s(-%s) ", $3, $2}')
  fails+=("crates/ 淨刪除 $del 行（新增 $add）：$top——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」")
fi
if [ ${#fails[@]} -eq 0 ]; then echo "GUARD PASS $br（crates/ +$add −$del）"; exit 0; fi
printf -- '- %s\n' "${fails[@]}"; echo "GUARD FAIL $br ${fails[0]}"; exit 1
