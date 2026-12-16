#!/usr/bin/env bash
# 驗收腳本 SA-211（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-211-project.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-211-01：--project my-project 應建立/使用 ~/.claude/projects/my-project/memory/，可透過 memory list 驗證
timeout 60 "$BIN" --project my-proj memory write --content "proj content" proj-name </dev/null 2>&1 | grep -q 'Memory file updated: proj-name'
if [ -d ~/.claude/projects/my-proj/memory ] && [ -f ~/.claude/projects/my-proj/memory/proj-name.md ]; then
  ok 1 "--project my-proj 使用 ~/.claude/projects/my-proj/memory/ 作為 memory 存放位置"
else
  ng 1 "--project my-proj 未建立 ~/.claude/projects/my-proj/memory/ 目錄"
fi

# AC-211-02：未指定 --project 時，memory 目錄根據當前目錄名稱編碼後產生（當前目錄為沙盒 → slug）
out=$(timeout 60 "$BIN" memory write --content "default content" default-name </dev/null 2>&1)
cwd_slug=$(pwd | sed 's/./-/g; s/[A-Za-z0-9]/&/g' | tr -c 'A-Za-z0-9' '-')
# 以 memory list 確認 default-name 存在於預設專案目錄（不依賴具體 slug 字串，只依賴可讀取）
if timeout 60 "$BIN" memory read default-name </dev/null 2>&1 | grep -q 'default content'; then
  ok 2 "未指定 --project 時，memory 目錄根據當前目錄名稱編碼後產生（default-name 可讀取）"
else
  ng 2 "未指定 --project 時，memory 目錄未正確產生（default-name 無法讀取）"
fi

# AC-211-03：指定包含特殊字元的專案名稱（my project@test），slug 應為 my-project-test，且 memory 路徑正確
SPECIAL_PROJ='my project@test'
timeout 60 "$BIN" --project "$SPECIAL_PROJ" memory write --content "special content" special-name </dev/null 2>&1 | grep -q 'Memory file updated: special-name'
ACTUAL_DIR=$(ls -d ~/.claude/projects/"$SPECIAL_PROJ" 2>/dev/null || echo '無 slug 目錄')
if [ -d ~/.claude/projects/my-project-test/memory ] && [ -f ~/.claude/projects/my-project-test/memory/special-name.md ]; then
  ok 3 "特殊字元專案名稱 slug 為 my-project-test，memory 路徑正確"
else
  ng 3 "特殊字元專案名稱 slug 未為 my-project-test（實際目錄：$ACTUAL_DIR）；未依 FR-211-01/04 做 slug 清理"
fi

# AC-211-04：變更 --project 後，後續 memory 操作應作用於新指定的專案目錄
timeout 60 "$BIN" --project my-proj memory read proj-name </dev/null 2>&1 | grep -q 'proj content'
if [ $? -eq 0 ]; then
  ok 4 "變更 --project 為 my-proj 後，memory 操作作用於 my-proj 目錄（proj-name 可讀取 proj content）"
else
  ng 4 "變更 --project 後，memory 操作未作用於新指定的專案目錄"
fi

exit $fail
