# QA 自審：BOOT-3-redo（settings.json `model` 字串相容）

- Task: BOOT-3（redo）｜對照：handoff/BOOT-3-redo-settings-parse.md、驗收基準 docs/acceptance/BOOT-3.md
- 日期：2026-12-05 ｜ 審核：swe-1067（自審）

## 交接單逐項核對

| # | 交接單要求 | 結果 |
|---|---|---|
| 1 | `model` 相容字串與物件兩種形態（untagged enum 或自訂 Deserialize）；`"opus"` → `{name:"opus", ..Default::default()}`；物件維持現行行為 | ✅ 以 `deserialize_with`＋untagged enum 實作；物件行為由 `model_as_object_keeps_existing_behavior` 驗證不變 |
| 1 | 其他欄位解析行為一律不變 | ✅ 僅動 `model` 欄位的 deserialize；permissions/hooks/keybindings/skills/context 零改動；`parses_claude_code_hooks_and_missing_permissions_deny` 等既有測試全綠 |
| 2 | 禁止 per-field 隔離降級（SA-153 範疇） | ✅ 未做；數字 model 仍整檔略過＋警告（test `model_as_number_is_rejected`） |
| 3 | 不改 deny 執行邏輯、hook 派發、`loop_.rs`；不弱化 fail-closed | ✅ diff 僅 `settings.rs`（model 欄位 deserializer＋4 個測試）；無 fail-closed 路徑變更 |
| 4 | `defaultMode` 不識別 → 記入報告即可，不實作 | ✅ 已記入測試報告「順帶觀察」，未改碼 |
| 驗收 1 | 新增迴歸單元測試（字串/物件/數字/缺鍵 4 案） | ✅ 4 測試全數通過 |
| 驗收 2 | `cargo test --workspace` 全綠＋真實輸出 | ✅ 347 passed / 0 failed（47 個 target，見測試報告） |
| 驗收 3 | 真實 HOME §3-1：`git stash` 被 git-guard 攔截且「已攔截」字樣、stash 一致、工作樹無變化 | ❌ **FAIL（阻斷性）**：修復後 settings 完整載入，但 moda endpoint 對 `model=opus` 回 HTTP 400，agent loop 未達 tool call；「已攔截」不可達。詳見測試報告 §3 與「需 lead 裁決」。工作樹與 stash 未變動（已核對） |
| 驗收 4 | Fixture 重跑 A1/A3/A4-fixture/A7 | ✅ 全數 PASS（見測試報告 §4；A7-4 依交接單排除不重跑） |
| 驗收 5 | 報告：docs/test-reports/BOOT-3-redo.md＋本檔 | ✅ 兩份皆已產出 |
| 流程 | 分支 `BOOT-3-redo-swe-1067`、commit 含 `BOOT-3`、rebase develop、build、ff 合入、清理 | ⚠️ **部分完成**：分支與 commit 完成；**合入 develop 暫停**——合入會觸發整合→部署，而真實 HOME 下 ommd 將 100% 收到 HTTP 400（settings `model:"opus"` 原樣送出），需 lead 先裁決 §3-1 出路（選項 A/B/C 見測試報告） |

## 自審結論

- 修復本身正確且最小化；單元測試與 fixture 全綠。
- BOOT-3 驗收 **未達成**：§3-1（真實 HOME）FAIL，根因為 `model: "opus"` 字串經修復後被原樣送 moda endpoint 而被 400 拒絕；Claude Code 以 `ANTHROPIC_DEFAULT_OPUS_MODEL` 解析 `opus`，ommd 無此 alias（經 codebase 搜尋確認）。這是交接單未預見、且跨出「settings 解析」範圍的缺口。
- 未經 lead 裁決不合入 develop、不部署。裁決後選項 A 的實作約數行＋測試，可立即續做。
