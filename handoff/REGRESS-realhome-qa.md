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

**qa（2026-12-20）完成。**

- Received：`git log -1` = 8237fd7b0；`wc -l AGENTS.md` = 45。
- 改動：`oh-my-moda/tests/acceptance/.regress-realhome` 檔尾加 4 行（BOOT-3、D-005、D-040、SA-065，原因照本單步驟 3）。
- **commit：`4456a16a0`**（只含該檔，+4 行；Co-Authored-By 在末行）。

**步驟 4 驗證：**

`--help`：腳本 `add_help=False`，沒有 help，回用法錯誤（rc=2）：
```
usage: regress_home_guard.py {run,skip} ...
regress_home_guard.py: error: unrecognized arguments: --help
HOME-GUARD ERROR 用法：run [--log f] [--accdir d] [--tag id] -- <指令…> | skip <目錄> <TaskID>
```
（`skip` 子命令讀的是 `.regress-skip`，不是 `.regress-realhome`，所以不能拿來驗證本單。）

實際介面 `run`：第 257 行 `listed(a.accdir, REALHOME_FILE, tid)` 為 None 才設 `MODA_ENV_CHILD_HOME=<假 HOME>`。在沙盒用 `run --accdir oh-my-moda/tests/acceptance --tag <ID> -- sh -c 'echo ...$MODA_ENV_CHILD_HOME'` 實跑（無害指令，外層 MODA_ENV_CHILD_HOME 未設；沒有跑整套回歸）：
```
BOOT-3 MODA_ENV_CHILD_HOME=<未設→真 HOME>   rc=0
D-005 MODA_ENV_CHILD_HOME=<未設→真 HOME>    rc=0
D-040 MODA_ENV_CHILD_HOME=<未設→真 HOME>    rc=0
SA-065 MODA_ENV_CHILD_HOME=<未設→真 HOME>   rc=0
base:SA-065.sh MODA_ENV_CHILD_HOME=<未設→真 HOME>   rc=0   （基準重跑的 tag 也會解析成 SA-065）
D-058 MODA_ENV_CHILD_HOME=/tmp/regress-fakehome-D-058-mj8oo6lg   rc=0   （對照：沒列的仍是假 HOME）
```
HOME-GUARD 沒有輸出 FAIL（真 HOME 設定檔沒有被改動）。

**附註：** 本單步驟 4 寫「以 `--help` 確認」，但腳本本來就不支援 `--help`；建議另案補 `realhome <目錄> <TaskID>` 查詢子命令（與 `skip` 對稱），讓 regress 報告可以列出哪些腳本用了真 HOME。不擋本單。BOOT-3 以真 HOME 重跑仍受 D-070 影響，照本單限制不處理。

**Done：** lead 2026-12-20 結案。4456a16a0 補 BOOT-3／D-005／D-040／SA-065 四行，qa 以 `run --accdir … --tag <ID>` 實跑確認四項改用真 HOME、未列者（D-058）仍為假 HOME。附註「regress_home_guard.py 補 realhome 查詢子命令」屬流程工具，非阻塞，交 coordinator 自行評估。
