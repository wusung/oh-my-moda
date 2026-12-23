**Task ID:** D-213
**來源：** 任務分支 `D-213-swe-20262334` 的 PR #722 review agent FAIL（head 360537ec0a295e87d5eff71843cf6c3b7a589c43），PR https://github.com/wusung/oh-my-moda/pull/722
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-213｜實作缺陷｜`crates/oh-my-moda-cli/src/markdown/inline.rs:142` 的 `&self.ticks[&len]` 會因模型回覆的內容 panic。`backtick_runs()` 以整串反引號登記長度，不考慮跳脫；`escape()` 遇到反斜線加反引號時只用掉第一個反引號，`scan()` 接著從同一串的中間呼叫 `code()`，此時 `len` 是剩餘長度，`ticks` 沒有這個鍵就 panic。最小重現:一個反斜線後接兩個反引號（登記長度 2，查詢長度 1）；反斜線後接三個反引號（跳脫圍欄的常見寫法）登記 3、查詢 2，同樣 panic，除非同一段落另有該長度的反引號串。最後回覆與工具呼叫前的中間文字都走這條路徑，程式中沒有對應的 `catch_unwind`，該則回覆無法顯示。修正:改用 `self.ticks.get(&len)`，查無時原樣輸出剩餘的反引號；並在 `inline_elements` 補上反斜線後接 2 個、3 個反引號，以及其後另有相同長度反引號串的案例。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
