# D-267 試用：在部署版 29c0ae2bc 上核對 `ommd plugin init`／`validate` → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26
**Task:** 使用者要求持續試用。eb2c7b75e 之後合入 main 的產品功能只有測試隔離（D-286）與流程工具（SWE-hold），沒有可在產品層試用的項目；改選最近合入、沒有試跑過的 D-267（backlog 狀態 Deployed，PR #781 已合入）。
**性質：試用。** 只跑已部署的執行檔，不改任何程式碼、不 commit、不 push、不開 PR、不改 backlog、不通知 lead／platform。成果不進系統。
**部署版：** 29c0ae2bc（`ommd --version` 應顯示 `0.0.0-main.g29c0ae2bc`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-267-trial-swe-ommd`（分支 `D-267-trial-swe-ommd`，基準 48ee225e3，已建好，不需要修改）。
**沙盒：** `/home/ubuntu/Workspace/ommd-sandbox/d267-trial`（全部產物放這裡，不放 /tmp，不放 worktree 內）。沙盒的 `home/.gitconfig` 是測試用身分，不要改它，也不要讀取真實使用者的 gitconfig。

## 需求（D-267 的條文，PM 2026-12-24 裁決）
- (a) 名稱含路徑分隔、`..` 或等於 `.` 時 exit 1。
- (b) 目標已有 `.claude-plugin/` 時 exit 1；加 `--force` 才覆寫。只有 `SKILL.md` 時保留原檔。
- (c) 沒有 `--author` 時 `author` 取 git 的 `user.name` 與 `user.email`；有 `--author` 時只取代名稱；沒有名稱就省略整個 `author`。
- 清單放在 `.claude-plugin/plugin.json`，`author` 是物件而不是字串。
- `validate` 對建立的外掛 exit 0；清單損壞時 exit 1（D-264）。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行，貼真實輸出；不是寫在回覆裡就算執行。
- 不跑 cargo、不 build、不 git stash／fetch／push、不改 worktree 內任何檔案。
- 執行 ommd 的每一條指令都要：`timeout 60 <指令> </dev/null 2>&1 | head -200`，並在 sandbox 目錄內執行。
- 所有指令用完整絕對路徑。不要用 Read tool 開 usage.md。
- 每一步的 exit code 用 `; echo "exit=$?"` 接在後面貼出。

## 步驟 1：確認執行檔版本，貼原始輸出
Bash：`timeout 20 ommd --version </dev/null 2>&1 | head -1`
應看到 `0.0.0-main.g29c0ae2bc`。不是的話停下來在 Reply 寫明實際版本。

## 步驟 2：建立外掛（有 --author，沒有 --directory 以外的旗標）
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && mkdir -p a && HOME=/home/ubuntu/Workspace/ommd-sandbox/d267-trial/home timeout 60 ommd plugin init demo --directory /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a --description "trial" --author "Tester" </dev/null 2>&1 | head -200; echo "exit=$?"`
然後 Bash：`find /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a/demo -type f | sort`，貼原始輸出。
預期：exit 0；檔案在 `a/demo/.claude-plugin/plugin.json` 與 `a/demo/SKILL.md`，根目錄沒有 `plugin.json`。

## 步驟 3：檢查清單內容，貼原始輸出
Bash：`cat /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a/demo/.claude-plugin/plugin.json`
預期：`author` 是物件，`name` 是 `Tester`，email 取自沙盒的 gitconfig（`trial@example.invalid`）。`author` 若是字串就是缺陷。

## 步驟 4：validate 新建的外掛，貼原始輸出
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && timeout 60 ommd plugin validate /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a/demo </dev/null 2>&1 | head -200; echo "exit=$?"`
預期：exit 0。

## 步驟 5：重複執行不加 --force（應拒絕，且保留 SKILL.md）
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && echo MARK-USER-EDIT > a/demo/SKILL.md && HOME=/home/ubuntu/Workspace/ommd-sandbox/d267-trial/home timeout 60 ommd plugin init demo --directory /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a --author "Tester" </dev/null 2>&1 | head -200; echo "exit=$?"; cat /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a/demo/SKILL.md`
預期：`exit=1`，`SKILL.md` 仍是 `MARK-USER-EDIT`。貼原始輸出。

## 步驟 6：加 --force 才覆寫（貼原始輸出）
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d267-trial/home timeout 60 ommd plugin init demo --directory /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a --author "Tester" --force </dev/null 2>&1 | head -200; echo "exit=$?"; head -3 /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a/demo/SKILL.md`
預期：exit 0，`SKILL.md` 不再是 `MARK-USER-EDIT`。

## 步驟 7：名稱含 `..` 或路徑分隔（應 exit 1，且不寫入）
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && for n in "../up" "a/b" "."; do HOME=/home/ubuntu/Workspace/ommd-sandbox/d267-trial/home timeout 60 ommd plugin init "$n" --directory /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a </dev/null 2>&1 | head -3; echo "name=[$n] exit=$?"; done; ls /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a`
注意：`echo exit` 取的是 `head` 的結束碼，若結果與預期不符，改用 `set -o pipefail` 重跑並貼出。貼原始輸出。
預期：三個 exit 都不是 0；`a/` 下只有 `demo`，沒有 `up`、`b`。

## 步驟 8：沒有 --author 時取 git 身分（貼原始輸出）
Bash：`mkdir -p /home/ubuntu/Workspace/ommd-sandbox/d267-trial/b && cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d267-trial/home timeout 60 ommd plugin init noauthor --directory /home/ubuntu/Workspace/ommd-sandbox/d267-trial/b </dev/null 2>&1 | head -200; echo "exit=$?"; cat /home/ubuntu/Workspace/ommd-sandbox/d267-trial/b/noauthor/.claude-plugin/plugin.json`
預期：exit 0，`author.name` 是 `trial-user`，email 是 `trial@example.invalid`。

## 步驟 9：清單損壞時 validate 應失敗（D-264）（貼原始輸出）
Bash：`cp -r /home/ubuntu/Workspace/ommd-sandbox/d267-trial/a/demo /home/ubuntu/Workspace/ommd-sandbox/d267-trial/broken && echo "{not json" > /home/ubuntu/Workspace/ommd-sandbox/d267-trial/broken/.claude-plugin/plugin.json && cd /home/ubuntu/Workspace/ommd-sandbox/d267-trial && timeout 60 ommd plugin validate /home/ubuntu/Workspace/ommd-sandbox/d267-trial/broken </dev/null 2>&1 | head -200; echo "exit=$?"`
預期：exit 非 0。注意同步檢查上面的 `exit=`，若與預期不符，用 `set -o pipefail` 重跑。

## 步驟 10：確認 worktree 乾淨，貼原始輸出
Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-267-trial-swe-ommd status --short`
必須沒有輸出。

## 步驟 11：寫入 Reply
用 Edit tool 把本檔最後一行 `REPLY-PENDING` 換成下列內容（每項照實填）：
- 步驟 1 的版本原始輸出
- 每一步的 exit code 與結果（符合預期、不符合預期，逐步列）
- 不符合預期的項目：指令原文與完整輸出，不要改寫
- 沙盒產物路徑：`/home/ubuntu/Workspace/ommd-sandbox/d267-trial`
- worktree 狀態（步驟 10 原始輸出）
- 結論一句：D-267 在 29c0ae2bc 上通過／未通過
- 「未跑 cargo test、未改程式碼、成果不進系統」

## Reply
步驟 1 版本原始輸出：`0.0.0-main.g29c0ae2bc (oh my jet)`，exit=0（符合預期）。

各步驟 exit code 與結果：
- 步驟 1：exit=0，版本為 `0.0.0-main.g29c0ae2bc`（符合預期）
- 步驟 2：exit=0，建立外掛成功，檔案在 `a/demo/.claude-plugin/plugin.json` 與 `a/demo/SKILL.md`，根目錄無 `plugin.json`（符合預期）
- 步驟 3：exit=0，`author` 為物件，`name` 為 `Tester`，email `trial@example.invalid`（符合預期）
- 步驟 4：exit=0，validate 通過（符合預期）
- 步驟 5：exit=1（以 `set -o pipefail` 重跑取得 ommd 真實碼），拒絕重複建立，`SKILL.md` 仍為 `MARK-USER-EDIT`（符合預期）
- 步驟 6：exit=0，`--force` 覆寫成功，`SKILL.md` 不再是 `MARK-USER-EDIT`（符合預期）
- 步驟 7：`../up`、`a/b`、`.` 三個 exit 都是 1，`a/` 下只有 `demo`，沒有 `up`、`b`（符合預期）
- 步驟 8：exit=0，`author.name` 為 `trial-user`，email `trial@example.invalid`（符合預期）
- 步驟 9：exit=1，清單損壞時 validate 失敗（符合預期）
- 步驟 10：worktree 乾淨，`git status --short` 無輸出，exit=0（符合預期）

不符合預期的項目：無。

沙盒產物路徑：/home/ubuntu/Workspace/ommd-sandbox/d267-trial

worktree 狀態（步驟 10 原始輸出）：（無輸出，乾淨）

結論：D-267 在 29c0ae2bc 上通過。

未跑 cargo test、未改程式碼、成果不進系統。
