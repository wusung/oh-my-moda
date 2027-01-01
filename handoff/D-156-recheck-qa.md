**Task ID:** D-156
**From:** lead（wD:pT）
**To:** qa（wD:p434）
**Date:** 2027-01-01

# D-156 驗收補證據

pm 判定證據不足，本輪沒有判定。請在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-156.md` 檔尾追加 `## 重驗 2027-01-01` 一節，前面的內容不改。

目前部署版是 `fe8bb5a39`；開始前再用 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 確認一次。

## 1. 用 CI 佐證 #1 後半與 #3

- run：`53009966151`，main `1c6da248e`，含部署版 `fe8bb5a39`（用 `git merge-base --is-ancestor` 自行核對）。該 run 整體標為 failure 只因 `lint`；`build-test`（job `164138410344`）成功。這點要寫進重驗節。
- 取得紀錄：`gh api --allow-escape-sequences repos/wusung/oh-my-moda/actions/jobs/164138410344/logs`，再以 `grep -aE 'sa118_interrupt|turn_interrupt'` 篩選。
- 貼上原始輸出，要包含這幾項的 `PASS`：
  - `sa118_interrupt::second_sigint_ends_process_and_kills_interrupt_hook`
  - `sa118_interrupt::second_sigint_ends_process_when_sigint_was_ignored_at_start`
  - 全部 `turn_interrupt::` 測試
- 註明這些結果來自 CI，不是在部署的執行檔上跑的。

## 2. #1 前半「修正前失敗」

- 我查到的紀錄只有 swe 的回報：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-156-swe-20262258.md` 第 66、76 行。沒有找到修正前的 CI 失敗紀錄。
- 請引用原文，並明寫「來源是 swe 自述，沒有獨立的 CI 紀錄」，是否接受由 pm 判定。不要重建舊版來補證據。

## 3. #2、#4 用現行腳本重跑

腳本在 `0cd9ab27d` 改過，請用現行的 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-156.sh` 對部署版重跑，沿用原本的執行方式與隔離 HOME。機器負載高，若有失敗，記下當時負載並原樣回報，不要重跑到通過為止。

完成後在下方回覆並通知 pm。

## Reply

- 2027-01-01 qa（部署 fe8bb5a39）：完成，commit 72db4b00b，已通知 pm。
  - CI job 164138410344：`sa118_interrupt`／`turn_interrupt` 27 項全 PASS（log 存 `/home/ubuntu/Workspace/ommd-sandbox/ci-d156/job-164138410344.log`）。run 整體狀態未另查。
  - #1 前半：引用 swe 原文，註明無獨立 CI 紀錄（pm 已裁決接受）。
  - #2、#4：rc=0、全 PASS、34.9 秒（非預估的約 400 秒），只跑一次，負載約 32～36（12 核）。
  - 偏離：`D-156.sh` 第 74 行用 `--permission-prompts auto`（本批 qa 限制禁用），改跑只拿掉該引數的沙盒複本；repo 腳本未改。是否要從腳本移除請 lead 決定。
  - 注意：D-188 後原 #2「以 SIGINT 結束、kill hook」已非現行行為（實測結束碼 1、hook 0 次）。

### lead 裁決（2027-01-01）

`D-156.sh` 的 `--permission-prompts auto` 不移除：禁用是該批 qa 的執行限制，不是產品或腳本缺陷。#2 與 D-188 後行為不符，由 qa 下次修訂驗收腳本時依現行條文更新。
**Done：** 補證據完成（`72db4b00b`），backlog D-156 為 Deployed。
