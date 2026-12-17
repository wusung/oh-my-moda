#!/usr/bin/env bash
# 驗收腳本 SA-081（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-061-fork-session.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

MODEL="NVIDIA-Nemotron-3-Super-120B-A12B"

# 1 AC-061-01：先建立會話並記下 session ID；再 `--resume <id> --fork-session -p "..."`，
#    `--resume` 列出會話清單應同時存在原 id 與新 id，且新會話歷史含 A、B 兩則。
#    前提需與模型端點建立實際 session；本端點回 HTTP 402（錢包餘額不足），無法建立 session，
#    故不可黑箱觸達。改以原始碼證據（見驗收檔）：app.rs fork_session() 複製歷史並建立新 id，
#    原會話維持不變；整合測試 fork_session.rs 同樣以 scripted mock 驗證。
skip 1 "AC-061-01 模型端點 HTTP 402，無法建立實際 session；原始碼證據見驗收檔（app.rs fork_session / tests/fork_session.rs）"

# 2 AC-061-02：執行 `--resume <id> --fork-session -p "test"` 後，`--resume <id> -p "again"` 進入的仍是原會話，
#    歷史不包含分叉後的內容。同樣需模型端點建立 session，不可黑箱觸達；改以原始碼證據。
skip 2 "AC-061-02 模型端點 HTTP 402，無法建立實際 session；原始碼證據見驗收檔（app.rs fork_session 保留原會話 / tests/fork_session.rs）"

# 3 AC-061-03：執行 `--fork-session -p "test"`（未搭配 --resume/--continue），系統應回報警告且不建立新會話，退出碼 0。
out=$(timeout 20 "$BIN" --fork-session -p "test" </dev/null 2>&1)
code=$?
if printf '%s\n' "$out" | grep -qF 'Warning: --fork-session has no effect without --resume or --continue' && [ "$code" -eq 0 ]; then
  ok 3 "未搭配 --resume/--continue 時回報警告且退出碼為 0，不建立新會話"
else
  ng 3 "未回報預期警告或退出碼非 0（code=$code）"
  printf '%s\n' "$out" | head -20
fi

exit $fail
