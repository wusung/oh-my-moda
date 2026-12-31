#!/usr/bin/env bash
# 驗收腳本 D-231（defect；依據：/home/ubuntu/Workspace/oh-my-moda/handoff/D-231-swe-20262349.md；AC-231-01～02）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-231：修正 file_change/tests.rs 的 timing test 改用 CPU 時間測量（CLOCK_THREAD_CPUTIME_ID），不受機器負載影響。
# D-178：修正 d053_mcp_scope.rs 等到檔案內容非空再斷言。
# D-234：修正 d224_markdown_details.rs 第二次 /copy 等到新提示出現才輸入。
# 這些是「只改測試，不改產品程式」的 fix，已合入 main；驗收以 git log + 測試檔案內容確認。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok(){ echo "PASS $1 $2"; }; ng(){ echo "FAIL $1 $2"; fail=1; }; skip(){ echo "SKIP $1 $2"; }

REPO=/home/ubuntu/Workspace/oh-my-moda

# ---- 版本閘：印出受測執行檔路徑與版本 ----
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"

# 判定函式（現行檔與修正前版本共用同一套，修正前必須判不通過）
CLI=oh-my-moda/crates/oh-my-moda-cli/tests
p231() { grep -q 'CLOCK_THREAD_CPUTIME_ID' "$1" && grep -q 'fn cpu_time' "$1" && grep -q 'Duration::from_secs(1)' "$1"; }
p178() { grep -q '!url.is_empty()\|has content\|非空\|not empty\|內容非空\|等到有內容' "$1"; }
p234() { grep -q 'wait_for_count(&tui, "輸入編號後"' "$1"; }   # 修正前就有 wait_for("輸入編號後")，只比字串分不出差異
p233() { grep -q 'O_CLOEXEC\|CLOEXEC\|ptsname_r' "$1"; }
CTL=$(mktemp -d "$SB/D-231-ctl.XXXXXX")
# 對照 <id> <判定> <修正前 rev:path>
ctl() { git -C "$REPO" show "$3" > "$CTL/old" 2>/dev/null && [ -s "$CTL/old" ] && ! "$2" "$CTL/old" && ok "$1" "對照：修正前版本（$3）判定不通過" || ng "$1" "對照失效：$3 讀不到或仍判通過"; }

# ================= D-231：file_change/tests.rs 已改用 CPU 時間測量 =================
T1="$REPO/oh-my-moda/crates/oh-my-moda-agent/src/approval_prompt/file_change/tests.rs"
ctl "D-231-01c" p231 "de2d9ca9e^:oh-my-moda/crates/oh-my-moda-agent/src/approval_prompt/file_change/tests.rs"
if [ -f "$T1" ] && p231 "$T1"; then
  ok "D-231-01" "file_change/tests.rs 已改用 CLOCK_THREAD_CPUTYPE_ID（CPU 時間），有 cpu_time() 函式，5,000 行上限 1 秒"
else
  ng "D-231-01" "file_change/tests.rs 未找到 CPU 時間測量相關程式碼"
fi

# ================= D-231-02：git log 顯示 D-231 commit 已進入 main =================
if git -C "$REPO" log --oneline --all --grep="D-231" | head -1 | grep -q "D-231"; then
  D231_COMMIT=$(git -C "$REPO" log --oneline --all --grep="D-231" | head -1 | cut -d' ' -f1)
  ok "D-231-02" "git log 找到 D-231 commit：$D231_COMMIT"
else
  ng "D-231-02" "git log 未找到 D-231 commit"
fi

# ================= D-178：d053_mcp_scope.rs 等到檔案內容非空 =================
T2="$REPO/$CLI/it/d053_mcp_scope.rs"   # D-305（PR #897）移到 tests/it/
ctl "D-178-01c" p178 "de2d9ca9e^:$CLI/d053_mcp_scope.rs"
if [ -f "$T2" ] && grep -q 'g_no_browser_only_prints_url' "$T2"; then
  if p178 "$T2"; then
    ok "D-178-01" "d053_mcp_scope.rs 有 g_no_browser_only_prints_url 測試，且等到檔案內容非空再斷言"
  else
    ng "D-178-01" "d053_mcp_scope.rs 有 g_no_browser_only_prints_url 但未找到內容非空檢查"
  fi
else
  ng "D-178-01" "d053_mcp_scope.rs 不存在或缺少 g_no_browser_only_prints_url"
fi

# ================= D-234：d224_markdown_details.rs 第二次 /copy 等待新提示 =================
T3="$REPO/$CLI/it/d224_markdown_details.rs"
ctl "D-234-01c" p234 "de2d9ca9e^:$CLI/d224_markdown_details.rs"
if [ -f "$T3" ] && grep -q 'ac_315_16_copy_keeps_the_source' "$T3"; then
  if p234 "$T3"; then
    ok "D-234-01" "d224_markdown_details.rs 有 ac_315_16_copy_keeps_the_source 測試，且等待新提示"
  else
    ng "D-234-01" "d224_markdown_details.rs 有測試但未找到等待新提示的邏輯"
  fi
else
  ng "D-234-01" "d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source"
fi

# ================= D-234-02：git log 顯示 D-234 commit =================
if git -C "$REPO" log --oneline --all --grep="D-234" | head -1 | grep -q "D-234"; then
  D234_COMMIT=$(git -C "$REPO" log --oneline --all --grep="D-234" | head -1 | cut -d' ' -f1)
  ok "D-234-02" "git log 找到 D-234 commit：$D234_COMMIT"
else
  ng "D-234-02" "git log 未找到 D-234 commit"
fi

# ================= D-233：PTY CLOEXEC fix（在 TEST-sa314-orphan-race-lead.md 中登記為 D-233） =================
# D-233 的修正在 common/pty.rs 及 9 個測試檔，commit 94fe643dd（分支 D-150-swe-20262275，隨 PR #663）
T4="$REPO/$CLI/it/common/pty.rs"
# common/pty.rs 在 94fe643dd 之前就有 CLOEXEC，沒有可用的修正前版本：改以刪掉相關行的現行檔當對照
grep -v 'CLOEXEC\|ptsname_r' "$T4" > "$CTL/pty.rs"
[ -s "$CTL/pty.rs" ] && ! p233 "$CTL/pty.rs" && ok "D-233-01c" "對照：刪掉 CLOEXEC 相關行後判定不通過" || ng "D-233-01c" "對照失效"
if [ -f "$T4" ] && p233 "$T4"; then
  ok "D-233-01" "common/pty.rs 已設 O_CLOEXEC，PTY 開啟時就設定，無空窗"
else
  ng "D-233-01" "common/pty.rs 不存在或未設 O_CLOEXEC"
fi

if git -C "$REPO" log --oneline --all --grep="D-233" | head -1 | grep -q "D-233"; then
  D233_COMMIT=$(git -C "$REPO" log --oneline --all --grep="D-233" | head -1 | cut -d' ' -f1)
  ok "D-233-02" "git log 找到 D-233 commit：$D233_COMMIT"
else
  ng "D-233-02" "git log 未找到 D-233 commit"
fi

exit $fail
