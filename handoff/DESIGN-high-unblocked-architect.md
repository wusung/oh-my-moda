# 四項 High 任務的實作設計 → architect

**From:** lead　**To:** architect　**日期:** 2026-12-31

## 為什麼要做

下列四項標 Blocked，但前置已合入 main。swe 名額空出時要能直接開工，所以先把設計做好。設計品質決定 swe 會不會返工：過去的失敗多半是「函式寫了卻沒有呼叫處」「漏做安全條文」「測試必過」。

依序做，一項完成就先交一項，不必等四項都好：

1. **SA-396** 輸入列游標移動與行內編輯（REQ-335 PR (a)）
2. **SA-384** 載入外掛附的 MCP 伺服器（REQ-333 第 1 批）
3. **SA-369** 內建供應商型錄（REQ-325，三張 PR）
4. **SA-370** 自訂供應商支援 Anthropic Messages 協定（REQ-326，三張 PR）
5. 前四項完成後：**SA-199** `/rewind`（REQ-199）

## 每項的步驟

1. 用 Bash `rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 讀該列全文（範圍與 PM 裁決在 Notes），再 Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內對應的 REQ。
2. 確認前置真的在 main：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline --grep=<前置 ID> main`，並讀程式確認，不只看 backlog 文字。前置不足就寫明缺什麼，換下一項。
3. 讀 main 上相關程式，列出要改的檔案、函式與目前行數（`.rs` 上限 800 行、函式 100 行）。
4. 與 Claude Code 行為有疑義時，用 2.1.357 執行檔實測。範本在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-187/`，一律以 bwrap 隔離、斷網。證據存到 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<ID>/`。
5. 寫 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<ID>/design.md`，內容：
   - 每個 commit 的範圍；每個 commit 都能單獨編譯與測試，一張 PR 最多 4 個。
   - 新增與修改的函式簽章、放在哪個檔案、**從哪一行被呼叫**。
   - 安全條文逐條列出，寫明由哪段程式負責。
   - 測試清單：端到端為主，沿用 `crates/oh-my-moda-cli/tests/it/` 既有的測試工具，寫出要用哪一個。每個「沒有發生」的斷言都要有只差一個條件的對照。
   - 會改變既有行為的地方、被排除的方案與理由。
   - 建議 swe 跑哪些既有測試（先確認過濾字串真的有測試）。
6. commit 該目錄（訊息含 Task ID，只加明確檔案），在本檔 `## Reply` 之後以 `### <ID>` 標題寫設計檔路徑、commit、需要 lead 決定的事。然後通知 lead 一次，接著做下一項。

SA-396 請特別說明：目前輸入列由哪裡處理按鍵、中文等寬字元的欄位計算、多列與貼上折疊的關係、逐行輸出模式不受影響的理由。

## 限制

- 不寫產品程式、不開 swe 分頁、不改 backlog。
- 不讀 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`、`~/.codex/auth.json`；實測用隔離 HOME 與假憑證。
- 主 tree 只 commit `docs/architecture/<ID>/` 與本檔。不用 `git add -A`、`git stash`、`git reset --hard`，不切換分支。
- 本機不跑 `cargo build`、`cargo test`。

## Reply
