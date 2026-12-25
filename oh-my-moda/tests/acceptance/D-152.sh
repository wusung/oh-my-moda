#!/usr/bin/env bash
# 驗收腳本 D-152（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md FR-189-02、FR-189-07；條件來源：backlog D-152＋handoff/D-152-swe-20262249.md 驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離 HOME（INCIDENT-claude-json-purge）：使用者層設定 ~/.ommd/settings.json 落在沙盒。
# 金鑰已由 moda_env.py 注入環境（OMMD_AUTH_TOKEN），本腳本不讀金鑰檔。
export HOME="$SB/D-152-home"; mkdir -p "$HOME"
ROOT="$SB/D-152-work"; rm -rf "$ROOT"; mkdir -p "$ROOT"

# 建立測試 repo：main 位於 M1；feat 分支多一個 commit F2 並為目前 HEAD。
# fresh 的基礎應為 main（M1），head 的基礎應為 HEAD（F2）。
mk_repo() {
  rm -rf "$1"; mkdir -p "$1"; cd "$1" || exit 2
  git init -q -b main
  git config user.email qa-d152@example.com; git config user.name qa-d152
  echo m1 > f.txt; git add f.txt; git commit -qm m1
  git checkout -qb feat; echo f2 >> f.txt; git commit -qam f2
  cd "$SB" || exit 2
}

# run_case <編號> <說明> <設定檔內容，NONE 表示不建立檔案> <預期基礎：main|feat>
run_case() {
  local id=$1 desc=$2 settings=$3 want=$4 d="$ROOT/case$1" name="d152-$1"
  mk_repo "$d"
  rm -rf "$HOME/.ommd"; mkdir -p "$HOME/.ommd"
  if [ "$settings" != NONE ]; then printf '%s\n' "$settings" > "$HOME/.ommd/settings.json"; fi
  out=$(cd "$d" && timeout 120 "$BIN" --permission-mode bypassPermissions -p "請呼叫 EnterWorktree 工具，name 填 $name，完成後只回報工具回傳的 message 原文" </dev/null 2>&1); code=$?
  wt="$d/.claude/worktrees/worktree-$name"
  if [ ! -d "$wt" ]; then
    ng "$id" "$desc：未建立 worktree（rc=$code）"; echo "$out" | tail -8; return
  fi
  got=$(git -C "$wt" rev-parse HEAD); main_sha=$(git -C "$d" rev-parse main); feat_sha=$(git -C "$d" rev-parse feat)
  if [ "$want" = main ]; then exp=$main_sha; else exp=$feat_sha; fi
  if [ "$got" = "$exp" ]; then
    ok "$id" "$desc：建立成功，分支基礎為 $want（HEAD=${got:0:9}）"
  else
    ng "$id" "$desc：建立成功但基礎錯誤（HEAD=${got:0:9}，main=${main_sha:0:9}，feat=${feat_sha:0:9}）"
  fi
}

# 1 無設定檔：預設 fresh（main）
run_case 1 "無設定檔" NONE main
# 2 設定檔沒有 worktree 區段：預設 fresh（main）
run_case 2 "設定檔沒有 worktree 區段" '{}' main
# 3 "worktree": {}：預設 fresh（main）
run_case 3 "worktree 區段為空物件" '{"worktree":{}}' main
# 4 baseRef fresh：main
run_case 4 "baseRef=fresh" '{"worktree":{"baseRef":"fresh"}}' main
# 5 baseRef head：HEAD（feat）
run_case 5 "baseRef=head" '{"worktree":{"baseRef":"head"}}' feat
# 6 baseRef 空字串：視為未設，預設 fresh（main）
run_case 6 "baseRef=空字串" '{"worktree":{"baseRef":""}}' main

exit $fail
