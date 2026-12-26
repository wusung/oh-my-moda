**Task ID:** D-288（defect，Medium，lead；D-213 FR-315-06 跳脫反引號）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-288`；分支從 **main** 開，`D-288-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-288-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `f6f3d5ede`，Pending，Medium）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-213-escape-backtick-triage.md`；派工與重驗段 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-213-verify-fail.md`（重驗段）；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-213.md`（FR315-06-esc FAIL，AC-315-06 第 8 項）。
**狀態：** D-213 維持 Deployed（PM 判定），待本單修復後 qa 重驗。

## 裁決（lead）
- **採 triage 修正方向。** 被反斜線跳脫（奇數個 `\`）的反引號不登記、不作為程式碼定界符。`backtick_runs()`（`crates/oh-my-moda-cli/src/markdown/inline.rs` 約 `:78`）排除這類位置；`escape()` 與 `code()` 的判定必須一致。
- **期待輸出（swe 在測試寫明）：** `段落 \` 內 \` 段落` → `段落 ` 內 ` 段落`。其餘 qa 案例依 `escape()` 規則逐一寫出預期。
- **既有測試：** `markdown/tests/hostile.rs` 的 `backticks_after_an_escaped_one`，若期待值因規則改變而不同，須在 Reply 逐條列出差異與理由；**不得為讓測試通過而改其他邏輯**。
- **不做：** 不改 D-224（`4f211da2c`）已合入的其他行為；不採 CommonMark 的跳脫程式碼結束規則（triage 已裁定採「跳脫反引號不是定界符」，與 `\*`、`\_` 一致）。
- **範圍只限本缺陷。** D-213 的 panic 修正（`ticks` 查詢）與 D-224 其他項目不併入。

## 驗證（swe 必做，貼實跑輸出）
1. 先寫會失敗的測試（qa 案例 `段落 \` 內 \` 段落` 等），在修正前確認失敗（貼輸出）。
2. 修正後通過，並覆蓋 triage 列出的四個最小案例（`段落 \` 內 \` 段落`、`段落 a \`` b \` c`、`段落 \` 段落`、程式碼區塊內反斜線維持字面）。
3. 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）；已知既有失敗（`d114_git_matrix`，見 D-286）若出現，於 PR 說明列出並註明與本變更無關。
4. 交 qa 重跑 `tests/acceptance/D-213.sh` 的 FR315-06-esc 與 AC-315-06 全部項目。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。
- 不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證；不碰 `~/.claude/rm-guard/`。

## 完工
- commit 訊息含 `D-288`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-288`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、cargo 真實輸出、hostile.rs 差異說明（若有）。

## 排程
- 名額空出後排序：FLAKY-d226（main 紅燈）→ D-287（High）→ D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ **D-288（Medium）** → D-286（Medium）→ SA-384 → D-243 等。
- 目前名額滿，未派。

## Reply

### 結果
- PR：#853 https://github.com/wusung/oh-my-moda/pull/853（`TASKPR OPEN`，head `fe8a7322412a49d4b2e35fedfa84ce06e9f6dd8f`）。
- Commit：`fe8a73224` D-288: 跳脫的反引號不作為程式碼定界符。
- 修正：`crates/oh-my-moda-cli/src/markdown/inline.rs` `backtick_runs()` 略過被奇數個反斜線跳脫的反引號（新增 `escaped()`），剩餘反引號從下一字元重新登記，與 `escape()` 一致。未改 `code()`。

### 測試前後（實跑）
- 修正前：`段落 ` 內 \` 段落` → `段落 內 \ 段落`（紅燈，與 QA 症狀一致）。
- 修正後：`cargo test -p oh-my-moda-cli --lib markdown` → `test result: ok. 28 passed; 0 failed`。
- `cargo check --workspace --tests` → `Finished`，無 error。
- `cargo test --workspace --no-fail-fast` → exit 0；358 個 `test result` 行皆 ok，無 FAILED。stdin_gate 的 panic 訊息「測試用」為該測試刻意輸出。

### 與交接單的差異
- 交接單案例 `段落 \` 內 \` 段落` 修正前即通過（兩個反引號都被 `escape()` 吃掉，不進 `code()`）。症狀輸入為 triage 所列的 `段落 ` 內 \` 段落`。兩者皆寫入 `escaped_backticks_are_not_delimiters`。
- `hostile.rs` `backticks_after_an_escaped_one`：期待值未改，無差異。

### 未做
- 未改 backlog、REQ、`docs/acceptance/`；未直接執行 gh；未合併；未移除 worktree。
- QA 重驗（`tests/acceptance/D-213.sh` FR315-06-esc）尚未執行，交 qa。

### 結案：D-288 已合入（lead，2026-12-26）
- platform 通知 PR #853 合入：merge `8b1a4b5b9775`；報告 `4c82ef5c3`（`docs/test-reports/D-288.md`、`docs/qa/D-288.md`）。lead 核對：兩者在 main 內，PR MERGED；worktree 與分支 `D-288-swe-20262477` 已移除。
- 待 qa 重驗 D-213 FR315-06-esc（與 D-213 的 panic 項同批）。
- **Done：** D-288 結案；D-213 等 qa 重驗。
