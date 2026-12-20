**Task ID:** D-067-readscope-scripts
**From:** lead（wD:pT，轉 PM c752c9bdf 的請求）
**To:** coordinator
**日期：** 2026-12-20

## 背景
PM 登錄 D-067（High，v0.9.0）：`default`／`acceptEdits` 模式對 ReadOnly（read／glob／grep）不限路徑直接放行（`oh-my-moda/crates/oh-my-moda-config/src/permission.rs:396`、`:402`）；CC 對 cwd＋`--add-dir`＋`additionalDirectories` 範圍外的讀取要核准。修好後，在 default／acceptEdits 下讀 cwd 外檔案的呼叫會變成提示（`-p` 下等同拒絕）。同批 D-066：acceptEdits 的 write／edit 也限範圍內。依據：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-307-sa-cc-acceptedits-outside-cwd.md。
`auto` 維持 cwd 外唯讀放行（REQ-289 OQ-5）；`bypassPermissions` 不受影響。

## 請求（派 D-067 前完成）
1. 盤點流程與驗收腳本中，以 `default`／`acceptEdits`（或未指定模式）執行 ommd、且會讓模型讀寫 cwd 外檔案的呼叫：至少 /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-ensure.sh、/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh、/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/*.sh、qa 常設程序與 swe-ommd 交接單範本（例：swe-ommd 在 worktree 讀主 tree 的 /home/ubuntu/Workspace/oh-my-moda/handoff/*.md、AGENTS.md、skill reference）。
2. 列出需補 `--add-dir <路徑>`（或 settings `additionalDirectories`）的位置與建議值，寫在本單 Reply；不需要等 D-067 部署才寫清單。
3. 實際改腳本的時點：D-067 rc 部署前一個 rc 先加 `--add-dir`（現行版本已接受此旗標時可提前加，無副作用；請 coordinator 以部署版 `timeout 60 ommd --help </dev/null 2>&1 | head -200` 確認 `--add-dir` 存在）。
相關：/home/ubuntu/Workspace/oh-my-moda/handoff/PERMISSION-PROMPTS-alias-coordinator.md（同一批腳本，SA-307 部署後改 `--permission-mode bypassPermissions`；若腳本改用 bypassPermissions，D-067 對其無影響，可在 Reply 註明）。

## Reply

### 判定前提（已查證）
- `--permission-prompts auto` 與 mode 正交：matrix 產生的 Prompt 由 prompts=auto 直接核准（`oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs:641` `PermissionPrompts::Auto => return Ok(true)`）。D-067 把 cwd 外 ReadOnly 由 Allow 改成 Prompt，**帶 `--permission-prompts auto` 的呼叫不受影響**（前提：SA-043 改寫 `--permission-prompts` 時 `auto` 別名仍保留到 PERMISSION-PROMPTS-alias 換成 bypassPermissions）。
- 真實 HOME 的 `~/.ommd/settings.json`、`~/.claude/settings.json` 皆 `permissions.defaultMode="auto"`（rc.11 起生效）：以真實 HOME 跑的呼叫是 auto 模式，D-067 不影響 cwd 外唯讀。
- 回歸 `scripts/regress-acceptance.sh:24-25` 經 `regress_home_guard.py` 一律以**空的假 HOME** 執行（`.regress-realhome` 例外）→ 未帶旗標的驗收呼叫在回歸中是 default（Manual）＋`-p` 隱含 deny → D-067 後 cwd 外 read／glob／grep 直接被拒。受影響的主要是這一類。
- `additionalDirectories` 現行只從 user／managed／custom（`OMMD_SETTINGS_FILE`）層讀，**project 層不匯入**（`oh-my-moda/crates/oh-my-moda-config/src/block.rs:141-160`，FR-172-05／OQ-2）；腳本若改走 settings，須用 `OMMD_SETTINGS_FILE` 或假 HOME 的 user 層，不能放 repo `.claude/settings.json`。

### 盤點（rg：scripts/*.sh、scripts/py/*.py、oh-my-moda/tests/acceptance/*.sh、handoff 程序／範本）

| 位置（檔案:行） | cwd | 模式 | 需讀寫的 cwd 外路徑 | 建議 `--add-dir` 值 | 是否改 bypassPermissions 後免處理 |
|---|---|---|---|---|---|
| scripts/swe-ommd-start.sh:42 | `<wt>/oh-my-moda`（`$cwd`） | `--permission-prompts $PERM`（user｜auto，派工者決定；現行 auto）；HOME 真實（defaultMode auto） | 讀寫主 tree `/home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-swe-ommd.md`（Reply）；讀 `<wt>/AGENTS.md`、`<wt>/.claude/skills/oh-my-moda-workflow/`（worktree 根在 cwd 外一層）；偶讀 `~/.cargo/registry/src` | `--add-dir /home/ubuntu/Workspace/oh-my-moda/handoff --add-dir <wt 根>`（`${cwd%/oh-my-moda}`） | auto 時是（現已不受影響）；**PERM=user 時仍受影響**（每次讀主 tree 都跳核准，無人值守卡住）→ 加 `--add-dir` 或停用 user |
| scripts/swe-ommd-ensure.sh:49 | `$C`（`.swe-ommd-session` cwd＝`<wt>/oh-my-moda`） | `--permission-prompts $M`（session 檔 perm，現為 auto） | 同上 | 同上（`${C%/oh-my-moda}`） | 同上 |
| scripts/swe-ommd-reload.sh:43 | `$C`（同上） | `--permission-prompts $M` | 同上 | 同上 | 同上 |
| SA-145 手動繞過啟動（docs/bootstrap/ommd-watch.md 2026-12-20 14:41:58；`--settings ~/.local/state/oh-my-moda/swe-ommd-trial-settings.json`＝bypassPermissions） | `<wt>/oh-my-moda` | bypassPermissions | 同上 | 不需要 | 是 |
| oh-my-moda/tests/acceptance/SA-202.sh:110 | 沙盒 `$SB` | 未指定（`-p`→deny；回歸假 HOME→Manual） | `/etc/passwd`（read，誘發 no-progress） | 不建議 add-dir `/etc`；改 prompt 讀 `$SB` 內檔案 | 是（若加 `--permission-mode bypassPermissions`）；否則 D-067 後 AC-202-06 可能 FAIL（read 被拒，no-progress 未必觸發） |
| oh-my-moda/tests/acceptance/SA-204.sh:165 | `$SB` | 未指定（同上） | `/etc/passwd`（read） | 同上，改讀 `$SB` 內檔 | 判定寬鬆（只查非空／無 panic），低風險；仍建議改沙盒內檔 |
| oh-my-moda/tests/acceptance/SA-216.sh:45 | `$SB` | 未指定（同上） | `/etc/hostname`（read） | 改讀 `$SB` 內檔 | 拒絕仍會產生 stream_event，低風險；建議改沙盒內檔 |
| oh-my-moda/tests/acceptance/SA-153.sh:128 | `$SB`（`OMD_SETTINGS_FILE` deny `Bash(git *)`） | 未指定（`--print`→deny） | `/tmp`（模型可能用 Glob／LS 而非 Bash） | 改 `ls $SB` 或 `--add-dir /tmp` | 否（本案測 deny 規則，不可改 bypass）；D-067 後若模型走 Glob，輸出含「denied」→ AC-7 第 3 項誤判 FAIL，中風險 |
| oh-my-moda/tests/acceptance/SA-172.sh:42,128,151,171 | 沙盒 | `--permission-prompts auto` | `$OUTSIDE_FILE`、`$P2/secret.txt`（刻意 cwd 外，測 blockReads） | 不需要（不可加，會破壞測試意圖） | 是（已 auto） |
| oh-my-moda/tests/acceptance/D-038.sh:101,113 | `$ROOT/proj` | `--permission-prompts auto`（stub） | `$ROOT/proj/...`（cwd 內） | 不需要 | 不受影響 |
| oh-my-moda/tests/acceptance/D-034.sh:108-152 | `$WT` | `--permission-prompts auto`／case 7 未指定 | 寫主 tree `handoff/`、repo 外（寫入，屬 D-066 非 D-067） | 不需要 | auto 案不受影響；case 7 本來就預期拒絕 |
| oh-my-moda/tests/acceptance/SA-060-swe-ommd-handoff-location-defect.sh:37、D-028.sh:24、D-032.sh:23,64、OMMD-UTF8-ERROR.sh:81、SA-060-swe-ommd-verify-fail.sh:23、SA-209-swe-ommd-edit-failure-defect.sh:19 | 各自沙盒子目錄 | `--permission-prompts auto` | 可能讀上層／repo 路徑 | 不需要 | 是（已 auto） |
| 其餘 37 檔 `--permission-prompts auto` 呼叫（PERMISSION-PROMPTS-alias 清單） | 沙盒 | auto | — | 不需要 | 是 |
| 其餘未帶旗標的 `-p` 呼叫（SA-011、SA-013、SA-016、SA-018、SA-058、SA-074、SA-081、SA-090、SA-107、SA-111、SA-176、SA-212～215、SA-221、SA-249、SA-251、D-008、D-020、D-022、D-033、D-048、D-049、D-056、SA-008、SA-095、SA-203:180、D-058） | 沙盒 | 未指定 | 無（只測旗標解析、輸出格式、或 stub 寫 cwd 內） | 不需要 | 不受影響 |
| handoff/ACCEPT-procedure-qa.md:12,31 | 沙盒 | 範本未規定權限旗標；要求假 HOME | 新腳本若讀沙盒外 | 程序補一句：需讀沙盒外時加 `--add-dir`（D-067 後）或改讀沙盒內檔 | 改寫法（`--permission-mode bypassPermissions`）時一併註明 |
| scripts/py/*.py | — | 無以模型執行的 ommd subprocess（qa_acceptance_SA060.py:37 只跑 `<bin> --help`；SA060 regex、SA206 只跑 git／herdr；moda_env.py 為包裝） | — | — | 不適用 |

### `--add-dir` 支援
部署版 `oh-my-moda-cli 0.8.0-rc.11` **不支援** `--add-dir`：`timeout 60 ommd --help </dev/null 2>&1 | head -200` 與完整 361 行輸出 `rg -i 'add-dir|additionalDir'` 皆無命中（rc=1）。權限相關只列 `--permission-prompts <TARGET>`（help 第 180 行）與 `--permission-mode <MODE>`「default, acceptEdits, plan, bypassPermissions, dontAsk, auto」（第 183-184 行）。現在加 `--add-dir` 會 `unexpected argument` 使 ommd 啟動失敗，**不可提前加**。

### 時點建議
1. swe-ommd 三支腳本：依 AUTOMODE-rc11-workaround 先改 `--settings`（bypassPermissions），D-067 對其即無影響；`--add-dir` 只在保留 `PERM=user` 路徑時需要，且要等部署版 help 出現 `--add-dir`（建議與 D-031 `--task` 同法：`case "$(ommd-moda --help …)" in *' --add-dir '*)` 偵測後才附加，可先寫入、無副作用）。
2. 驗收腳本 SA-202:110、SA-204:165、SA-216:45、SA-153:128：不靠 `--add-dir`，改成讀 `$SB` 內檔案；屬 qa 腳本修改，應在 D-067 rc 部署**前**由 qa 改好，否則該 rc 的回歸會出現 4 筆非產品回歸的 FAIL。
3. 若 D-067 實作同時新增 `--add-dir` 旗標，請 lead 在 D-067 交接單把「新增 `--add-dir`（CC 同名旗標）」列為 AC；目前部署版沒有，D-067 前一個 rc 無法照原計畫先加。

**盤點完成：** 2026-12-20
