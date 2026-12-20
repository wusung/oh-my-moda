**Task ID:** REGRESS-realhome（回歸真 HOME 例外清單補四項）
**From:** lead（wD:pT）
**To:** qa
**Background:** triage 裁決 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-cfb2fef21-triage.md（3f71215b0）：ddac64ee4 起 regress-acceptance.sh 每支腳本以空的假 HOME 執行，BOOT-3、D-005、D-040、SA-065 依設計需要真 HOME，所以在 cfb2fef21 回歸中 FAIL，不是程式回歸。不補例外的話，每輪回歸都會重報這四項。

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-cfb2fef21-triage.md 的 Reply 表格（四項各自需要的真 HOME 內容）。
3. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/.regress-realhome（格式：每行 `<TaskID> <原因>`），用 Edit 在檔尾加四行：
   - `BOOT-3 git-guard 是使用者層 ~/.ommd/settings.json 的 PreToolUse hook，假 HOME 沒有該 hook`
   - `D-005 讀 ~/.local/state/oh-my-moda/deployed.json 取部署 hash`
   - `D-040 gh 認證在 ~/.config/gh，假 HOME 下 gh 查不到 run`
   - `SA-065 以 REAL_HOME=$HOME 讀 ~/.local/state/oh-my-moda/deployed.json（SA-065.sh:13-16）`
4. 驗證：Bash `cd /home/ubuntu/Workspace/oh-my-moda && uv run --no-project python -I scripts/py/regress_home_guard.py --help 2>&1 | head -20`；再用該腳本的實際介面確認四個 TaskID 會被判為真 HOME（以 scripts/py/regress_home_guard.py 原始碼第 57 行起的讀取邏輯為準，貼輸出）。不要跑整套回歸。
5. Bash `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "qa: .regress-realhome 補 BOOT-3／D-005／D-040／SA-065（triage REGRESS-cfb2fef21）" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/.regress-realhome`（訊息末行加 Co-Authored-By）。只 commit 這一個檔。
6. 在本單 `## Reply` 記 commit hash 與步驟 4 的輸出。

**限制：** 不讀印金鑰檔；不改真實 ~/.ommd/settings.json、~/.claude.json；不改驗收腳本本身（另案）。BOOT-3 用真 HOME 重跑目前會因 rc.11 auto 模式缺陷（D-070，PR #509）判「無法判定」，不屬本單。

## Reply
