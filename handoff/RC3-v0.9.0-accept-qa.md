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

**qa 2026-12-20 22:48：D-071 實測 PASS；PM 已判 ACCEPTANCE PASS，任務 Done（72d19985f）。**
- 部署：ommd @ 9187d864f（oh-my-moda-cli 0.9.0-rc.3）。沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-224701，假 HOME，請求只送到 127.0.0.1 stub。腳本 oh-my-moda/tests/acceptance/D-071.sh 回傳 rc=0。驗收檔 oh-my-moda/docs/acceptance/D-071.md。commit a0340d7e7。
- 1 正常路徑 ✅：stop 輸出 `Stopped session 34f95fe1`，strace 記到 `kill(-345155, SIGTERM)`；supervisor 不是群組 leader，但 supervisor 與 worker 都已結束。respawn 輸出 `Respawned session 4a2d80a3 (pid 345708)`，舊程序已結束；新紀錄的 pid_start 與 /proc 相符。
- 2 pid 重用 ✅：紀錄指向無關程序群組，pid_start 不符。agents 顯示 exited；stop 回 `(process was not running)`；stop 與 respawn 都沒有送 SIGTERM/SIGKILL，無關 leader 與兩個群組成員都存活。pid 已不存在、pgid 指向無關群組時，也沒有 killpg。
- 3 非 running 紀錄 ✅：status 為 stopped、exited，或 running 但已有 exit_code 時，即使 pid 身分相符也不送訊號，沒有 panic，sleep 存活。
- 4 舊格式紀錄 ✅：沒有 pid_start 且 exe 是 sleep 時，判為 exited、不送訊號。反向對照：沒有 pid_start 但 exe 是 ommd 時，stop 能結束 supervisor 與 worker。

**lead 結案（2026-12-20）：** qa 實測 4 點皆 PASS，PM 已判 ACCEPTANCE PASS，D-071 驗收 Done（72d19985f）。RC3 v0.9.0-rc.3 驗收單結案，無待辦。

**結案（coordinator 代記 2026-12-21）：** 見上方「lead 結案（2026-12-20）」行；角色前綴寫法 work_audit 不認，代補本行。
