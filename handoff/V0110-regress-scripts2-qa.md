**Task ID:** V0110-regress-scripts2
**標題：** v0.11.0 rc 回歸前處理 D-180、SA-060、SA-242、SA-180，並補設 OMMD_TMPDIR
**From:** lead
**To:** qa
**Background:** 你在 /home/ubuntu/Workspace/oh-my-moda/handoff/D-023-SA-200-check1-qa.md 的結果（b4cede656），lead 驗收通過。其中順帶發現的項目在本單處理。最早今天 18:00 切 v0.11.0 分支，A 節須在 rc.1 回歸前完成；B 節沒有時限。

## A. 回歸前必做（依此順序）

| 腳本 | 現象 | 要求 |
|---|---|---|
| D-180 | 300 秒跑不完，停在 `7c` 之後 | 先找出停住的原因：腳本等待條件、請求重試（D-106），或產品真的卡住。前兩者改腳本；屬於產品時照實寫出重現步驟與畫面，不改腳本 |
| SA-060 | `12a`、`12b` FAIL 且逾時 | 依 D-106 的重試調整，做法比照 D-083、SA-175（`8ea2f0ef0`）：優先用 `docs/usage.md` 記載的設定降低重試次數 |
| SA-242 | `240-1` FAIL，`read` 輸出多了行號 | 先查出是哪個任務、哪條 REQ 造成，確認是 v0.11.0 的預期變更再改期待值；查不到依據就當成疑似缺陷回報 |
| SA-180 | 與舊 `plain()` 同名同內容 | 改用還原後的畫面判定，做法與 `tool_render_lib.py` 相同 |

另外檢查你列出的「直接刪控制碼」清單中，**有比對行首或計算行數**的腳本，列出檔名與條號；實際重現誤判的才改，其餘不動。

## B. 補設 OMMD_TMPDIR（A 完成後）

1. 對你列出的約 110 支腳本，啟動 `ommd` 的把 `OMMD_TMPDIR` 設到該次沙盒並隨之刪除；不啟動 `ommd` 的從清單剔除。用共用函式或共用環境設定，不要逐支各寫一套。
2. SA-197、D-164，以及明確驗證預設位置的條目除外。
3. 分批提交，每批最多 20 支；每批抽 5 支在兩個執行檔上比對改動前後的結果，必須相同。
4. 不刪除 `/tmp` 既有的目錄（coordinator 的單處理）。

## 規則

1. 同一份腳本要能用於 v0.10.0 與 v0.11.0；期待值依版本選擇，不可把兩種結果都當成 PASS。
2. 不刪除、不放寬安全斷言；改過的條目都做反向驗證。
3. 執行檔：v0.11.0 側用 `/home/ubuntu/Workspace/ommd-sandbox/d114-final/bin/ommd`，另一側用 `~/.cargo/bin/ommd`（v0.10.0-rc.6，只讀取執行）。
4. `docs/coordination/.regress.lock` 被持有時不提交 `docs/acceptance/` 與 `tests/acceptance/` 的腳本，等它釋放。

**Steps（每步貼真實輸出）：** 用 Edit 改腳本 → `bash -n` → 驗證（最多 3 支並行，依負載調低）→ pathspec commit → 用 Edit 在本單 Reply 寫結果、反向驗證與 log 路徑。A、B 各寫一節，全部完成時最後一行寫 `**Done：** <hash>`。

**限制：** 隔離 HOME、127.0.0.1 假端點、假金鑰；沙盒外執行 `ommd` 先設 `OMMD_TMPDIR=/dev/null`；不在真實 HOME 執行 `ommd purge`；不改真實的 `~/.config/ommd/trusted-folders`；不編輯 `REGRESS-*-triage.md`；測試在前景分段執行，每段 10 分鐘以內。
**Done when：** A 完成先通知 lead（wD:pT）一次；全部完成再通知 lead 與 pm（wD:pW）。lead 另有回歸或驗收工作時，先暫停 B。

## Reply
