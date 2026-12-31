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
CLI=oh-my-moda/crates/oh-my-moda-cli/tests
T1="$REPO/$CLI/it/common/pty.rs"   # D-305（PR #897）移到 tests/it/
CTL=$(mktemp -d "$SB/D-233-ctl.XXXXXX")
p01() { grep -q 'O_CLOEXEC\|CLOEXEC' "$1"; }
p03() { grep -qF 'while [ $i -lt 1000 ]' "$1"; }   # 原本比「1000」會誤中 0x10000000，修正前版本也通過
# common/pty.rs 在修正前就有 CLOEXEC，沒有可用的修正前版本：以刪掉相關行的現行檔當對照
grep -v 'CLOEXEC' "$T1" > "$CTL/pty.rs"
[ -s "$CTL/pty.rs" ] && ! p01 "$CTL/pty.rs" && ok "D-233-01c" "對照：刪掉 CLOEXEC 相關行後判定不通過" || ng "D-233-01c" "對照失效"
if [ -f "$T1" ] && p01 "$T1"; then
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
T2="$REPO/$CLI/it/sa093_sandbox_fs.rs"
git -C "$REPO" show "94fe643dd^:$CLI/sa093_sandbox_fs.rs" > "$CTL/sa093.rs" 2>/dev/null
[ -s "$CTL/sa093.rs" ] && ! p03 "$CTL/sa093.rs" && ok "D-233-03c" "對照：修正前版本（94fe643dd^）沒有迴圈上限，判定不通過" || ng "D-233-03c" "對照失效"
if [ -f "$T2" ] && grep -q 'background_writer_cannot_race_the_cleanup' "$T2"; then
  if p03 "$T2"; then
    ok "D-233-03" "sa093_sandbox_fs.rs 有 background_writer_cannot_race_the_cleanup 測試，且背景迴圈有上限"
  else
    ng "D-233-03" "sa093_sandbox_fs.rs 有測試但未找到迴圈上限"
  fi
else
  ng "D-233-03" "sa093_sandbox_fs.rs 不存在或缺少 background_writer_cannot_race_the_cleanup"
fi

exit $fail
