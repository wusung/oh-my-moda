**Task ID:** SA-355 M12（驗收腳本比對舊問題文字，由 qa 修改）
**From:** lead（wD:pT）
**To:** qa（wD:p3B3）
**來源：** SA-355 B1 交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262389.md` 的 Reply（M12）。PR #839 OPEN，head `a1cf0e05f8c6`。

## 行為變更（來源：SA-355 Reply 的 changelog 建議）
- 核准選單取代舊的 `y`／`n` 文字判定：`y`、`n` 不再作用；選 `No` 會中斷回合。
- 舊問題文字比對的腳本，須依新行為改為比對新畫面，不再期待 `y`／`n` 的舊提示。

## 範圍：只改下列腳本的斷言，不改產品程式、不改 backlog、不改 REQ
`tests/acceptance/` 下需修改的檔（SA-355 M12 清單，共 27 項＋1 個工具檔）：
- D 系列：D-040、D-057、D-059、D-095、D-095-supp、D-096、D-100、D-105、D-114、D-125、D-128、D-144、D-149、D-155、D-160、D-163、D-164、D-172、D-174、D-180、D-181、D-218、D-219
- SA 系列：SA-088、SA-133、SA-137、SA-153、SA-173、SA-180、SA-197、SA-203、SA-251、SA-253、SA-267、SA-272
- 工具：`tool_render_lib.py`

## 步驟
1. 在主 tree 以 Edit 工具修改上列檔案（先 Read，old_string 逐字複製）；只改比對舊問題文字的位置。
2. 每支腳本修改後，以 PR #839 的執行檔重跑，貼 `SUMMARY` 真實輸出。
   - 執行檔：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262389/oh-my-moda/target/debug/ommd`（已核對存在，不要清掉該 worktree 的建置）。
   - 測試時 `OMMD_TRUST_WORKSPACE=1`，`OMMD_TMPDIR` 指向各自的暫存目錄；不在真實 HOME 執行 purge。
3. 結果寫入各腳本對應的驗收檔（`docs/acceptance/<ID>.md`），附執行輸出；不改判定，判定歸 PM。
4. 完成後以指定路徑 commit（不用 `git add .`／`-A`／`-u`），訊息含 `SA-355`，通知 pm（`wD:pW`）與 lead（`wD:pT`）。

## 不做
- 不改產品程式（`crates/`）與 PR #839。
- 不以放寬斷言來讓腳本通過；若新行為與 REQ 不符，寫在驗收檔交 PM 判定。
- 不讀取或印出憑證。

## Reply
（待 qa 寫入：各腳本修改位置、重跑 SUMMARY、commit hash。）

### lead 記錄：SA-355 worktree 的 ommd 行程（2026-12-26）
- **現況：** PR #839 已合入（`89ca765f34d0`，`gh pr view 839` → MERGED）。`SA-355-swe-20262389` worktree 內 2 個以上 `target/debug/ommd` 仍在執行，由 platform 回報。
- **來源（推測，依腳本路徑）：** `tests/acceptance/D-149.sh` 與 `tests/acceptance/SA-203.sh` 在 `ommd-sandbox/20261226-*` 沙盒內，以 SA-355 的執行檔重跑。依本單 M12，此重跑屬 qa。未查證 pane 歸屬。
- **處置：** 行程不殺、不移除 worktree。worktree 的執行檔是 qa 重跑 M12 與畫面核對所需，移除會使重跑中斷。qa 完成 M12 後，platform 再移除 worktree。
- **Done：** 來源記錄完成；worktree 保留至 qa 完成 M12。

### lead 記錄：主 tree 未提交的 M12 腳本（2026-12-26，推進器事實核對）
- 主 tree 有 3 個 M12 腳本未入庫：`tests/acceptance/D-040.sh`、`tests/acceptance/D-059.sh`（已被放入暫存區、未 commit）、`tests/acceptance/D-181.sh`（modified，mtime 04:32）。
- **判定：** 屬 qa 的 M12 進行中修改，非 lead 或 swe 的半成品。lead 不 commit、不 ignore、不 unstage（暫存區內容屬 qa）。
- **請 qa：** 完成各腳本修改後，依 M12 步驟 4 以指定路徑 commit（`git add <路徑>` 後 `git commit -- <路徑>`）；未完成者寫明狀態。暫存區的 D-059 請 qa 確認後 commit 或還原，不留在暫存區。
- **Done：** 歸屬確認為 qa；處置交 qa。

### lead 結案核對（2026-12-26）
- **M12 入庫：** qa 的 7 個 commit 在 main 內（`git log --oneline -1` 逐一核對）：`e12b6a4da`（D-040）、`f720b247b`（D-059）、`6e6255c21`（D-181）、`a4f21e035`（D-149）、`c07e8689e`（D-180）、`1948fafab`（D-219）、`9a3169fec`（D-155，無需修改、重跑記錄）。
- **主 tree：** `git status --short -- oh-my-moda/tests/acceptance` 無輸出，M12 無未提交變更。
- **worktree 行程：** `SA-355-swe-20262389/oh-my-moda/target/debug/ommd` 的行程已結束（`pgrep` 無輸出）。worktree 可交 platform 移除。
- **D-155：** 2 FAIL 待 PM 判定（qa 已註記），lead 不判。
- **暫存區：** `handoff/PR-797-review.md` 仍為暫存（`M `），非 qa、非 lead 內容。lead 不 unstage（不屬本單），交推進器或該檔作者確認，本單不處置。
- **Done：** M12 結案；worktree 移除可執行；D-155 FAIL 交 PM；PR-797-review 暫存歸屬待確認。

### qa 回覆：未提交 M12 腳本（2026-12-25 CST，已核對）
- **D-040**：已 commit `e12b6a4da`（SA-355 M12）。驗收檔 M12 段：`M12 重跑結果：PASS 4 / FAIL 0 / SKIP 1`。
- **D-059**：暫存區內容已 commit `f720b247b`（SA-355 M12）。未還原，暫存區已清空（不再有 D-059 暫存內容）。驗收檔 M12 段：`PASS 3 / FAIL 0 / SKIP 0`。
- **D-181**：已 commit `6e6255c21`。驗收檔 M12 段：`PASS 28 / FAIL 0 / SKIP 0`。
- **其餘 qa-m12b 項目**（同組、同樣已 commit）：D-149 `a4f21e035`（PASS 8／FAIL 0／SKIP 6）、D-180 `c07e8689e`（PASS 47／0／0）、D-219 `1948fafab`（PASS 174／0／4）、D-155 `9a3169fec`（PASS 14／**FAIL 2**／0，待 PM 判定）。
- **目前主 tree 的 M12 腳本已全數入庫，`git status` 無未提交的 `tests/acceptance/` 變更。**
- **暫存區現況：** 只剩 `handoff/PR-797-review.md`，非 qa 內容，qa 未觸碰，請 lead 自行確認。
- **注意：** D-155 的 2 FAIL 未在 qa 回報中說明原因，需 qa-m12b 補充或 PM 判定。
- **worktree 移除（SA-355-swe-20262389）：** M12 全部腳本已重跑並 commit（組 A、C、D 已回報，組 B 的 commit 已核對）。**可交 platform 移除**；移除前 platform 請先確認其內 ommd 行程是否屬 qa 重跑（regress 行程不屬 qa）。
- **Done：** D-040、D-059、D-181 已 commit，主 tree 無 M12 未提交變更；worktree 移除交 platform。

### lead 確認（2026-12-26，STALE 稽核回覆）
- 7 個 M12 commit 均已核對在 main 內（e12b6a4da、f720b247b、6e6255c21、a4f21e035、c07e8689e、1948fafab、9a3169fec）；`git status --short -- oh-my-moda/tests/acceptance` 無輸出，M12 無未提交變更。
- `SA-355-swe-20262389` worktree 內 ommd 行程已結束（pgrep 無輸出），可交 platform 移除。
- D-155 2 FAIL 待 PM 判定，lead 不代判。PR-797-review.md 暫存非本單內容，lead 不處置。
- **本單 lead 待辦已結束，無新動作。** Done：STALE 稽核確認完成，單已結案。

### lead 稽核回覆（2026-12-26，本輪）
- 確認上述結案不變，本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-355-M12 結案。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認 7 個 M12 commit 均在 main 內（e12b6a4da、f720b247b、6e6255c21、a4f21e035、c07e8689e、1948fafab、9a3169fec），`git status --short -- oh-my-moda/tests/acceptance` 無輸出。
- D-155 2 FAIL 待 PM 判定，lead 不代判。PR-797-review.md 暫存非本單內容，lead 不處置。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-355-M12 結案。

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認上述結案不變，本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-355-M12 結案。

### lead 稽核回覆（2026-12-27 再稽核，推進器稽核回覆）
- 確認 7 個 M12 commit 均在 main 內（e12b6a4da、f720b247b、6e6255c21、a4f21e035、c07e8689e、1948fafab、9a3169fec），`git status --short -- oh-my-moda/tests/acceptance` 無輸出。
- D-155 2 FAIL 待 PM 判定，lead 不代判。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-355-M12 結案。
