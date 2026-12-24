#!/usr/bin/env bash
# 驗收腳本 D-197（REQ：無，Source=defect；驗收條件依 backlog D-197 列）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 條件 1 為原始碼檢查（rg），寫在驗收檔，不放進本腳本。條件 2 需 cargo 編譯，本機 cargo_gate 擋編譯時輸出 SKIP。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/D-197-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

REPO=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda
MANIFEST="$REPO/crates/oh-my-moda-cli/Cargo.toml"
TESTS="sa201_paste_collapse sa154_interactive_rendering d023_interactive_tool_rendering d064_default_model sa096_statusline sa202_interactive_tools sa074_run_loop"
LOGS="$SB/D-197-logs"; mkdir -p "$LOGS"
# 只讀既有 rustup／cargo 安裝，避免 HOME 改到沙盒後重抓依賴
export CARGO_HOME=${CARGO_HOME:-/home/ubuntu/.cargo} RUSTUP_HOME=${RUSTUP_HOME:-/home/ubuntu/.rustup}

# 1 原始碼檢查：（見驗收檔）rg 'libc::ptsname\(' 於 crates/ 無結果
skip 1 "原始碼證據，未黑箱：rg 'libc::ptsname\(' $REPO/crates（結果寫於驗收檔）"

# 2 7 檔並行連跑 20 次無失敗
pre=$(timeout 300 cargo test --manifest-path "$MANIFEST" --test sa201_paste_collapse --no-run 2>&1); prc=$?
if [ $prc -ne 0 ] && { grep -q 'CARGO-GATE BLOCK' <<<"$pre" || [ $prc -eq 3 ]; }; then
  skip 2 "環境限制：cargo_gate 擋本機編譯（主 tree／沙盒），無法本機執行 cargo test；需 CI build-test 或 worktree 內 cargo test 紀錄"
  echo "$pre" | tail -3
  exit $fail
fi
if [ $prc -ne 0 ]; then
  ng 2 "cargo test --no-run 失敗（非 cargo_gate 擋）"; echo "$pre" | tail -20
  exit 1
fi

bad=0
for i in $(seq 1 20); do
  pids=()
  for t in $TESTS; do
    timeout 900 cargo test --manifest-path "$MANIFEST" --test "$t" >"$LOGS/r$i-$t.log" 2>&1 &
    pids+=($!)
  done
  for p in "${pids[@]}"; do wait "$p" || bad=$((bad+1)); done
done
if [ $bad -eq 0 ]; then ok 2 "7 檔並行連跑 20 次無失敗"
else ng 2 "7 檔並行連跑 20 次，失敗行程數 $bad；見 $LOGS"; fi
exit $fail
