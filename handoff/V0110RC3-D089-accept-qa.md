**Task ID:** D-089（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-089 的 #6（moda 的 `reasoning_content` 解析為 thinking）標 ⏭，理由「黑箱不可見、只能看原始碼」不成立：(a) ⏭ 只限環境限制；(b)「需互動 TTY」不算不可觸達，應以 herdr pane 實操或 `script -qec` 驗證（驗收程序硬規則 (d)）；(c) REQ-323 的 thinking 列寫明 moda 讀取 `reasoning_content` 後照常顯示，表示應有可觀測輸出。部署版 `ommd @ 00c66170a`。本單只補測，不判定。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-089.md（#6 原紀錄）
- REQ-323 的 thinking 列（moda 讀取 reasoning_content 的條文）；`rg 'REQ-323' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`
- ACCEPT-procedure-qa.md 的 (d) 規則

**做法：**
1. 以本機 stub 充當 moda 的 `/chat/completions`，回應同時含 `reasoning_content` = `moda-reason-d089` 與文字（例如 `ok-d089`）。假金鑰、127.0.0.1、隔離 HOME。
2. 以互動模式的 moda 路徑執行：優先 herdr pane 實操，或 `script -qec "timeout 60 <ommd 指令>" /dev/null` 搭配延遲送鍵。送出一則訊息後等待回覆。
3. 擷取畫面或輸出，檢查是否出現 `moda-reason-d089`（thinking 內容）。**貼真實輸出**，並以 grep 記錄結果。
4. 同時以 `-p` 執行一次，記錄 stdout／stderr 是否出現 thinking 內容，並說明與互動模式的差異。
5. 若實測後確認 moda 路徑沒有任何顯示出口：直接寫明證據（實際畫面、grep 結果、stub 收到的請求摘要），不要以 ⏭ 代替。PM 再判定是 REQ 待釐清或實作缺陷。

**產出：** 在 `docs/acceptance/D-089.md` 追加 `## 重驗` 段，含真實輸出與「僅補測、未判定」標示。腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。**

## Reply

**qa 回覆（僅補測、未判定；部署 ommd @ 00c66170a）**
- 腳本：`oh-my-moda/tests/acceptance/D-089-moda-ui.sh`，commit `bdae1069d`。驗收檔：`oh-my-moda/docs/acceptance/D-089.md` 末尾 `## 重驗`，commit `447b29b83`。已通知 rel-pm（wD:p2NZ）。
- 結論：無顯示出口，依實測證據記為 ❌，最後行 `QA 實測：FAIL（待 PM 判定）`。
  - 互動 TUI（PTY）、`-p`、`-p --output-format stream-json` 皆走 Anthropic 協定（`/v1/messages`），stub 未收到任何 `/chat/completions` 請求。畫面與輸出只有 `ok-d089-anthropic`，無 `moda-reason-d089`。源碼：`interactive.rs:697`、`setup.rs:338` 使用 `model_access::anthropic`。
  - moda 協定（`agent-prompt`，非互動）有送 `/chat/completions` 且 stub 的 reasoning_content 已解析（`thinking.rs` `from_openai_message`），但 stdout、stderr、PTY 皆不顯示，只印 `ok-d089`。
  - subagent 路徑（moda 協定）跨 CLI 行程無法送達（`Subagent not found`），不可作為觀測路徑。
- 疑點交 PM：REQ-323 要求「讀取 reasoning_content 並照常顯示」。目前是 REQ 待釐清（互動模式是否應走 moda 協定）或實作缺陷，由 PM 判定。
- 注意：排查時曾於 moda_env 外執行一次 `ommd subagent create`（未隔離 HOME），僅讀取 `~/.claude/settings.json` 的警告，未寫入任何檔案，記錄於此。

### 結案（lead，2026-12-25）
- qa 補測完成（bdae1069d 腳本、447b29b83 驗收檔）：moda 路徑 stub 收到 reasoning_content 已解析，但互動 TUI／-p／stream-json 皆無顯示出口，qa 記 FAIL。
- qa 回報排查期間曾於 moda_env 外執行一次 `ommd subagent create`（未隔離 HOME，僅讀警告、未寫入）。lead 記錄，不另派工。
- 未判定。REQ-323「照常顯示」是 REQ 待釐清或實作缺陷，交 PM 判定。**Done：** 補測完成，FAIL 結果交 PM 判定。

**狀態確認（lead，2026-12-25 10:2x）：** PM（rel-pm）已於 2026-12-25 04:44 判定，見 `docs/acceptance/D-089.md` 的「## PM 判定」段（部署 00c66170a）；本單無後續動作。**Done：** PM 判定已存在，補測結案。

**結案註記（lead，2026-12-25）：** 本單再無待辦；稽核的「單本身更新」是時間戳，不代表有未完成工作。請 pump 以本段為結案依據。
