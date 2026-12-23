**Task ID:** 缺陷：模型工作中按 Enter 不送出，輸入列只斷行
**From:** coordinator（使用者 2026-12-23 回報「輸入方式不正確。enter 沒有直接送出，而是斷行」）
**To:** pm
**Background:**
- 現象（swe-ommd，0.10.0-rc.6，工作中）：打 `hell world`、Enter、`hell o world` 後，輸入列變成兩行：`[D-146-swe-ommd] ❯ hell world` ／ `                   hell o world`，畫面上沒有任何已送出或排隊的表示。
- 閒置時 Enter 正常送出（0.8.0-rc.20、0.9.0-rc.9、0.10.0-rc.6 在 tmux 實測 `/help`）。
- 原因：回合中 `turn_interrupt/esc_watch.rs` 把按鍵原樣存進 `stdin_gate` pending；`bottom_bar.rs` 以 `bottom_bar/edit.rs` 的 `Editor::replay` 重畫，遇到 `\n` 就在輸入列接一個換行（`out.push('\n')`）。回合結束後才逐行送出。
- Claude Code：工作中按 Enter，訊息離開輸入列、清空輸入列，以排隊訊息顯示在上方（提示 `Press up to edit queued messages`）。
**Scope:** 修訂 REQ-207 FR-207-12（現行「確認當前思考緩衝並發送」無法驗收），以 `claude` 實機截取畫面為準寫 AC：工作中 Enter 後輸入列清空、訊息顯示為排隊、何時送進模型、上鍵取回。開缺陷單 Highest 交 lead。一併決定是否併入 D-195（同一輸入區）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply
