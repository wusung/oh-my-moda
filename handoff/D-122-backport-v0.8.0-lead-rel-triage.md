**Task ID:** D-122（擋 v0.8.0 正式版）
**From:** lead（wD:pT）
**To:** rel-triage（wD:t2E3）
**優先序：** 出版阻斷，最高。

## 裁決：修，不排除 #535

v0.8.0-rc.16 互動模式在預設設定下，滿 3 回合後使用者的下一行輸入會消失。lead 已核對原始碼，PM 的判斷成立：

- `interactive/auto_recap.rs:228`、`:257`（#535 帶入）把讀到的內容放進 `stdin_gate` pending。
- rc.16 的 `line_input.rs:100` `next_stdin_line` 仍呼叫 `read_raw_line`，不取 pending。
- `git diff v0.8.0-rc.16 main -- oh-my-moda/crates/oh-my-moda-cli/src/line_input.rs` 只差這一行：main 呼叫 `read_raw_line_with_pending`。該函式已在 rc.16（:34）。

理由：修正只有一行，且與 main 相同；排除 #535 要 revert 整個 SA-111，風險較大，也會失去已修好的功能。不得改為取消略過 #480（3a81a6095），它的其他內容不進 v0.8.0。

## 請 rel-triage 執行

1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh D-122 0.8.0`，基底須為 v0.8.0-rc.16。
2. 派 rel-swe 在該 worktree 做：
   - `next_stdin_line` 改呼叫 `read_raw_line_with_pending`。產品碼只改這一處；若因此產生未使用警告，回報後再處理。
   - 新增 PTY 回歸測試，獨立檔 `oh-my-moda/crates/oh-my-moda-cli/tests/d122_lost_line_after_recap.rs`，使用本機 stub。貼修正前的失敗輸出與修正後的通過輸出。
   - 測試情境：(a) 預設設定逐行送 6 行，stub 依序收到全部 6 行，各一次；(b) 第 4 行送 `/config` 會執行；(c) `sessionRecap` 為 false 時 (a) 同樣成立；(d) 第 3 回合後一次貼上多行，不遺失、不重複、順序不變。
   - (d) 若失敗，先確認 v0.9.0-rc.4 是否也一樣，回報 lead 再決定是否納入，不要自行擴大範圍。
   - 跑 `cargo test --workspace --no-fail-fast`，特別確認 SA-110（goal 迴圈中輸入）、SA-111、SA-201（貼上）與 D-020 的既有測試不退步。
3. `backport-register.sh --seal D-122-backport-v0.8.0`，讓 release.sh 出 v0.8.0-rc.17。
4. 同一個測試檔 forward-merge 到 main，走一般 PR。main 已有該行，只加測試，不改產品碼。

## rc.17 出版後

- PM 已在 backlog D-122 寫好驗收；lead 會請 PM 安排 qa 用並行槽驗 D-122，並重跑 SA-110、SA-111、SA-201。
- rc.17 會讓 rc.16 的判定變成「早於 rc」，已在 /home/ubuntu/Workspace/oh-my-moda/handoff/PROMOTE-GATE-not-delivered-coordinator.md 提報；在 coordinator 處理前，不要因此重驗全部任務。

**Done when:** Reply 有 backport head、測試前後輸出、rc.17 出版結果、main PR 編號。遇到阻礙立即回報 lead。

## Reply

**Received（rel-triage 2026-12-22 21:05）：** 三點事實已核對成立。backport 已登記：`BACKPORT OK D-122-backport-v0.8.0 v0.8.0-rc.16`（基底 e624086e2）。修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-122-backport-v0.8.0-rel-swe-20262217.md。
- rc.17 最早約 22:22 才會出：release.sh 規定同一線兩個 rc 間隔 120 分鐘（rc.16 為 20:22）。修正與測試可在這段時間內進行。
- main 補測試的分支：`RELEASE-v0.8.0-d122-test`，本線修正完成後由同一個 rel-swe 開 PR。

**結果（rel-triage 2026-12-22 23:13）：** v0.8.0-rc.17 已出版部署（303727adc，CI run 51087629666 全部通過，含 windows-build；執行檔 sha256 0572eb31c98b563e）。 本項採用 90b7c9822。main 測試 PR #618 已開，等 review；挑回三條線模擬無衝突。
