**Task ID:** D-200（REQ-315 FR-315-02；AC-315-01）
**來源：** 驗收實測 D-200（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-200.md`）：#01b、#01c FAIL（多行與折行的後續列沒有底色 50,50,50、未填滿終端寬度）；其餘 PASS；#05 ⏭
**Triage 日期：** 2026-12-26
**Backlog 狀態：** D-200 為 Deployed（Highest）。本次為部署後的樣式缺陷。

## 判定

**需修。** 分類：實作缺陷。

## 根因（程式碼讀取，未實跑）

- 渲染函式本身正確：`crates/oh-my-moda-cli/src/dialogue.rs` `user_message()`（`:29-31`）對每一列呼叫 `user_row()`；`user_row()`（`:35-46`）每列都帶底色與 `\x1b[K`。
- QA 擷取的後續列（`\x1b[38;2;168;168;168m  \x1b[38;2;255;255;255mline two`）完全沒有 `48;2;50;50;50`，也沒有 `\x1b[K`。這與 `user_row()` 的輸出不符，因此**該列不是經由 `user_row()` 印出的**。
- 可疑來源：D-018 的說明（`crates/oh-my-moda-cli/src/interactive.rs:206`）提到 TTY 會自行回顯已送出的行。若送出後 TTY 回顯的多列沒有被 `user_message` 的輸出取代，就會留下未上色的列。首列有底色，表示首列由 app 印出；後續列由 TTY 回顯，與 QA 的現象一致。這是**推論，未重現**。
- 需 swe 確認：送出後的多列輸入，是否有未被 app 重繪的 TTY 回顯列留在畫面上。

## 修正方向

- 重現：多行 bracketed paste 與 200 個中文字，擷取送出後的畫面，逐列確認底色與寬度。
- 找出寫入後續列的路徑；若為 TTY 回顯，送出後以 `user_message` 的輸出清除並重繪（或抑制該回合的 TTY 回顯列）。
- 所有列須帶底色 50,50,50 並填滿終端寬度；後續列縮排兩格（FR-315-02）。
- 單行與 60 欄（#01a、#01d）不退步。

## 不改

- #05（`--resume` 重播樣式）為 ⏭，前置條件 SA-335 未合入，不在本單。
- 工作中、閒置、草稿、五種模式、256 色與 NO_COLOR 的既有 PASS 不退步。

## 驗證（swe 必做，貼實跑輸出）

1. 測試：多行與 200 中文字送出後，畫面每列底色 50,50,50、寬度 100（以 SGR 狀態機判定）。
2. 既有 `dialogue` 測試與 `d200_dialogue_style` 測試通過。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 D-200 #01b、#01c。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-verify-fail.md`（重驗段，`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-200 原分支修。
- PM：D-200 狀態改回 In Progress 或登錄新 defect。

## Reply

- 決定：需修，實作缺陷。根因（TTY 回顯列未重繪）為推論，須於 swe 重現時確認。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-verify-fail.md`（重驗段）。
- 未實跑：本次未執行 cargo 或驗收腳本。
