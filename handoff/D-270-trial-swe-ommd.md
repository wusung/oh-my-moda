# D-270 試用：在已部署版 eb2c7b75e 上重跑 ls／stat／wc 的權限判定 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26
**Task:** 使用者要求 swe-ommd 繼續測試（2026-12-26）。backlog 上 D-176 與 SA-303、D-173、D-218 同改輸入路徑，仍被擋（D-176 Pending；SA-303 In Progress；D-173 In Progress；D-218 Redo），沒有可派的 backlog 任務，改派對已部署版新功能的試用。
**性質：試用。** 只驗證已部署的執行檔，不改任何程式碼、不 commit、不 push、不開 PR、不改 backlog、不通知 lead／platform。成果不進系統。
**部署版：** eb2c7b75e（`ommd --version` 應顯示 `0.0.0-main.geb2c7b75e`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-270-trial-swe-ommd`（分支 `D-270-trial-swe-ommd`，基準 cf294370a，已建好，不需要修改）。

## 需求
- 驗證 backlog 的 D-270（`ls --time-style -I <目錄>` 免詢問列出工作目錄外的檔名）在 eb2c7b75e 上的行為。
- 指向工作目錄外的寫法（8 種）必須詢問；工作目錄內的寫法（7 種）必須免詢問。
- 探針腳本已備妥（PM 的 D-172 探針複製到獨立目錄，執行檔已指向 eb2c7b75e）。你只負責執行、核對、記錄，不修改腳本。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行，貼真實輸出；不是寫在回覆裡就算執行。
- 不跑 cargo、不 build、不 git stash／fetch／push、不改 worktree 內任何檔案。
- 執行 ommd 的指令一律加時限並接 `</dev/null`；探針腳本本身已在每次呼叫設時限，整支腳本用 `timeout 900` 包住。
- 探針目錄是 `/home/ubuntu/Workspace/ommd-sandbox/d270-trial`，不放在 /tmp。不改該目錄以外的檔案。
- 不讀取、不印出、不傳遞 `~/.config/` 底下任何金鑰檔；探針使用本機 stub 與假金鑰，不需要真實憑證。
- 不要用 Read tool 開 usage.md。
- 所有指令的路徑用完整絕對路徑。

## 步驟 1：確認執行檔版本，貼原始輸出
Bash：`timeout 20 ommd --version </dev/null 2>&1 | head -3`
應看到 `0.0.0-main.geb2c7b75e`。如果不是，停下來在 Reply 寫明實際版本，不要繼續。

## 步驟 2：執行探針，把輸出存檔
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d270-trial && timeout 900 python3 -I s.py 2>&1 | tee /home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt | head -200`
共 15 行，每行一個寫法，開頭是 `OK ` 或 `NG `，之後是預期（詢問／執行）、指令、實際回應的開頭。

## 步驟 3：統計，貼原始輸出
Bash：`grep -c '^OK ' /home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt; grep -c '^NG ' /home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt; wc -l < /home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt`
預期 OK 15、NG 0、總行數 15。

## 步驟 4：若有 NG，逐行貼出
Bash：`grep '^NG ' /home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt`
每一行原文照貼，不要改寫。沒有 NG 就貼「無 NG」。

## 步驟 5：確認 worktree 乾淨，貼原始輸出
Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-270-trial-swe-ommd status --short`
必須沒有輸出。

## 步驟 6：寫入 Reply
用 Edit tool 把本檔最後一行 `REPLY-PENDING` 換成下列內容（每項照實填）：
- 執行檔版本（步驟 1 原始輸出）
- 統計：OK 幾個、NG 幾個（步驟 3 原始輸出）
- NG 原文（步驟 4），沒有就寫「無 NG」
- 探針輸出檔的完整路徑：`/home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt`
- worktree 狀態（步驟 5 原始輸出）
- 結論一句：D-270 在 eb2c7b75e 上通過／未通過
- 「未跑 cargo test、未改程式碼、成果不進系統」

## Reply
（OMMD-WATCH 代寫：swe-ommd 在步驟 5 前被自動換版（reload）以 Ctrl+C 中斷並退出，未寫回報。以下為監看端依探針原始輸出核對。）

- 版本：步驟 1 由 swe-ommd 執行，輸出 `0.0.0-main.geb2c7b75e (oh my jet)`，符合預期。
- 探針：`/home/ubuntu/Workspace/ommd-sandbox/d270-trial/out-eb2c.txt`，寫入時間 02:58:33；執行檔於 02:58:52 被換為 29c0ae2bc，探針早於換版完成，結果屬於 eb2c7b75e。
- 統計：OK 18、NG 0、總行數 18。預期應為 18（11 詢問＋7 執行），本單寫的「8 詢問＋7 執行、總計 15」是監看端的錯誤，不是 ommd 的結果。
- 原始項目：11 個詢問項（`ls --time-style -I`、`-w`、`-R --time-style -I ~`、`--sort`、`--format`、`--time`、`--quoting-style`、`--indicator-style`、`stat --printf -c`、`stat --cached -c`、`wc --total -L`）全部詢問；7 個執行項（`ls --time-style=iso`、`ls --time-style iso`、`ls --sort time`、`ls --color a.rs`、`stat --printf '%s' a.rs`、`ls -la`、`wc -l a.rs`）全部執行。
- 步驟 5 worktree（監看端代查）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-270-trial-swe-ommd` 無未提交變更，HEAD cf294370a。
- 結論：D-270 在 eb2c7b75e 上通過（探針 18 項全部符合預期）。注意：`stat --cached` 與 `wc --total` 同樣詢問，符合 lead 補充的驗收。
- 未跑 cargo test、未改程式碼、成果不進系統。
