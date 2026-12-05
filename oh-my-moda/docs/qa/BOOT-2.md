# QA 自審：BOOT-2 ommd 工具迴圈（Read/Edit/Write/Bash）

## 基本資料
- 分支：`BOOT-2-swe-1061`（基底 `d9a00e7`）
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-2-swe-1061`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-2-swe-1061.md`
- 日期：2026-12-05

## 逐項檢核

| # | 項目 | 結果 | 證據 |
|---|------|------|------|
| 1 | 交接單 Scope 1：`--print` 與互動兩路接入工具迴圈 | ✅ | `main.rs`：`--print` → `Agent::run`（Read/Write/Edit/Bash）；互動非 slash 分支同；`/model` 切換改寫 agent 內部模型 |
| 2 | 工具結果（含錯誤）作為 tool result 回饋模型，多輪至最終回答 | ✅ | `agent_loop` 既有 `\x00TOOL_CALL_ID:` 機制 + 本次 Anthropic 翻譯層（tool_result blocks、連續合併）；`boot2_tool_loop` 實測 3 請求回合 |
| 3 | Scope 2：`old_string` 找不到／不唯一 → 錯誤回饋、迴圈續行、無 panic | ✅ | `edit.rs` 0/1/N 分支；`ac3_edit_missing_old_string_feeds_error_back`、`ac3_edit_ambiguous_old_string_feeds_error_back`、單元測試 4 個 |
| 4 | Edit 原本靜默替換第一個匹配（潛在靜默錯誤） | ✅ 已修 | 改為多重匹配即錯誤 |
| 5 | Scope 3：最終回答印 stdout；錯誤沿用 BOOT-1 行為（非零 exit、明確訊息、無 panic） | ✅ | `--print` 成功 → `println!` + exit 0；失敗 → `ommd: <err>` + exit 1；`boot1_model.rs` 既有不可達端點測試續綠 |
| 6 | AC4：mock 連續 ≥2 次 tool_use 後才給最終回答 | ✅ | `ac1_ac4_read_edit_then_final_answer` 綠 |
| 7 | AC5：`cargo test --workspace` 全綠、`cargo build --workspace` 通過 | ✅ | 260 passed / 0 failed；build OK（僅既有 warnings） |
| 8 | AC6：交付 test-report 與 QA 報告 | ✅ | `docs/test-reports/BOOT-2.md`、本檔 |
| 9 | 零真實網路／零真實金鑰 | ✅ | 所有測試 127.0.0.1 mock；`env_remove("ANTHROPIC_API_KEY")`、HOME 隔離、`OMD_MEMORY_DIR` 指向暫存目錄；`rg -i 'master_key|ANTHROPIC_API_KEY' --no-heading` 僅命中變數名/既有 `scripts/quota-watch.sh`（非本任務、未觸碰），無金鑰值；測試 token 為 `test-fake-token` 假值 |
| 10 | 未讀寫真實 `~/.claude/settings.json` | ✅ | 測試 HOME 全為暫存目錄；未觸及真實設定檔 |
| 11 | 未讀 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*` | ✅ | 全程未讀；rg 確認無引用 |
| 12 | 未觸碰 main／未 commit 他人檔案；develop 只收 ff | ✅ | 全部在本 worktree 開發；develop 尚未合併（合併步驟於回報前執行） |
| 13 | 未做 BOOT-3 / stream-json / `--output-format` / BOOT-1b 改動 | ✅ | diff 僅含本單列檔案：anthropic.rs、edit.rs、main.rs、tests/common/mod.rs、boot1_default_interactive.rs、新增 boot2_tool_loop.rs |
| 14 | 既有測試修正已揭露、未放寬斷言 | ✅ | `boot1_default_interactive.rs` 僅改 content 取法（字串→blocks 取 text）；`tests/common/mod.rs` echo mock 同理；斷言語意不變 |
| 15 | commit 前 rg 自查 | ✅ | 見 test-report 與第 9 列 |

## 殘留風險／需 PM 注意

1. **真實端點未實測**：所有驗證為 mock 協定層。若 moda 端點對 `tool_use`／`tool_result` 的支援有出入（例如合併 user 訊息、tool_result 順序），需 PM 以已部署執行檔實測 AC1/AC2；失敗時問題會以 `ommd: model endpoint ... returned HTTP ...` 形式出現（無 panic）。
2. **`--print` 預設 auto-approve 工具**：為非互動可用性的刻意預設（stderr 有註記、可被 `--permission-prompts` 覆寫）。若 PM 認為不應預設，屬產品決策，需回頭調整並知會。
3. **MemoryTool 副作用**：`Agent::run` 結束後寫入記憶目錄；測試已以 `OMD_MEMORY_DIR` 隔離，正式環境行為與互動模式一致（既有行為，非本單引入）。
4. **Edit 工具不支援 fuzzy match**：僅完全字串比對；模型給出近似但不等於的 `old_string` 會收到明確錯誤並可重試（設計如此）。
5. `ModaModel`（OpenAI 路徑）未接工具迴圈——其所屬路徑目前無 CLI 觸發點，且不屬本單範圍。

## 結論

Scope 1–3 完成並以 mock 驗證；AC1/AC2 邏輯已驗、待 PM 部署後實測；AC3/AC4/AC5/AC6 已達成。合併 develop 前預跑 `cargo build --workspace`（於 rebase 後）以確認可 ff。
