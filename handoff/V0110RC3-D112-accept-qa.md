**Task ID:** D-112（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** backlog D-112 修正範圍第 (4) 項明文：「逾時後的處理不變（D-075：PreToolUse 不阻擋；Stop、Interrupt 照現行），錯誤訊息顯示實際秒數」。現行驗收表 (a)～(d) 未涵蓋此項；疑點已指出非阻擋 PreToolUse 逾時無可見輸出，且 `hook/failure.rs:63` 的 `hook timed out after {}s` 字串只在部分路徑可見。本單只補測，不判定。部署版 `ommd @ 00c66170a`（0.11.0-rc.3）。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-112.md`（既有 a～d 與疑點）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-112.sh`（b、c 段的 hook 設定與 stub，可重用；重用前改掉寫死的路徑）
- `rg 'FR-004-06' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`（錯誤訊息的原文）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-hooks/src/hook/failure.rs`（約 :63 的字串產生處與 `block_reason` 路徑）

**隔離（硬性）：** 所有 ommd 執行都在 `moda_env.py` 的隔離 HOME 內進行，不得在真實 HOME 執行任何 `ommd` 子命令。模型端點用 127.0.0.1 stub，金鑰為假值。不讀取、不印出任何憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。

**做法：**
1. **(a) 非阻擋 PreToolUse `timeout: 1` + hook 執行 `sleep 5`（不設 `onFailure: "block"`）：**
   - 互動 TUI（pty）與 `-p` 各跑一次，stub 送 Bash 工具呼叫。
   - 記錄完整 stdout、stderr、TUI 整屏文字與 tool_result。
   - 用 `grep -n` 在三者中搜尋 `timed out`、`1s`、`1 秒`、`秒`。
   - 若完全無訊息，明確寫「無訊息」並附 grep 結果（逐一列出搜尋字串與零命中）。**不得以 ⏭ 代替。**
2. **(b) Stop hook `timeout: 1` + `sleep 5`：** 回合結束後，記錄整屏或 stderr，確認是否含秒數（如 `1s`、`1`）。同樣附 grep。
3. **(c) Interrupt hook `timeout: 1`：** 既有 c 段已驗子程序終止；本次只補「是否出現含秒數的訊息」，貼真實畫面與 grep。
4. **(d) 對照 `hook/failure.rs:63` 的字串 `hook timed out after 1s`：** 用實際執行確認它出現在哪一條路徑：(i) 非阻擋 PreToolUse、(ii) `onFailure: "block"` 的 PreToolUse、(iii) Stop、(iv) Interrupt。每條各跑一次，記錄是否出現該字串與其所在輸出位置（stdout／stderr／TUI／tool_result）。
5. 若某路徑無訊息，只記錄「無訊息」與證據，不改寫為 ✅ 或 ❌，不判定是否違反 FR-004-06。

**產出：** 在 `docs/acceptance/D-112.md` 追加 `## 重驗（補測）` 段，含 (a)～(d) 的真實輸出、grep 結果、執行檔 sha256，並標示「僅補測、未判定」。腳本（若新增，例如 `tests/acceptance/D-112-timeout.sh`）與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 發現缺陷只記錄。

## Reply

**Done：** (a)～(d) 補測完成，僅補測、未判定。
- 腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-112-timeout.sh`，commit `3f2055df1`。
- 驗收檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-112.md`「## 重驗（補測）」段，commit `041ad65d2`。
- 執行檔 sha256：`cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893`（`/home/ubuntu/.cargo/bin/ommd`），部署 `00c66170a`。
- (a) 非阻擋 PreToolUse：`-p` 的 stdout、stderr、tool_result 對五個搜尋字串全部零命中（無訊息）；TUI 整屏顯示 `hook failed: hook timed out after 1s`。
- (b) Stop：`-p` stderr 與 TUI 皆顯示 `warning: Stop hook failed (…hook timed out after 1s…); ignoring`。
- (c) Interrupt（TUI）：整屏顯示 `warning: Interrupt hook failed: hook failed: hook timed out after 1s`。
- (d) 路徑對照：(i) `-p` 無、TUI 有；(ii) `onFailure: "block"` 的 tool_result 無字面 `hook timed out after 1s`，只有 `timed out; blocking…`；(iii) Stop 有；(iv) Interrupt 有。
- 已通知 rel-pm（wD:p2NZ）。
