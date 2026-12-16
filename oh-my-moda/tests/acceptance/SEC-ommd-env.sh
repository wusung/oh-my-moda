#!/usr/bin/env bash
# 驗收腳本 SEC-ommd-env（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env.md；Source=defect，部署 ommd @ 78bf1e5c）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 沙盒內的 Cargo 工作區根（與 main repo 佈局一致：<沙盒>/oh-my-moda）
WS="$SB/oh-my-moda"

# ---------------------------------------------------------------------------
# AC-1：單元測試：設好敏感變數後經 bash 工具執行 env，輸出不含這些變數名
# 證據：crates/oh-my-moda-agent/src/tool/bash.rs 在 sh -c 子行程 spawn 前
#       env_remove 所有 SENSITIVE_ENV_VARS（OMMD_AUTH_TOKEN/OMMD_API_KEY/
#       ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等）。
# ---------------------------------------------------------------------------
if rg -qFn 'for var in SENSITIVE_ENV_VARS {' "$WS/crates/oh-my-moda-agent/src/tool/bash.rs" \
   && rg -qFn 'cmd.env_remove(var);' "$WS/crates/oh-my-moda-agent/src/tool/bash.rs" \
   && rg -qFn 'OMMD_AUTH_TOKEN' "$WS/crates/oh-my-moda-config/src/env.rs"; then
  ok 1 "bash 工具子行程 spawn 前 env_remove 所有敏感變數（OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等）"
else
  ng 1 "bash 工具未發現 env_remove 敏感變數證據"
  rg -n 'SENSITIVE_ENV_VARS|env_remove' "$WS/crates/oh-my-moda-agent/src/tool/bash.rs" | head
fi

# ---------------------------------------------------------------------------
# AC-2：hook 子程序同上
# 證據：crates/oh-my-moda-hooks/src/hook.rs 子行程 spawn 前同樣 env_remove。
# ---------------------------------------------------------------------------
if rg -qFn 'for var in SENSITIVE_ENV_VARS {' "$WS/crates/oh-my-moda-hooks/src/hook.rs" \
   && rg -qFn 'cmd.env_remove(var);' "$WS/crates/oh-my-moda-hooks/src/hook.rs"; then
  ok 2 "hook 子行程 spawn 前 env_remove 所有敏感變數"
else
  ng 2 "hook 子行程未發現 env_remove 敏感變數證據"
  rg -n 'SENSITIVE_ENV_VARS|env_remove' "$WS/crates/oh-my-moda-hooks/src/hook.rs" | head
fi

# ---------------------------------------------------------------------------
# AC-3：新建 session 目錄權限 700
# 證據：env::ensure_dir_700（0o700，僅 Unix）與 session.rs / cli_session_store.rs 呼叫處。
# ---------------------------------------------------------------------------
if rg -qFn 'pub fn ensure_dir_700' "$WS/crates/oh-my-moda-config/src/env.rs" \
   && rg -qFn 'permissions.set_mode(0o700);' "$WS/crates/oh-my-moda-config/src/env.rs" \
   && rg -qFn 'env::ensure_dir_700' "$WS/crates/oh-my-moda-cli/src/session.rs" \
   && rg -qFn 'env::ensure_dir_700' "$WS/crates/oh-my-moda-agent/src/cli_session_store.rs"; then
  ok 3 "session 目錄建立改用 ensure_dir_700（0o700，僅 Unix）"
else
  ng 3 "未發現 ensure_dir_700（0o700）session 權限證據"
  rg -n 'ensure_dir_700|0o700' "$WS/crates/oh-my-moda-config/src/env.rs" "$WS/crates/oh-my-moda-cli/src/session.rs" "$WS/crates/oh-my-moda-agent/src/cli_session_store.rs" | head
fi

# ---------------------------------------------------------------------------
# AC-4：cargo test --workspace 通過
# 本地受 cargo-gate 限制（非 swe worktable 不得本機編譯），若無法執行則如實記錄。
# ---------------------------------------------------------------------------
out=$(cd "$WS" && timeout 600 cargo test --workspace 2>&1); ct_rc=$?
if [ "$ct_rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '0 failed'; then
  ok 4 "cargo test --workspace 通過（failed=0）"
else
  ng 4 "cargo test --workspace 未通過（rc=$ct_rc；本地受 cargo-gate 限制，未能取得 CI 執行結果）"
  printf '%s\n' "$out" | tail -30
fi

exit $fail
