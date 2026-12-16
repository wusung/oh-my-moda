#!/usr/bin/env bash
# 驗收腳本 SA-065（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-065-doctor-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# ommd doctor 子命令並未被 clap 暴露為頂級子命令（`ommd --help` 僅列 forward-subagent/agent-prompt/subagent/instance/session/memory/plugin/help，
# 未列 doctor/mcp）。執行 `ommd doctor` 被當作互動模式 positional prompt 送往模型端點，model=moda 回 HTTP 400，doctor 診斷報告不會產生。
# 此為實作層缺陷：doctor 與 mcp 子命令在 clap Args 中有定義（crates/oh-my-moda-cli/src/args.rs Commands::Doctor / Mcp），
# 但未被正確解析為子命令，導致 AC-065-01~04 全部無法通過。

out=$(timeout 30 "$BIN" doctor </dev/null 2>&1) || true

# AC-065-01：執行 omed doctor 應輸出版本、提交 hash、平台、安裝路徑等基本資訊且無錯誤
if printf '%s\n' "$out" | grep -qiE 'Version:|Commit:|Platform:|Install path:' && ! printf '%s\n' "$out" | grep -qiE 'HTTP 400|invalid_request_error'; then
  ok 1 "ommd doctor 輸出版本／提交 hash／平台／安裝路徑等基本資訊"
else
  ng 1 "ommd doctor 不可用（被當 positional prompt 送模型端點，HTTP 400，未產生診斷報告）"
fi

# AC-065-02：報告應檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態
if printf '%s\n' "$out" | grep -qiE 'Search:|Auto-updates:|API connectivity:|Remote control:|Organization policy:|Subscription verification:'; then
  ok 2 "ommd doctor 報告包含搜尋／自動更新／API 連線／遠端控制／組織政策／訂閱驗證狀態"
else
  ng 2 "ommd doctor 未輸出診斷報告（子命令不可用）"
fi

# AC-065-03：CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 時，報告應顯示「Auto-updates: disabled」且不測試 API 連線
out2=$(CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 timeout 30 "$BIN" doctor </dev/null 2>&1) || true
if printf '%s\n' "$out2" | grep -qi 'Auto-updates: disabled'; then
  ok 3 "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 顯示 Auto-updates: disabled"
else
  ng 3 "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 未顯示 Auto-updates: disabled（子命令不可用）"
fi

# AC-065-04：報告輸出格式必須與範例一致（每行縮排、標點符號、布林值表示）
if printf '%s\n' "$out" | grep -qE '^  [A-Za-z]+: (yes|no|disabled|not configured|managed)'; then
  ok 4 "ommd doctor 報告格式一致（縮排／標點／布林值）"
else
  ng 4 "ommd doctor 報告格式不一致（子命令不可用，未產生報告）"
fi

exit $fail
