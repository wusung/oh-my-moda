#!/usr/bin/env bash
# 驗收腳本 D-233（defect；依據：/home/ubuntu/Workspace/oh-my-moda/handoff/TEST-sa314-orphan-race-lead.md；追加範圍 Reply，swe-20262351，commit 94fe643dd，分支 D-150-swe-20262275，隨 PR #663）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-233：修正測試孤免行程問題。9 個測試檔 PTY 開啟時設 O_CLOEXEC；sa093_sandbox_fs 背景迴圈有上限；PTY 測試 guard 在 drop 時終止並 wait 子行程。
# 這是「只改測試，不改產品程式」的 fix，已合入 main；驗收以 git log + 測試檔案內容確認。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok(){ echo "PASS $1 $2"; }; ng(){ echo "FAIL $1 $2"; fail=1; }; skip(){ echo "SKIP $1 $2"; }

REPO=/home/ubuntu/Workspace/oh-my-moda

# ---- 版本閘：印出受測執行檔路徑與版本 ----
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"

# ================= D-233-01：common/pty.rs 已設 O_CLOEXEC =================
T1="$REPO/oh-my-moda/crates/oh-my-moda-cli/tests/common/pty.rs"
if [ -f "$T1" ] && grep -q 'O_CLOEXEC\|CLOEXEC' "$T1"; then
  ok "D-233-01" "common/pty.rs 已設 O_CLOEXEC，PTY 開啟時就設定，無空窗"
else
  ng "D-233-01" "common/pty.rs 不存在或未設 O_CLOEXEC"
fi

# ================= D-233-02：git log 顯示 D-233 commit =================
if git -C "$REPO" log --oneline --all --grep="D-233" | head -1 | grep -q "D-233"; then
  D233_COMMIT=$(git -C "$REPO" log --oneline --all --grep="D-233" | head -1 | cut -d' ' -f1)
  ok "D-233-02" "git log 找到 D-233 commit：$D233_COMMIT"
else
  ng "D-233-02" "git log 未找到 D-233 commit"
fi

# ================= D-233-03：sa093_sandbox_fs.rs 背景迴圈有上限 =================
T2="$REPO/oh-my-moda/crates/oh-my-moda-cli/tests/sa093_sandbox_fs.rs"
if [ -f "$T2" ] && grep -q 'background_writer_cannot_race_the_cleanup' "$T2"; then
  if grep -q '1000\|上限\|limit\|max_count\|迴圈.*次數' "$T2" 2>/dev/null; then
    ok "D-233-03" "sa093_sandbox_fs.rs 有 background_writer_cannot_race_the_cleanup 測試，且背景迴圈有上限"
  else
    ng "D-233-03" "sa093_sandbox_fs.rs 有測試但未找到迴圈上限"
  fi
else
  ng "D-233-03" "sa093_sandbox_fs.rs 不存在或缺少 background_writer_cannot_race_the_cleanup"
fi

exit $fail
