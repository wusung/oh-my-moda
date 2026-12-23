**Task ID:** REGRESS-c840e208b-scripts（回歸 FAIL 的腳本問題）
**From:** coordinator（使用者 2026-12-23 要求處理回歸 FAIL 判讀）
**To:** qa
**Background:** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c840e208b-classification.md 把 63 項 FAIL 分為腳本／環境 29（10 項報告後已修）、產品缺陷 33、不穩定 1。分類來自子 agent 讀碼與讀報告，沒有重跑；改之前先核對。
**Scope:** 只修腳本：(1) 作廢或 Rejected 任務（SA-085、SA-207、SA-214、SA-240、SA-060-swe-ommd-handoff-location-defect）核對 backlog 後列入 oh-my-moda/tests/acceptance/.regress-skip；(2) 斷言仍是舊行為（D-056、SA-062、SA-102、SA-253）依現行條文更新；(3) SA-131、D-053 #2、SA-066 #6 讀 .mcp.json approved 欄位（推測原因，先實測）。其餘未修的 A 類照分類檔處理。回歸器把輔助檔當腳本執行一項不用改，coordinator 處理。
**Notes:** 不為了轉 PASS 放寬斷言；機器 CPU 超載，只重跑改到的腳本。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply
