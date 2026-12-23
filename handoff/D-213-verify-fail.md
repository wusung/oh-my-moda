**Task ID:** D-213
**來源：** 任務分支 `D-213-swe-20262334` 的 PR #722 review agent FAIL（head 360537ec0a295e87d5eff71843cf6c3b7a589c43），PR https://github.com/wusung/oh-my-moda/pull/722
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-213｜實作缺陷｜`crates/oh-my-moda-cli/src/markdown/inline.rs:142` 的 `&self.ticks[&len]` 會因模型回覆的內容 panic。`backtick_runs()` 以整串反引號登記長度，不考慮跳脫；`escape()` 遇到反斜線加反引號時只用掉第一個反引號，`scan()` 接著從同一串的中間呼叫 `code()`，此時 `len` 是剩餘長度，`ticks` 沒有這個鍵就 panic。最小重現:一個反斜線後接兩個反引號（登記長度 2，查詢長度 1）；反斜線後接三個反引號（跳脫圍欄的常見寫法）登記 3、查詢 2，同樣 panic，除非同一段落另有該長度的反引號串。最後回覆與工具呼叫前的中間文字都走這條路徑，程式中沒有對應的 `catch_unwind`，該則回覆無法顯示。修正:改用 `self.ticks.get(&len)`，查無時原樣輸出剩餘的反引號；並在 `inline_elements` 補上反斜線後接 2 個、3 個反引號，以及其後另有相同長度反引號串的案例。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## lead 指示（2026-12-23 19:38）
lead 讀過 `inline.rs`，原因屬實。這張 PR 是使用者反映的樣式問題，D-215、D-224 都在等它，請只做下列項目並盡快重推：
1. **panic：** 照 review 的做法修正，先寫會失敗的測試。案例：反斜線後接 2、3、4 個反引號；其後另有相同與不同長度的反引號串；位在標題、清單、引用、表格儲存格內。
2. **找出同類問題：** 逐一檢查 `markdown/` 內所有以索引或切片取值的地方（`[…]`、`split_at`、`unwrap`、減法），確認模型送來的任何文字都不會 panic，包含切在多位元組字元中間。
3. **隨機測試：** 以固定種子，用語法符號（`` ` ``、`\`、`*`、`_`、`[`、`]`、`(`、`)`、`<`、`>`、`!`、`|`、`#`、`-`、換行、Tab）、中文、寬字元與控制字元組成短文字，檢查不 panic、切段方式不影響結果。另外列舉前述 ASCII 符號長度 1～4 的所有組合。執行時間控制在 debug 建置 30 秒內，放不下就縮短組合長度，並在 Reply 寫明。
4. **表格儲存格的 Tab：** 比照段落先換成空白，補一項框線對齊的測試。
5. 不做 D-224（巢狀編號、程式碼長列折行、清單後的引用、表格最小欄寬、`www.`、`&nbsp;`、強調色 174），另有任務。
6. 併入最新 main，跑完整 workspace 測試後重推；Reply 附結果。改檔一律用 Edit／Write 工具；測試在前景執行，不要用 `&`；啟動 `ommd` 的測試設 `OMMD_TRUST_WORKSPACE=1`，`OMMD_TMPDIR` 指到測試自己的暫存目錄。
