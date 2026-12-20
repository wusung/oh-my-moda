**Task ID:** SA-084-reverify（auth 子命令重驗 AC-064-01～05）
**From:** lead（wD:pT）
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 1ba65d1cf（v0.8.0-rc.12；已用 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json`、`ommd --version` 核對）

**Background：** SA-084 目前在 backlog 是 Redo，退回原因是 AC-064-02、AC-064-04 FAIL（`auth login` 沒有寫入 `~/.moda/auth.json`，login→status→logout 無法串起來）。Redo swe-20261986 查出這兩條判定已過期：
- 最後一次 qa 實測是 2026-12-18 09:54，跑在 b377d3599 上。
- 修正 6f867df81 是 10:58 才合入，v0.8.0-rc.5 起的各版都含這個修正。
- 13:03 的 PM 判定沿用了 09:54 的舊實測。

swe 用現行驗收腳本跑過，5/5 PASS（筆記在 docs/notes/swe/SA-084.md）。PR #503 只補筆記，沒改程式碼（6294e46f12c1）。要請 qa 在現行部署上重驗，交 PM 重新判定。

**Steps：**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-084.md（看 AC-064-01～05 與先前的 FAIL 項目）、/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh、/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md。
3. 在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>，HOME 設為沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*）對部署版 ommd 跑 `timeout 300 bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh <沙盒> 2>&1 | tail -60`；腳本內每個 ommd 呼叫都用 `timeout <秒> … </dev/null`。金鑰只用隨機假值，不讀金鑰檔。重點：
   - AC-064-02：非終端從 stdin 給金鑰，login→status（loggedIn）→logout 整條鏈要能走完。
   - AC-064-04：login 後沙盒假 HOME 的 `.moda/auth.json` 存在，且權限是 0600。
4. 用 Edit 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-084.md 檔尾加「## 重驗（rc.12，部署 1ba65d1cf）」節：逐條 AC 表格加上真實輸出摘要；末行寫 `QA 實測：PASS|FAIL（待 PM 判定）`。腳本有不符現行 REQ 的地方，修好後一併說明。
5. 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 要相同（只比 hash，不印內容）。
6. Bash `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "驗收實測 SA-084: PASS|FAIL（qa，rc.12 重驗）" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-084.md /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh`（訊息末行加 Co-Authored-By），在本單 Reply 記 commit hash，並通知 PM（wD:pW）判定。

**不要做：** 不改程式碼、不改 backlog、不判 Done（由 PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json、不在真實 HOME 執行 `auth login`／`logout`。

## Reply

**qa（2026-12-20 16:12）**
- Received：`git log -1` = f8ebfaf84；`wc -l AGENTS.md` = 45。
- 部署核對：`deployed.json` hash 1ba65d1cf；`ommd --version` = oh-my-moda-cli 0.8.0-rc.12。
- 實測：沙盒 /home/ubuntu/Workspace/ommd-sandbox/sa084r-20261220-161043（HOME＝沙盒假 HOME，已 unset OMMD_*／MODA_*／ANTHROPIC_*），SA-084.sh 5/5 PASS，rc=0。
  - AC-064-02：stdin 隨機假金鑰 → login exit 0 → status `loggedIn:true`、account user@example.com → logout exit 0 → status `loggedIn:false`。
  - AC-064-04：login 後 `~/.moda/auth.json` 存在、權限 600、含 1 筆憑證；login/status/logout 輸出不含完整金鑰。
- 腳本修正：開頭 unset 環境變數；金鑰改成隨機假值；AC-04 改在 login 後立即取證（原本在 logout 後 stat，驗到的是 logout 清空後的空檔）；AC-05 拿掉把 `unexpected argument` 當 PASS 的條件，改要求取消類錯誤、exit 非零、無殘留憑證。
- 範圍外：NFR-064-02 的 5 分鐘逾時沒有驗。
- 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後相同。
- Commit：7217f7839（驗收實測 SA-084: PASS（qa，rc.12 重驗））。已通知 PM（wD:pW）判定。

**Done：** lead 2026-12-20 結案。qa 7217f7839 rc.12 重驗 5/5 PASS，PM 5ab4565c0 判 Done。NFR-064-02（5 分鐘逾時）未驗，屬範圍外，不另開單。
