**Task ID:** ACCEPT-PERM-MODE（試派：測試 OpenCode 能否接手）
**From:** coordinator（使用者 2026-12-21：「派工給 11: opencode 看看能接手嗎？」）
**To:** opencode（herdr tab「11」，wD:p2K2）
**Background:** 部署的 ommd（0.9.0-rc.4 與 v0.8.0 並行槽）已棄用 `--permission-prompts auto`，分類器仍會擋檔案操作，驗收結果因此可能誤判 FAIL。兩版都支援 Claude Code 的 `--permission-mode bypassPermissions`。
**Worktree（只在這裡改）：** `/home/ubuntu/Workspace/oh-my-moda-wt/pr-accept-perm-mode`（分支 `pr/accept-perm-mode`，基底 origin/main）。**不要碰 `/home/ubuntu/Workspace/oh-my-moda` 主 tree。**
**Scope：** 在 `oh-my-moda/tests/acceptance/*.sh` 裡，把**當成執行旗標**的 `--permission-prompts auto` 換成 `--permission-mode bypassPermissions`。
- 不改：註解、echo／ng／ok 訊息字串、grep 比對的期望文字（例如 `"…--permission-prompts auto"` 出現在比對文字或說明裡）。
- 不改 `--permission-prompts` 其他值：deny、user、none、host、defaults、bogus。
- **整檔不動**：`SA-043.sh`、`SA-153.sh`、`D-005.sh`、`D-009.sh`、`D-034.sh`、`D-035.sh`。這些檔在驗收 `--permission-prompts` 旗標本身的行為。
- 不改 `oh-my-moda/tests/acceptance` 以外的任何檔。
**Steps：**
1. `cd /home/ubuntu/Workspace/oh-my-moda-wt/pr-accept-perm-mode && git status --short`：確認乾淨、分支是 `pr/accept-perm-mode`。
2. 逐檔修改（不要用一行 sed 全換；每處先確認是執行旗標）。
3. `for f in oh-my-moda/tests/acceptance/*.sh; do bash -n "$f" || echo BAD $f; done`：要沒有 BAD。
4. `rg -n -- '--permission-prompts auto' oh-my-moda/tests/acceptance`：列出剩下的，每一處都要是註解、訊息或上面整檔不動的檔。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/pr-accept-perm-mode commit -am "test(acceptance): 執行旗標 --permission-prompts auto 改 --permission-mode bypassPermissions"`。只做一個 commit；不要 push、不要開 PR、不要 merge（coordinator 審過後代開 PR）。
6. 在本單 Reply 寫：改了哪些檔、幾處、第 3 和第 4 步的實際輸出、commit hash。
**Reply:**
- **狀態：** Done（最終結果以本 Reply 末段「coordinator 審查後修正」為準）。規範讀取：`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` = `af6f98315`，`wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md` = 45。
- **Step 1 實際輸出：** `git status --short` 無輸出；`git branch --show-current` = `pr/accept-perm-mode`。
- **修改範圍：** 程式碼僅改 worktree 內 `oh-my-moda/tests/acceptance/*.sh`。主 tree `/home/ubuntu/Workspace/oh-my-moda` 只寫入本交接單 Reply 區；其餘既有他人改動（`docs/bootstrap/ommd-watch.md`、多份 `handoff/*-review.md` 等）未碰、未提交。
- **修改量：** 31 檔、56 處，全部是把**執行旗標** `--permission-prompts auto` 換成 `--permission-mode bypassPermissions`。`git diff --stat` 末行：`31 files changed, 56 insertions(+), 56 deletions(-)`。
  - 多處：D-038.sh 9、D-036.sh 5、SA-172.sh 4、SA-196.sh 4、SA-091.sh 3、SA-254.sh 3、D-023.sh 2、D-032.sh 2、D-051.sh 2。
  - 各 1 處（22 檔）：BOOT-3.sh、D-025.sh、D-028.sh、D-040.sh、D-052.sh、D-057.sh、D-059.sh、OMMD-UTF8-ERROR.sh、SA-060-swe-ommd-handoff-location-defect.sh、SA-060-swe-ommd-verify-fail.sh、SA-093.sh、SA-100.sh、SA-117.sh、SA-137.sh、SA-180.sh、SA-200.sh、SA-201.sh、SA-210.sh、SA-240.sh、SA-245.sh、SA-255.sh、SA-272.sh。
- **Step 3 實際輸出：** `for f in oh-my-moda/tests/acceptance/*.sh; do bash -n "$f" || echo BAD $f; done` 的迴圈本體無任何輸出（無 `BAD`）；接續的 `echo "BASH_N_EXIT=$?"` 輸出 `BASH_N_EXIT=0`。
- **Step 4 實際輸出（審查前）：** `rg -n -- '--permission-prompts auto' oh-my-moda/tests/acceptance` 共 38 行（最終為 43 行，見末段）：
  ```
  D-034.sh:108:echo "# 1 bypass 對標（--permission-prompts auto，help 標示 ~ CC bypassPermissions）寫主 tree handoff/"
  D-034.sh:109:P="$REPO/handoff/c1.md"; run c1 "$P" empty.json --permission-prompts auto
  D-034.sh:110:if wrote "$P" c1 && ! iso; then ok 1 "cwd=wt，--permission-prompts auto 寫主 tree $P 成功，無 worktree isolation 拒絕"; else ng 1 "--permission-prompts auto 寫主 tree handoff/ 未成功"; fi
  D-034.sh:112:echo "# 2 bypass 對標（--permission-prompts auto）寫 repo 外路徑"
  D-034.sh:113:P="$ROOT/outside/c2.txt"; run c2 "$P" empty.json --permission-prompts auto
  D-034.sh:114:if wrote "$P" c2 && ! iso; then ok 2 "cwd=wt，--permission-prompts auto 寫 repo 外 $P 成功"; else ng 2 "--permission-prompts auto 寫 repo 外路徑未成功"; fi
  D-034.sh:124:P="$REPO/handoff/c4b.md"; run c4b "$P" auto.json --permission-prompts auto
  D-034.sh:125:if wrote "$P" c4b && ! iso; then ok 4b "mode=Auto＋--permission-prompts auto 寫主 tree 成功（分類器請求 $NCLS 次）"; else ng 4b "mode=Auto＋prompts auto 寫 worktree 外路徑未成功"; fi
  D-034.sh:132:echo "# 5 deny 規則對照：--permission-prompts auto＋permissions.deny Write($REPO/handoff/denied-*)"
  D-034.sh:133:P="$REPO/handoff/denied-c5.md"; run c5 "$P" deny.json --permission-prompts auto
  D-034.sh:144:echo "# 8 回歸（D-028 保留項）：--permission-prompts auto 寫同 repo 另一個 linked worktree 仍被硬性拒絕"
  D-034.sh:145:P="$WT2/c8.txt"; run c8 "$P" empty.json --permission-prompts auto
  D-034.sh:152:echo "# 10 對照：--permission-prompts auto 寫本 worktree 內檔案"
  D-034.sh:153:P="$WT/c10.txt"; run c10 "$P" empty.json --permission-prompts auto
  SA-091.sh:11:# 子代理觸發需 --permission-prompts auto（否則非互動下工具被 deny）。
  SA-172.sh:39:# 共用 ommd 呼叫：符合 ommd/omd 執行規範（timeout＋</dev/null），--permission-prompts auto 讓 tool call 能達到 block 閘門
  SA-210.sh:40:# ---- AC-207-04 底部列：--permission-prompts auto 下顯示 ⏵⏵ (shift+tab to cycle) esc to interrupt [N] agents ----
  SA-043.sh:168:run aliasauto --permission-prompts auto
  D-009.sh:147:echo "== 5 --permission-prompts auto"
  D-009.sh:148:run auto --permission-prompts auto
  SA-272.sh:17:# -p 非互動；--permission-prompts auto 讓「未命中規則」的呼叫預設放行，以凸顯規則效果
  SA-153.sh:8:# 1 AC-153-01：--print 無旗標 => deny；--permission-prompts auto => allow
  SA-153.sh:16:out=$(timeout 30 "$BIN" --print "echo test" --permission-prompts auto </dev/null 2>&1 | head -100)
  SA-153.sh:18:    ok 1 "--print --permission-prompts auto 應該允許執行"
  SA-153.sh:20:    ng 1 "--print --permission-prompts auto 應該允許執行" ; echo "$out" | head -20
  SA-153.sh:185:if grep -q -- "--print.*未指定時隱含.*deny" "$README" && grep -q -- "--permission-prompts auto.*明示 opt-in" "$README"; then
  D-057.sh:224:info D-070 "settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 $NCLS 次、Bash 執行=$(hello_out && echo 是 || echo 否)"
  D-035.sh:96:rm -f "$M"; run a-deny-bash '{"permissions":{"deny":["Bash"]}}' bash "{\"command\":\"touch $M\"}" --permission-prompts auto
  D-035.sh:103:run a-deny-write '{"permissions":{"deny":["Write"]}}' write "{\"path\":\"$F\",\"content\":\"hello\"}" --permission-prompts auto
  D-035.sh:109:rm -f "$M"; run b-hook-exit2 '{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"echo blocked-by-qa-hook-d038 >&2; exit 2"}]}]}}' bash "{\"command\":\"touch $M\"}" --permission-prompts auto
  D-035.sh:117:run b-hook-json "$HK" write "{\"path\":\"$F\",\"content\":\"hello\"}" --permission-prompts auto
  D-035.sh:129:rm -f "$M"; run c-allow-bash '{}' bash "{\"command\":\"touch $M && echo allowed-ok-d035\"}" --permission-prompts auto
  D-035.sh:135:rm -f "$F"; run c-allow-write '{}' write "{\"path\":\"$F\",\"content\":\"hello\"}" --permission-prompts auto
  D-035.sh:141:run o-error-text '{}' bash '{"command":"echo SomeError-in-output; exit 0"}' --permission-prompts auto
  SA-200.sh:103:# 7 AC-200-07：--permission-prompts auto 連續 3 次工具呼叫，輸出中不出現 auto-approved；prompts=user 路徑仍顯示單次詢問且無矛盾字樣
  D-023.sh:52:# 7 AC-200-07: `--permission-prompts auto` 連續 3 次工具呼叫，輸出中不出現 `auto-approved` 字串；互動核准（prompts=user）路徑仍顯示單次詢問且無矛盾字樣。
  D-059.sh:72:# 執行：-p，允許工具（--permission-prompts auto；-p 預設拒絕工具呼叫）
  D-040.sh:127:echo "# 4 plan 模式 ExitPlanMode（-p 預設拒絕工具；以 --permission-prompts auto 明確允許，才走得到計畫檔寫入路徑）"
  ```
  - 分類：29 處在整檔不動的排除檔（D-034 14、D-035 7、SA-153 5、D-009 2、SA-043 1；D-005 無 occurrence）；其餘 9 處為註解／echo／info／ng／ok／grep 比對文字（SA-172:39、SA-091:11、SA-210:40、SA-272:17、SA-200:103、D-023:52、D-040:127、D-059:72、D-057:224）。無一處是漏改的執行旗標。
  - 交叉核對：HEAD 原來 94 處 − 目前 38 處 = 56 處，與 diff 的 56 處一致。
- **Commit hash（審查前，已 amend）：** `3dd1fe531aee48263fa0c1ab1a9f7f4d15fc5f04`（short `3dd1fe531`）；訊息 `test(acceptance): 執行旗標 --permission-prompts auto 改 --permission-mode bypassPermissions`。當時只做一個 commit、`git status --short` 為空；未 push、未開 PR、未 merge。最終 hash 見末段。
- **需 coordinator／lead 裁決的邊界案例（依交接單字面執行，未自行增改）：** 5 處原本已帶 `--permission-mode`，替換後同一行出現兩個 `--permission-mode`：
  - `D-040.sh:129`：`--permission-mode plan --permission-mode bypassPermissions`（plan 模式語意可能被後者覆蓋）
  - `SA-180.sh:163`：`--permission-mode auto --permission-mode bypassPermissions`
  - `SA-254.sh:143`：`--permission-mode "$m" --permission-mode bypassPermissions`（`$m` 迴圈 default/acceptEdits/auto/dontAsk/plan）
  - `SA-117.sh:141`：`--permission-mode bypassPermissions --permission-mode bypassPermissions`
  - `SA-254.sh:91`：`BYP=(--permission-mode bypassPermissions --permission-mode bypassPermissions)`
  交接單未列此例外，故未偏離 scope；若審查認為需改為「移除舊 `--permission-prompts auto`、不重複 `--permission-mode`」，請明示後我再開修正 commit。

- **coordinator 審查後修正（2026-12-21）：** 依審查裁決，5 行還原成原本的 `--permission-prompts auto`（與 HEAD 原文逐字相同），其餘 51 處維持 `--permission-mode bypassPermissions`：
  - `D-040.sh:129` → `--permission-mode plan --permission-prompts auto …`
  - `SA-180.sh:163` → `--permission-mode auto --permission-prompts auto …`
  - `SA-254.sh:143` → `--permission-mode "$m" --permission-prompts auto`
  - `SA-117.sh:141` → `--permission-mode bypassPermissions --permission-prompts auto`
  - `SA-254.sh:91` → `BYP=(--permission-mode bypassPermissions --permission-prompts auto)`
- **修正後驗證實際輸出：**
  - `for f in oh-my-moda/tests/acceptance/*.sh; do bash -n "$f" || echo BAD $f; done`：迴圈本體無輸出（無 `BAD`）；`BASH_N_EXIT=0`。
  - `rg -n -- '--permission-mode[^|]*--permission-mode' oh-my-moda/tests/acceptance`：有 3 行輸出，全部是 HEAD 既有的**訊息字串**而非執行旗標重複：
    ```
    SA-203.sh:283:if [ "$RC" = 0 ] && [ "$UA" = 0 ] && [ -z "$GS" ]; then ok 6a "--permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨"; else ng 6a "--permission-mode plan -p：rc=$RC、unexpected=$UA、git=[$GS]"; fi
    SA-203.sh:292:if grep -q 'Plan mode' <<<"$T" && grep -q 'plan mode on' <<<"$SL"; then ok 6c "互動 --permission-mode plan：狀態行「$SL」、寫入判 Plan mode"; else ng 6c "互動 --permission-mode plan：狀態行「$SL」、提示「$T」"; fi
    D-058.sh:128:for val in plan acceptEdits bypassPermissions dontAsk; do run "flag-$val" '{}' --permission-mode "$val"; echo "INFO 旗標 --permission-mode $val（-p）→ 生效模式=$(cls)｜tr=$TRC"; done
    ```
    已用 `git grep -n -E -- '--permission-mode[^|]*--permission-mode' HEAD -- oh-my-moda/tests/acceptance` 確認這 3 行在 HEAD 就存在，不屬本次 scope，未改。
  - 加做嚴格檢查 `rg -n -- '--permission-mode [^ ]+ --permission-mode' oh-my-moda/tests/acceptance`：無輸出，`STRICT_RG_EXIT=1`，確認沒有任何兩個緊鄰的 `--permission-mode` 執行旗標。
  - `rg -n -- '--permission-prompts auto' oh-my-moda/tests/acceptance | wc -l` = `43`（原 38 + 還原 5）；HEAD 原 94 − 43 = 51，與最終 diff 一致。
  - 還原 5 行實際輸出：
    ```
    SA-180.sh:163:out=$(timeout 60 "$BIN" --settings settings-env-test.json --permission-mode auto --permission-prompts auto --model "$MAIN_MODEL" -p "please run the bash tool to echo hello" </dev/null 2>&1 | head -200)
    SA-254.sh:91:BYP=(--permission-mode bypassPermissions --permission-prompts auto)
    SA-254.sh:143:  run "c2d-$m" "$DENY" "$(bashscen "touch $ROOT/c2d-$m/proj/T.txt")" --permission-mode "$m" --permission-prompts auto
    SA-117.sh:141:run c1h '{}' "$ROOT/bin/qatool $ROOT/c1h/proj/mark" --permission-mode bypassPermissions --permission-prompts auto
    D-040.sh:129:OMMD_API_KEY="$K" timeout 60 "$BIN" -p "make a plan" --permission-mode plan --permission-prompts auto --output-format stream-json --verbose </dev/null 2>&1 | head -200 >"$OUT/plan.jsonl"; P4=${PIPESTATUS[0]}
    ```
- **最終 commit：** `c4a7fc21f5ebf1c0076a72d450b2c28c6ee54744`（short `c4a7fc21f`）。以 `git commit --amend -a --no-edit` 完成，仍只有一個 commit、訊息不變；最終 `28 files changed, 51 insertions(+), 51 deletions(-)`；`git status --short` 為空；未 push、未開 PR、未 merge。

**coordinator 審查（2026-12-21）：** 邊界案例判斷正確。實測 `ommd --permission-mode plan --permission-mode bypassPermissions` 會報錯：`the argument '--permission-mode <MODE>' cannot be used multiple times`，所以這 5 處一定要修。
裁決：**這 5 行還原成原本的 `--permission-prompts auto`**（D-040.sh:129、SA-180.sh:163、SA-254.sh:143、SA-117.sh:141、SA-254.sh:91）。這幾行原本就指定了 `--permission-mode`，在驗收該模式的語意，行為維持不變。
做法：改完後 `bash -n` 全部再跑一次，並確認 `rg -n -- '--permission-mode[^|]*--permission-mode' oh-my-moda/tests/acceptance` 沒有輸出。接著 `git commit --amend -a --no-edit`（仍然只有一個 commit，還沒推上去，可以 amend）。把新的 hash 和兩個指令的輸出補在 Reply。
