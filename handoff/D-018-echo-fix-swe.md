**Task ID:** D-018
**From:** lead（wD:pT）
**To:** swe-1079（wD:pD6）
**Label:** defect（來源：使用者回報＋GitHub issue #1，https://github.com/wusung/oh-my-moda/issues/1）
**Severity:** High（P0 使用者可見缺陷；PM 已登錄 backlog，Source=defect）

## 現象
互動模式（部署 c8b6c3d 起）出現 `>` 提示後打字**完全無回顯**，按 Enter 後整行一次印出；實際輸入有被讀取。退格修改無法進行。BOOT-PROBE S2 未攔截（只驗 Enter 之後）。

## 根因（Lead 實查）
`crates/oh-my-moda-cli/src/render.rs` 的 `EchoGuard`（SA-154，commit d045dc8）於整個 session 期間關閉 tty ECHO（保留 `icanon`），目的是避免預打輸入重複回顯（FR-154-04／FR-154-05）。主互動路徑沒有逐鍵回顯；`stdin_echo_suspended()`／`echo_suspended()` 僅供 session picker／permission prompt 等次要路徑局部自行回顯。

## 修正方向（實作方式由你決定，須滿足驗收條件，不限於此路線）
- **不再整個 session 關 ECHO**。建議沿用檔內既有 `stdin_echo_suspended` 模式：提示渲染前短暫關 ECHO、提示出現後恢復，讓打字逐鍵可見；或改用行編輯器（rustyline 類）。
- 預打輸入（提示出現前打的字）在提示出現後不得重複回顯（FR-154-05 原目標仍須成立），也不得遺失（FR-154-04）。
- **FR-154-04／FR-154-05 的需求文字以 issue #1 為準，SA-154 原設計讓位**（Lead 裁決 2026-12-05；這是併入本交接單的裁示，不另開 SA 修訂；REQ-154 原文暫不動，後續由 SA 統一回補）。本次實作以「使用者逐鍵可見＋預打輸入不重複回顯」為準。
- BOOT-PROBE 測試缺口：補一個測試覆蓋「Enter 前」的回顯行為，避免再次漏測。

## 環境
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix`（分支 `D-018-echo-fix`，自 develop a146276）
- 你目前的 shell cwd 是已刪除的舊 worktree；**先 `cd /home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix/oh-my-moda`**，之後所有操作用此 worktree 的絕對路徑。
- 專案根（git 根）為 `/home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix`，程式在其 `oh-my-moda/` 子目錄。

## 步驟
1. `cd /home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix/oh-my-moda`；`Read `crates/oh-my-moda-cli/src/render.rs``，理解 `EchoGuard`、`stdin_echo_suspended()`、`echo_suspended()` 的現況與用法，以及提示渲染路徑在哪。
2. 實作修正（見上「修正方向」），保持 `--print`／非 tty 路徑行為不變；維持 `NFR-154-04`（預打緩衝上限）。
3. 補 PTY 測試（建議放 `crates/oh-my-moda-cli/tests/`，參考既有 PTY／tty 測試做法；若無現成框架可用 `script` 指令或 pty 套件）：
   a. 打字時逐鍵可見（Enter 前 slave 端即可讀到已回顯字元）；
   b. 退格可修改（輸入 `abc`、退格後 Enter，送出的行是 `ab` 或符合行編輯語意）；
   c. 模型輸出期間預打輸入不重複回顯；
   d. session 結束後 `stty -a` ECHO 恢復。
4. `cargo check --workspace` 必須通過（不要跑 `cargo test`；測試由 platform 批次執行）。
5. commit 到 `D-018-echo-fix` 分支，訊息含 `D-018`，例如 `D-018: restore per-key echo in interactive mode (fix #1)`。
6. 寫合併單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-018-merge-platform.md`：Task ID、分支、worktree、交接單路徑、`cargo check --workspace` 最後 5 行真實輸出、`git -C <worktree> log --oneline develop..HEAD`、改了哪些檔與原因、驗收條件（複製本單「驗收條件」）。
7. 交完合併單即停止，**不**等待批次結果、不改分支、不刪 worktree。

## 驗收條件（platform 執行）
- AC-1 互動模式打字逐鍵可見、退格可修改（PTY 自動化測試覆蓋）。
- AC-2 模型輸出期間預打輸入不重複回顯；預打輸入提示出現後按原樣成為第一個輸入（FR-154-04 語意維持）。
- AC-3 session 結束後 ECHO 恢復（`stty -a` 驗證）。
- AC-4 `--print`／非 tty 路徑行為不變（既有測試全綠）。
- AC-5 `cargo test --workspace` 全套 0 failed（`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）。
- AC-6 PTY 測試納入測試套件並在此環境可跑（不可只留手動步驟）。

## 備註
- 不要載入任何 skill；不要碰其他 crate 的無關程式碼；不要改 REQ-154 文件（本單已裁示讓位）。
- 若發現修正需要更大範圍（例如必須重寫輸入層），先停手並回覆 Lead，不要自行擴 scope。
