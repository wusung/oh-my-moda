**Task ID:** BOOT-2（完成回報）
**From:** swe-1061
**To:** Lead (wD:pT)
**備註:** `herdr agent prompt wD:pT` 回傳 `agent_blocked`（pane 正卡在「下一項派什麼」的互動式選單，等使用者裁決），依規範不代為作答。本檔落盤為回報正本。

## 結果
- Commit `2ea1bcc`「BOOT-2: wire --print and interactive input into the agent tool loop」，已 rebase 並 ff 合入 develop（develop 現為 `2ea1bcc`）；worktree 與分支已清理。
- `cargo build --workspace` ✅；`cargo test --workspace` **260 passed / 0 failed**。

## AC 狀態
1. `--print` 讀改檔 foo→bar：mock 邏輯驗證通過（read→edit→final 三回合，檔案實變 bar）；PM 需於部署後以已部署執行檔＋真實端點實測。
2. `echo ok`：mock 驗證通過；同上待 PM 實測。
3. `old_string` 找不到／不唯一 → 錯誤回饋模型、迴圈續行、不 panic、不靜默寫入：✅ 整合＋單元測試。
4. ≥2 次 tool_use 後才給最終回答：✅ `ac1_ac4_read_edit_then_final_answer`。
5. 全綠＋零金鑰：✅ `rg -i 'master_key|ANTHROPIC_API_KEY' --no-heading` 僅命中變數名與既有 `scripts/quota-watch.sh`（非本任務）；測試全走 127.0.0.1 mock、HOME 隔離。
6. 交付：`docs/test-reports/BOOT-2.md`、`docs/qa/BOOT-2.md`（於 develop，commit `2ea1bcc`）。

## 需 lead/PM 知悉的決策
- `--print` 非互動：未給 `--permission-prompts` 時預設 **auto**（stderr 註記、可 `--permission-prompts auto|user|deny` 覆寫），否則 Manual 模式下工具呼叫會被拒、AC1 必敗。互動模式不受影響。
- Edit 工具原為靜默替換第一個匹配；本單改為多重匹配即報錯（`String not unique in file`）。
- 互動非 slash 輸入與 `--print` 走同一條 `Agent::run`；`/model` 切換改寫 agent 內部模型。wire format 改為 Anthropic Messages（system 頂層化、tool_use/tool_result blocks、連續 tool_result 合併同一 user 訊息）。

## 殘留風險
- 真實端點（moda）對 tool_use 的支援未實測；PM 驗收以已部署執行檔為準。
- 互動路徑以非 TTY stdin 測試（boot1_default_interactive），未做 pty 實測。
