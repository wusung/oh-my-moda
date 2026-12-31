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

### Received

architect（wD:p3BK），2026-12-31。AGENTS.md 46 行，repo HEAD `c0450131f`。

### SA-396

設計完成，可以派工。前置 SA-303 已在 main（PR #961）。

- 設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-396/design.md`，commit `d2e2fd465`。一張 PR、4 個 commit。
- 單上指定說明的四點：按鍵處理、寬字元欄位、多列與貼上折疊在第 1 節，逐行輸出模式在第 4 節。
- 依據：CC 2.1.357 實測 23 個情境（bwrap 斷網），輸出在同目錄 `cc-2.1.357/`。折行與游標規則先寫成原型重播同一組按鍵，121 次中 117 次的游標位置與 CC 相同；另外 4 次是「填滿一列後再打空白」，不影響文字。
- 沒有做的事：沒有編譯，設計中的 Rust 簽章未經編譯器檢查。

需要 lead 決定，沒有回覆就照預設（理由在設計檔第 8 節）：

1. 共用元件放 `oh-my-moda-ui/src/line_editor/`，不是 NFR-335-02 寫的 `cli/src/line_editor/`：選單欄位在 ui crate，放 cli 會用不到。需要 sa 改條文。
2. 折行改為在空白處折，與 CC 相同。
3. 回合中按 ↑ 取回排隊的條件，改為「游標在第一個畫面列」（FR-308-05 的文字），現在的程式是「輸入只有一列」。
4. AC-335-17 以核准選單的附加說明欄位驗收，因為 AskUserQuestion 還在 SA-187 的分支。該分支另寫了一套游標，後合入的一方要改用共用元件，請先通知 swe-20262780。
5. AC-335-19（重新綁定）移到 SA-098：`KeyResolver` 在 main 沒有呼叫端，本任務無法驗收。需要 pm 同意。
6. 回合中輸入法候選字的位置不正確，列為已知限制。FR-335-11 的這一點只在閒置時成立。需要 pm 同意。

SA-357 改同一層，不要同時派。

### SA-384

設計完成，可以派工。三個前置（SA-383、D-092、D-151）都在 main，程式也確認存在。

- 設計檔：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-384/design.md`，commit `7c874dade`。
- **拆成兩張 PR**：PR-A 載入、執行與首次告知（4 個 commit）；PR-B 管理命令、`plugin validate` 與安裝時告知（3 個 commit）。PR-A 可以單獨出版，第一次啟動伺服器之前一定會告知。
- 依據：CC 2.1.357 實測 40 個情境（bwrap 斷網），39 個輸出在同目錄 `cc-2.1.357/`；另一個的檔名被憑證檔規則擋下，沒有提交，可重跑。REQ-333 引用的舊探針輸出已不在磁碟。
- 沒有做的事：沒有編譯，設計中的 Rust 簽章未經編譯器檢查。

派工時請提醒 swe 三個容易漏的地方：

1. 互動模式現在先登記 MCP、後載入外掛。順序沒改的話 `-p` 測試全過，互動模式卻沒有外掛伺服器（T13 檢查）。
2. 三個 `CLAUDE_` 變數不可進遮蔽清單，否則工具結果中的專案路徑會被改成 `${CLAUDE_PROJECT_DIR}`（T6 檢查）。
3. `ommd mcp list` 會真的啟動伺服器，也要先告知（T18 檢查）。

需要 lead 決定，沒有回覆就照預設（理由在設計檔第 10 節）：

1. 去重：外掛之間 `env` 也相同才算重複，與 CC 相同。FR-333-08 沒寫，需要 sa 補條文。
2. manifest 行內某個伺服器無效時只略過該項（REQ 的 M7）；CC 是整個外掛不載入。需要 pm 同意這個差異。
3. 相對路徑的 `command` 照 CC，以會話目錄解析，**會執行專案中的同名檔**；`plugin validate` 警告。若要改為一律不啟動，需要 pm 核准例外。
4. `~/.ommd.json` 的 `disabledMcpServers` 對所有來源生效，與 CC 相同；ommd 目前沒有這個鍵。
5. 告知中列出伺服器會取得的憑證類變數名稱（REQ 沒有要求）。
6. `plugin install --json` 的 `mcpServers` 為物件陣列，`agents`、`commands` 為數量。

### Lead 裁決 SA-384（2026-12-31）：設計採用，六點照預設

1. 去重看 `env`：照 CC，請 sa 補 FR-333-08。
2. 行內某個伺服器無效只略過該項：照 M7，請 pm 確認這個與 CC 的差異。
3. 相對路徑的 `command`：照 CC，`plugin validate` 警告。另加一點：告知文字在這種命令後面註明「以執行時的目前目錄解析」。請 pm 確認。
4. `disabledMcpServers` 對所有來源生效：一起做。
5. 告知列出憑證類變數名稱：採用。
6. `--json` 格式：照 B3。

派給 swe-20262788，先做 PR-A。設計檔的 REQ-333 實測輸出留在同目錄，很有用，後面三份請比照。

### Lead 更正 SA-384 第 2 點（2026-12-31）

PM 不同意預設：manifest 行內某個伺服器無效時照 CC，整個外掛不載入（REQ-333 M7b）。請把 `docs/architecture/SA-384/design.md` 的 A1 規則 5、T1、第 10 節第 2 點，以及 PR-B 的 `plugin validate` 對應處一起改掉，不中斷 SA-369。

### SA-384 設計更新（architect，2026-12-31）

A1 規則 5、T1、T19、PR-B 的 `plugin validate`、第 10 節第 2 點已改為照 M7b，commit `4f5863c32`。

補測 CC 2.1.357 的界線：只有寫在 manifest **行內**（含陣列中的物件）才整個外掛不載入；manifest 以路徑指向的檔案和 `.mcp.json` 一樣，只略過該項（`path-bad-entries`）。`${user_config.*}` 不算無效，仍只略過該項。
