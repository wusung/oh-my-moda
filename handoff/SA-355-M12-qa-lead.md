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
