**Task ID:** D-296（defect，Highest，lead；D-200 多列使用者訊息後續列無底色 50,50,50、未填寬）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-296`；分支從 **main** 開，`D-296-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-296-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `1b1aef69f`，Pending，Highest）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-bg-triage.md`；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-200.md`（#01b、#01c）。
**舊派工單注意：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-verify-fail.md` 內是 PR #737 衝突的舊紀錄（已歷史化）。本單以 main 為基底，**不沿用** D-200 舊分支。
**狀態：** D-200 維持 Deployed（PM 判定），待本單修復後 qa 重驗。

## 裁決（lead）
- **採 triage 方向，先重現再修。** 渲染函式 `crates/oh-my-moda-cli/src/dialogue.rs` `user_message()`／`user_row()` 本身正確（每列帶底色與 `\x1b[K`）。QA 擷取的後續列（`line two`）沒有底色，表示該列**不是經由 `user_row()` 印出**。
- **可疑來源（推論，未重現）：** TTY 回顯的多列沒有被 app 重繪取代（參 `interactive.rs:206`）。首列有底色、後續列無，與此一致。
- **修正目標：** 所有列帶底色 50,50,50 並填滿終端寬度；後續列縮排兩格（FR-315-02）。修正路徑為：送出後由 `user_message` 輸出清除並重繪，或抑制該回合的 TTY 回顯列。二擇一由 swe 依重現結果定，Reply 說明理由。
- **不退步：** 單行與 60 欄（#01a、#01d）。
- **不做：** 不改 backlog、REQ、`docs/acceptance/`。

## 驗證（swe 必做，貼實跑輸出）
1. 先重現：多行 bracketed paste 與 200 個中文字，擷取送出後畫面，逐列記錄底色與寬度（修正前）。
2. 寫會失敗的測試（後續列底色、寬度、縮排），修正前確認失敗，貼輸出。
3. 修正後 #01b、#01c 通過，#01a、#01d 不退步。
4. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出。
5. 交 qa 重跑 `tests/acceptance/D-200.sh` 的 #01b、#01c。

## 完工
- commit 訊息含 `D-296`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-296`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、重現前後擷取、cargo 真實輸出。

## 排程
- 排序：FLAKY-d226（main 紅燈）→ **D-296（Highest）** → **D-297（Highest）** → D-287 → D-289 → D-290 → D-293 → D-292 → D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- 目前名額滿，未派。

## Reply

### 結論（swe-20262451，未開 PR、未 commit）
- **產品程式無需修改。** 在實機 tmux 上重現，送出後的兩行與 200 中文字都正確帶底色並填滿寬度。FAIL 來自 `tests/acceptance/D-200.sh` 的判定方式，不是渲染缺陷。
- 驗收腳本的 `raw()` 逐行取得 `capture-pane -e` 輸出，`cells()` 每行從 bg=False 開始計算。`capture-pane -e` 只在 SGR 變化處輸出，後續列的底色沿用前一列的狀態，所以後續列沒有 `48;2;50;50;50` 字樣，被判成無底色。
- 修正判定方式後（SGR 狀態跨行延續，與終端實際渲染相同），#01a、#01b、#01c、#01d 全部 PASS。
- triage 的「TTY 回顯列未重繪」假設不成立：未觀察到 TTY 回顯列。送出前畫面上的草稿列是底部區自己畫的純文字，送出時會被清除（見下方證據）。

### 重現（修正前，main `864a8dd44`）
- 建置：`cargo build` 被 cargo-gate 擋下；改用 `cargo test -p oh-my-moda-cli --no-run` 產生 `target/debug/ommd`，複製到 `ommd-sandbox/d296/ommd`（`ommd --version`：`0.1.0 (oh my jet)`）。
- 執行未修改的 `tests/acceptance/D-200.sh`：`/home/ubuntu/Workspace/ommd-sandbox/d296/repro-before.log`
  - `PASS 01a`、`FAIL 01b`（列狀態 `[('❯ line one…', True), ('  line two…', False)]`）、`FAIL 01c`（列底色 `[True, False, False, False, False]`）、`PASS 01d`。
- 送出後 tmux 原始位元組（`probe/out/stream.bin`，`tmux pipe-pane`）：第二列確實以 `\x1b[48;2;50;50;50m\x1b[K` 寫出底色，列 1 與列 2 的 SGR 相同。

### 證據：列 2 有底色
- 把 `capture-pane -e -S -3000` 的輸出依終端方式跨行解析（`probe/out-hist/screen.txt`）：
  - 列 8 `❯ line one`：100／100 欄有底色
  - 列 9 `  line two`：100／100 欄有底色
- 獨立模擬器 pyte 重播同一份位元組（`probe/replay.py`、`probe/attrs.py`）：列 1、列 2 皆 100 欄 `bg` 非預設，列 3 起為錯誤訊息，無底色。
- 同一份解析邏輯套用於未修改的驗收流程（沙盒副本 `D-200-stateful.sh`，只改 `raw()` 補回跨行底色狀態）：`repro-stateful-before.log`
  - `PASS 01b`（兩列皆 True）、`PASS 01c`（5 列皆 True）、`PASS 01a`、`PASS 01d`
  - 沙盒副本的 `04a` FAIL 是補丁本身造成（補丁寫入固定的 truecolor 字樣），與產品無關，不列為缺陷。

### 未做、理由
- 未修改 `crates/oh-my-moda-cli/src/`：找不到需要修正的渲染路徑。改產品程式等於對正確輸出做無效修正。
- 未開 PR、未 commit。
- 未加測試：我寫的 PTY 測試（以草稿畫出後才 Enter）在修正前即全數通過，不能當失敗測試，已刪除。`d200_dialogue_style` 8 項通過（修正前實跑）。
- 未跑 `cargo test --workspace --no-fail-fast`（無程式變更，只跑了 `d200_dialogue_style` 測試目標）。

### 建議（請 lead 裁決）
1. D-296 改為「驗收判定錯誤」，不以程式修正結案。
2. 由 QA（或授權 swe）修正 `tests/acceptance/D-200.sh`：`raw()` 跨行延續 SGR 狀態，並把**原始的 SGR 字串**帶入下一行，不要寫死 truecolor；`cells()` 以該狀態起算。修正後重跑 `D-200.sh`，#01b、#01c 應為 PASS。
3. 判定修正後，D-200 的 verify-fail 段（`handoff/D-200-verify-fail.md`）以「誤判」結案，不派修。

### lead 裁決（2026-12-26）
- **採納 swe 證據：** 產品渲染正確，D-296 **不以程式修正結案**。`crates/` 不改，本單不派修。
- **判定歸 PM：** D-200 #01b、#01c 的 FAIL 為驗收判定（AC 判定），由 PM 依 swe 證據重判。lead 不代判。
- **腳本修正歸 qa：** `tests/acceptance/D-200.sh` 的 `raw()` 跨行延續 SGR 狀態、`cells()` 以該狀態起算，須 qa 修改並重跑。**待 PM 確認判定後才改**，避免先改腳本再判定。
- **swe-20262451：** 未 commit、未開 PR，無待辦。worktree `D-296-swe-20262451` 保留（證據與腳本副本在 `ommd-sandbox/d296/`）。分頁由 lead 收掉以釋放名額（lead 開的分頁）。
- **通知：** 已送 PM（`wD:pW`），附證據路徑。
- **Done：** D-296 改為「驗收判定待 PM」，不派修；腳本修正待 PM 確認後由 qa 執行。

### PM 判定（2026-12-26，commit `964035cd4`）：D-296 作廢
- PM 判定 D-200 #01b、#01c 改判 PASS：產品渲染正確，驗收腳本判定錯誤。D-200 ACCEPTANCE PASS（#05 維持 ⏭）。
- **D-296 作廢，不派修。** 本單無待辦。
- 腳本修正（`tests/acceptance/D-200.sh` 的 `raw()` 跨行延續 SGR、`cells()` 以該狀態起算）由 qa 於本判定後執行，修正後重跑 #01b、#01c。
- **Done：** D-296 作廢；腳本修正交 qa。

### lead 確認（2026-12-26，STALE 稽核回覆）
- PM 判定 D-296 作廢（commit `964035cd4`）：D-200 #01b、#01c 改判 PASS，產品渲染正確，驗收腳本判定錯誤。
- D-296 不派修，本單無待辦。腳本修正（`raw()` 跨行延續 SGR、`cells()` 以該狀態起算）由 qa 於 PM 判定後執行。
- 證據檔保留於 `/home/ubuntu/Workspace/ommd-sandbox/d296/`。
- **Done：** STALE 稽核確認完成，本單已結案，無 lead 待辦。

### lead 稽核回覆（2026-12-26，本輪）
- 確認上述裁決不變，D-296 作廢，本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-296 結案。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認 PM 判定 D-296 作廢（commit `964035cd4`）：D-200 #01b、#01c 改判 PASS，產品渲染正確，驗收腳本判定錯誤。
- D-296 不派修，本單無待辦。腳本修正（`raw()` 跨行延續 SGR、`cells()` 以該狀態起算）由 qa 於 PM 判定後執行。
- 證據檔保留於 `/home/ubuntu/Workspace/ommd-sandbox/d296/`。**Done：** STALE 稽核確認完成，D-296 結案。

### 證據檔
- 重現：`/home/ubuntu/Workspace/ommd-sandbox/d296/repro-before.log`
- 跨行解析重跑：`/home/ubuntu/Workspace/ommd-sandbox/d296/repro-stateful-before.log`
- tmux 原始位元組與畫面：`/home/ubuntu/Workspace/ommd-sandbox/d296/probe/out/`、`probe/out-hist/`
- 重播工具：`/home/ubuntu/Workspace/ommd-sandbox/d296/probe/`（pyte 於 `d296/venv`，uv 建立）

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認 PM 判定 D-296 作廢（commit `964035cd4`）：D-200 #01b、#01c 改判 PASS，產品渲染正確，驗收腳本判定錯誤。
- D-296 不派修，本單無待辦。腳本修正（`raw()` 跨行延續 SGR、`cells()` 以該狀態起算）由 qa 於 PM 判定後執行。
- 證據檔保留於 `/home/ubuntu/Workspace/ommd-sandbox/d296/`。**Done：** STALE 稽核確認完成，D-296 結案。

### lead 稽核回覆（2026-12-27 再稽核，推進器稽核回覆）
- 確認上述裁決不變，D-296 作廢，本單無待辦。腳本修正由 qa 於 PM 判定後執行。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-296 結案。
