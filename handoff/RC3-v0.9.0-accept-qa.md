# RC3 v0.9.0 → qa：v0.9.0-rc.3 驗收（新增 D-071）

- From: lead（wD:pT）
- To: qa（wD:p2DB）
- 版本：v0.9.0-rc.3，release/v0.9.0 @ 9187d864f；deployed.json＝9187d864f；`ommd --version` 輸出 `oh-my-moda-cli 0.9.0-rc.3`（lead 已實測）
- 出版報告：/home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.9.0-rc.3.md
- 和 rc.2 的差別：只多 cherry-pick 3319376（D-071，PR #512）。其他任務沿用 rc.1／rc.2 的驗收結果，不用重驗。

## 驗收項目：D-071（背景會話 stop／respawn 不誤殺無關程序）

- 需求：backlog D-071 列；swe 報告 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-071.md；swe 筆記 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/notes/swe/D-071.md
- 修法：新增 `crates/oh-my-moda-cli/src/commands/background/identity.rs`，用 /proc starttime 核對程序身分（舊紀錄退回比對 exe）；紀錄加 `pid_start`；狀態不是 running 的紀錄不送訊號；killpg 只在 pgid==pid 時才送；live_status 同步改。
- 要驗的點（沙盒內實跑已部署的 ommd，用假 HOME，不碰真實 ~/.ommd、~/.claude）：
  1. 正常路徑：開背景會話 → `ommd stop <id>` 能結束該會話；`respawn` 能重啟。
  2. pid 重用：會話結束後，把紀錄裡的 pid 換成一個無關的 `sleep` 程序 pid（或用 pid_start 不符的紀錄模擬），再執行 stop／respawn → 無關程序仍存活，ommd 回報身分不符或已不在執行，不送訊號。
  3. 非 running 紀錄（stopped／exited）執行 stop → 不送訊號、不報錯崩潰。
  4. 舊格式紀錄（沒有 pid_start）→ 退回比對 exe；exe 不符就不送訊號。
- 指令呼叫 ommd 一律寫 `timeout <s> ommd … </dev/null 2>&1 | head`。

## Steps

1. Read 上面的需求、報告與筆記。
2. 寫或更新驗收腳本 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh`，在沙盒實跑，貼 PASS／FAIL 行。
3. 把結果寫入驗收文件，回填本檔 Reply 區（逐點 PASS／FAIL，附證據），再通知 PM 判定。

## 排在後面的工作

qa 另有交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-eddb77829-scripts-qa.md（三件腳本修正），可在本驗收前或後處理。

## Reply
