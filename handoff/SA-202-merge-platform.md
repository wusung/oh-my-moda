**Task ID:** SA-202
**PR:** #491 https://github.com/wusung/oh-my-moda/pull/491
**分支：** SA-202-swe-20261956
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261956
**Head：** 0a2338f564aacc046e93b78ef578764fe48b101a
**標題：** Redo -p 接上 --append-system-prompt、tools 清單單行排序、修正驗收腳本
**開立：** task_pr.py 2026-12-20 11:56:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-202（Redo：驗收失敗退回）
**Branch:** SA-202-swe-20261956
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261956
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-20261956.md

```
0a2338f56 SA-202: Redo -p 接上 --append-system-prompt、tools 清單每回合單行排序、修正驗收腳本
```

## 逐條對應退回原因

| 驗收 | 退回原文 | 根因 | 修正 |
|---|---|---|---|
| #1 | 「HTTP 400: invalid model name；未能取得工具清單」 | ①腳本用裸 `ommd`（未帶 --model，litellm 回 400）②`timeout 20 OMD_DEBUG=1 "$BIN"` 讓 timeout 執行 `OMD_DEBUG=1`（exit 127）③預期清單為虛構工具名 ④實作：tools 行在 agent.rs 與 loop_.rs 各印一次、HashMap 隨機序 | 新 `loop_/debug_tools.rs`：取實際送出的工具定義，依名稱排序、一回合一行；run／run_streaming 共用；刪 agent.rs 重複輸出。腳本改用本機擷取端點比對 stderr 清單＝送出 request 的 tools |
| #2 | 「檔案未被修改（內容維持 alpha）」 | `-p` 預設 deny；`-p` 不套用 `--permission-mode` 屬 **D-057**（他單，PR #476） | **未實作**（範圍規則：阻塞於其他任務）。證據：ommd-moda `--permission-prompts auto` 實測 tool_use＝`read`→`edit`，檔案改為 beta，無 bash。腳本已帶 `--permission-mode accept`，D-057 合入後即可 PASS |
| #5 | 「命令執行失敗（執行檔不存在？）導致 timeout」 | 腳本 `timeout 20 OMD_MAX_ITERATIONS=2 …`（exit 127） | 腳本改 `OMMD_MAX_ITERATIONS=2 timeout …`；實測 PASS（error_max_turns＋進度摘要） |
| #6 | 「未看到 no progress 訊息；命令執行失敗導致 timeout」 | 同 #5 | 同上；實測 PASS（`no progress detected`＋`Progress so far`） |
| #3 | ⏭「無法直接檢查系統提示，假設通過」 | 擷取端點實測暴露**實作缺陷**：`-p` 路徑沒接 `--append-system-prompt`，送出的 system 無 append | `commands/default.rs` 設 `print_agent.system_prompt_append`；腳本以擷取端點檢查 |
| #4 | ⏭「同上」 | ommd REQ-008 階層檔名為 AGENTS.md（`claude_md.rs`） | 腳本寫 AGENTS.md＋`.git` 固定 project root，檢查順序 base < AGENTS.md < append |
| #7 | ⏭ | — | 腳本設 `OMMD_REPO` 時跑 SA-202 相關測試 |

## 新增測試（拿掉修正會失敗，已實驗確認）
- `tests/sa202.rs::ac202_03_04_print_mode_system_has_base_then_agents_md_then_append`：拿掉 default.rs 修正 → panicked「缺 --append-system-prompt 內容」
- `tests/sa202.rs::ac202_01_tools_line_printed_once_per_turn_and_sorted`：舊版印兩行 → 失敗
- `tests/sa202_interactive_tools.rs`：pty 啟動互動模式，比對與 print 路徑清單一致（一致性防護；互動模式同走 loop_.run）
- `loop_/debug_tools/tests.rs`：排序與空清單格式

## 驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：110 個 test result 全部 0 failed，合計 passed=1536 failed=0
  - 第一次全量跑時 `d018_input_echo` 2 項 PTY 時序逾時，單獨重跑 4/4 通過（負載下 flake，與本改動無關）
- module_lint：OK；`scripts/module-baseline.json` 下修（loop_.rs 1278→1266、loop_.rs::run 135→131、agent.rs::run 109→106）
- 驗收腳本實跑（新建置＋ommd-moda，`OMMD_REPO` 已設）：1a/1b/1c/3a/3b/4/2b/2c/5/6/7 PASS；2a FAIL（D-057）；8 SKIP

## 未做項目
- AC-202-02 檔案修改：依賴 D-057（`-p` 套用 `--permission-mode`），不在本單範圍。
- 觀察（未改）：stream-json `init.tools` 列的是設定層清單（`bash,create_subagent,…,mcp`），與實際送出（含 read/edit 等）不一致；屬 REQ-012 輸出契約，建議 lead 另行評估。

## 驗收條件
REQ-202 AC-202-01～08（docs/requirements/sa/REQ-202-agent-loop-parity.md）；重驗請用 `bash oh-my-moda/tests/acceptance/SA-202.sh <沙盒> ommd-moda ommd`，並設 `OMMD_REPO` 以跑 1c／7。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
