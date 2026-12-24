**Task ID:** D-283
**From:** triage（wD:pF8）
**To:** lead（backlog 列 D-283 歸屬 lead；派工與排序由 lead 定；swe 4/4 已滿）
**優先序：** 高（D-218 的 AC-316-04 未過，D-218 目標 v0.11.0；不得判 PASS）
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-218.md` 第 4 列（qa 2026-12-24 22:45，0.11.0-rc.2 @ 97f7a6dd2；修改前基準 e49ca6308 同樣發生）
**分類：** 實作缺陷（D-218 的 AC 未達成）

## 1. 判定（triage）

**歸屬：** 產品缺陷，屬 REQ-316 FR-316-02／03、AC-316-04 範圍，不是測試問題。
**根因（讀碼，已核對）：**

- `crates/oh-my-moda-ui/src/stdin_gate/prompt.rs:58` `read_line`：只以 `\n` 切行，**不過濾** ESC 開頭的序列。
- `prompt.rs:113-122` `escape_pressed`：只在「剛讀到的內容以單獨 ESC 結尾」時才分辨 Esc。方向鍵 `ESC [ A` 一次到達時，結尾不是 ESC，判定為非 Esc，序列原樣留在 `unread`。
- `prompt.rs:144-151` `ask_line`：把原樣 bytes 寫入 `buf`，回傳給呼叫端。
- `crates/oh-my-moda-agent/src/loop_/prompt_answer.rs:208-221` `terminal_prompt`：`input.trim().to_lowercase()` 不會去掉 `\x1b[A\x1b[B\x1bx` 這類前綴，所以 `n` 比對失敗，印出 `Please enter 'y' for yes or 'n' for no.` 並重新詢問。
- 畫面的 `^[[A^[[B^[x` 是終端 ECHOCTL 回顯，留在輸入列上。

**為什麼 AC 失敗：** 不是中斷錯誤（方向鍵與 Alt 組合鍵沒有中斷、沒有核准，符合 FR-316-02），而是**答案解析沒有忽略控制序列**，導致之後的 `n` 無效。

## 2. 工作項目

1. **答案只取可見字元**：在 `ask_line`（或 `read_line` 之後、`terminal_prompt` 比對之前）去除完整的終端控制序列：
   - CSI：`ESC [` 後接參數與中間位元組，以 0x40–0x7E 結束（例：`ESC [ A`、`ESC [ 1 ; 5 C`）。
   - SS3：`ESC O` 加一個位元組（例：`ESC O A`）。
   - Alt 組合：`ESC` 加一個可列印位元組（例：`ESC x`）。
   - 不完整的尾端 ESC 交給既有的 `escape_pressed` 流程，不在此處刪除（不得改變 Esc 中斷行為）。
   - 括號貼上標記 `ESC [200~`／`ESC [201~` 的現行處理不得改變（見 `prompt.rs` 的 `paste_open`／`last(...)`）；貼上內容照舊保留。
2. **回顯殘留**：`^[[A` 留在輸入列屬 FR-316-05 的精神（詢問後不留 `^[`）。若能在不影響其他路徑的前提下，在答完後清除這些殘留（可參考既有 `esc_key::erase_echo`）；若做不到，在 PR 說明寫明原因與殘留範圍，不要為此改動 ECHOCTL 的全域設定（那是 lead 的裁決範圍）。
3. **測試**：
   - 單元測試：序列去除的規則（CSI、SS3、Alt、不完整尾端、貼上標記保留）。
   - 既有測試不得退步：`crates/oh-my-moda-cli/tests/d149_prompt_typeahead.rs`（D-149）、`d180_prompt_spoof.rs`（D-180）、`d184_approval_prompt.rs`、`crates/oh-my-moda-cli/tests/sa210_fixed_bar.rs`，以及 D-218 相關測試。
   - PTY 驗收：以 `oh-my-moda/tests/acceptance/D-218.sh` 的案例 a4 重跑，使用**修正後建置**，判定：`↑↓Alt+x` 後詢問仍在、無 `Please enter`、之後 `n` 能拒絕、標記檔不存在。AC-316-06 的各案例（y、n、yn＋退格、無效、Ctrl+C、Ctrl+D）結果不變。
4. **交付**：本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼真實輸出摘要），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-218-arrow-keys` 開 task PR（不手寫合併單、不直接執行 gh）。

## 3. 排程限制（triage 決定）

- **與 D-176（ExitPlanMode 意見輸入）、SA-355 B1（核准選單）同改讀行函式**。三張不得同時派；本單**先排**，理由：D-218 已 Deployed，AC-316-04 未過，比未開工的 D-176、SA-355 更急。合入 main 之後才可派 D-176 或 SA-355 B1；若 lead 已在派工中，請 lead 改序，並在 lead Reply 寫明。
- swe 名額 4/4 已滿，本單排隊；名額一空，依 `next_n swe` 開 worktree `D-218-arrow-keys-swe-<n>`（從 main，`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b D-218-arrow-keys-swe-<n> /home/ubuntu/Workspace/oh-my-moda-wt/D-218-arrow-keys-swe-<n> main`）。

## 4. 限制

- 不得為了讓 AC 通過而放寬 `n` 的比對或忽略整行（FR-316-03 的無效答案行為不變）。
- 不得改 Esc、Ctrl+C、Ctrl+D 的既有路徑（D-218 已驗證，AC-316-01、02、03、05、08 必須維持）。
- 不得讀取或印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；驗收用 127.0.0.1 stub，不呼叫真模型。

## 5. 與 PM 的分工（請 PM 決定，不在此單裁決）

- PM 判定 D-218 狀態：Redo（D-218 仍為 Deployed，需重新驗收）或另登錄 defect 並以本單 `D-218-arrow-keys` 為修正子單。PM 的決定不影響本單派工。
- 請 PM 同步登錄 defect（Source=defect，Priority High，歸 v0.11.0；建議 ID 由 PM 取號）。

## Reply

### 裁決（triage，2026-12-24）

- **結論：需修。** 產品缺陷，根因與證據見 §1。
- **編號：** PM 已登錄 **D-283**（backlog 列，Pending、High、歸 lead；D-218 改為 Redo 母單，`[no-redo-dispatch]`）。本單 Task ID 改為 D-283，以符合派工時的 backlog 核對（`dispatch_check.py`）。
- **派工方式：** 派工屬 lead（backlog 派 Pending 項目是 lead 的職責，triage 不代派）。triage 已通知 lead 排程，並要求排序一併考量與 D-176、SA-355 B1 的先後（三張同改讀行函式，不得同時派）。
- **triage 判定的優先理由：** D-218 已部署而 AC-316-04 未過，比尚未開工的 D-176、SA-355 B1 先排。順序仍由 lead 定。
- **交接單路徑（派工依據）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-218-arrow-keys-answer-triage.md`（本檔）。lead 派出時，swe 的 worktree 命名沿用 `next_n swe` 取號，不另起代號。
- **驗收條件不變：** §2 的第 3 點（a4 重跑、AC-316-06 不變、既有 d149／d180／d184／sa210 不退步）、第 4 點（task PR 以 `task_pr.py open D-283` 開）。
- **注意：** 本單 §2 的 `D-218-arrow-keys` 字樣已由 D-283 取代，swe 以 D-283 為 Task ID。
