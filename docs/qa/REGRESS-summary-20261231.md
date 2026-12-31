# 驗收回歸彙整（8c259dad7～418e683be 七份報告）

日期：2026-12-31　單：`handoff/REGRESS-summary-20261231-rel-triage.md`　受測版：`f6b02cfa8`（固定副本）

## 結論

- 七份報告中至少一次非 PASS 的腳本共 116 支；其中 7 支固定 SKIP（SA-060-swe-ommd-handoff-location-defect、SA-085、SA-204、SA-207、SA-214、SA-240、SA-305），實際分類 109 支。
- **產品缺陷 8、腳本過時 78、環境 17、不穩定 6。**
- 長期紅燈的主因是腳本沒有跟上產品行為，不是產品壞掉。
- 8c259dad7 單上列的項目在下表「8c259 列新失敗」欄標「是」。

## 方法與限制

- 重跑條件同回歸：假 HOME（`regress_home_guard.py`）＋`moda_env.py`，模型 `nim/nemotron-3.5-super-120b`。沙箱用 `boot-sandbox.sh`（`/home/ubuntu/Workspace/ommd-sandbox`），手動重現用 `/home/ubuntu/ommd-sandbox`。
- BOOT-3、D-005、MAIN-CI-fail-cd682be20296 需真 HOME 或不需執行 ommd，未重跑。
- 逐支依據由五個子代理查證；本人只抽查 `marketplace add`、安裝不存在外掛、`--stack`、`uninstall` 原始碼。其餘缺陷的重現未由本人複核。
- 「不穩定」6 支都沒有直接觀察到同一版兩種結果，依跨版交替與部署版重跑 2～3 次全 PASS 推定。
- 失敗輸出摘錄在交接單 `## Reply`。

## 產品缺陷清單（交 pm 登錄）

| 建議代號 | 標題 | 優先度 | 腳本 | 最小重現 | REQ | 現有任務 |
|---|---|---|---|---|---|---|
| SA-083（Redo） | `plugin marketplace add` 不存在；安裝 marketplace 沒有的外掛仍 rc=0 並註冊 | P1 | SA-083 | `ommd plugin marketplace add <目錄>` → unrecognized subcommand；`ommd plugin install no-such-plugin@qa-mkt` → rc=0 | REQ-063 FR-063-09、15 | 併入 SA-083 |
| D-371 | `/code-review --stack` 回 Unknown flag | P1 | SA-271 | `ommd -p '/code-review --stack'` | REQ-265 FR-265-01 | SA-271 標 Deployed，與實況不符 |
| SA-304／SA-134 | 互動模式沒有 `/plugin` | P1 | SA-134 | 互動輸入 `/plugin` → Unknown command | REQ-125 FR-125-01、02 | SA-304（Pending）、SA-134（Redo） |
| SA-203 | `ExitPlanMode` 以隨機 UUID 命名計畫檔，本會話計畫檔寫入被 plan 模式擋下 | P1 | SA-203 | 見根因清單 R-planfile | REQ-203 FR-203-06、AC-203-05 | SA-203、D-314（In Progress），無專屬任務 |
| SA-220 | `ommd session list` 不列背景會話，attach／logs／stop 回 Session not found | P1 | SA-220 | 見根因清單 R-session | REQ-219 FR-219-02～05 | SA-220（In Progress） |
| SA-189 | 建立 worktree 未依 `.worktreeinclude` 複製 `.env` 等忽略檔 | P1 | SA-213 | 見根因清單 R-mb-2 | REQ-189 FR-189-08(a)、AC-189-07 | SA-189（Pending）、SA-213（Redo） |
| D-372 | safe mode 少了 `Skill` 工具 | P2 | D-174 | 比對一般與 `--safe-mode` 工具清單 | REQ-051 AC-051-13 | 無。未證實 Claude Code 行為；若 CC 也移除則改修 REQ |
| D-373 | `/skill available` 不列 `~/.claude/skills` 的技能 | P2 | SA-083 #4b | 見根因清單 R-skill-list | REQ-063 | 無 |
| D-374 | `/context all` 列表模式長路徑不換行 | P2 | SA-099 | 長路徑下 `COLUMNS=60 ommd context all` | REQ-080 AC-080-05（「60 欄」為腳本解讀） | D-042（In Progress）未涵蓋列表模式 |
| SA-203 | `docs/usage.md` 缺 REQ-203 連結 | P2 | SA-203 | 讀檔 | REQ-203 AC-203-08 | 併入 SA-203 |

代號 D-371 起為建議值，pm 以實際下一號為準。

`plugin uninstall` 刪除 `~/.claude/skills/<plugin>`（違反 FR-063-05）已由 SA-063（Highest，PR #1117）處理，不另登錄。

## 腳本過時（交 qa 一批更新）

下表分類為「腳本過時」者全部。PR／commit 見「依據」欄。權限組與互動組有試改過的腳本副本，在 `docs/qa/REGRESS-summary-20261231/`。

- 放寬時限後可跑完但超過 300 秒者（D-106、D-114、D-156、D-184、D-217）：改完仍超時要加進 `scripts/py/regress_timeout.py` 的 `LIMITS`。
- 在 Bash 核准選單固定送 `2` 表示 No 的互動腳本會誤核准（D-164、SA-133 同類）。

## 回歸流程問題（交 coordinator／platform）

1. 固定執行檔放在 `/tmp/regress-pin-*`，被 D-249、D-250 的 `bwrap --tmpfs /tmp` 遮蔽，每輪必敗。
2. `SA-021.sh` 每輪殘留 stub 行程，清理工具因此不刪舊沙盒（D-304；未由本人複核）。
3. 五支腳本超過 300 秒上限。

## 需 PM／SA 裁決

- AC-073-42(a) 與 FR-073-21 衝突（D-227）。
- REQ-010 FR-010-10 與 REQ-189 AC-189-19 衝突（D-235）。
- AC-315-17 滿屏捲動時如何判定（D-236）。
- 過時條文：REQ-298 仍寫 `fs`、REQ-073 仍要求 `socat`、REQ-168 AC-168-22、REQ-293 AC-293-20／FR-293-02、REQ-184 AC-01／02／10b。

## 對先前 REGRESS 裁決的更正

- `REGRESS-418e683be`：D-005 寫「沙箱未設定 gh 認證」不成立（該支用真 HOME）。同單稱 SA-114 前輪已判環境，實際前輪判的是產品缺陷。
- `SA-103-verify-fail.md`、`SA-114-verify-fail.md`、`D-137-verify-fail.md`：三支在 f6b02cfa8 重跑 2～3 次全 PASS，原「產品缺陷」判定沒有重現支持，建議 lead 撤回。
- `SA-242-verify-fail.md` 中 REGRESS-2d50520f7 追加的回歸段：本次查為腳本誤判（啟發式把一般提示當成禁止 git），建議撤回該段。
- `REGRESS-ffe175fc0`／`676d51c38` 等單寫「零新失敗」只看與上一份的差異，長期 FAIL 的項目從未分類。

## 逐支彙整表

| 腳本 | 分類 | 失敗於 | f6b02 重跑 | 8c259 列新失敗 | 失敗訊息 | 依據 | 根因 |
|---|---|---|---|---|---|---|---|
| D-174 | 產品缺陷 | 全部 7 次 | FAIL |  | AC-051-13 safe mode 少 `Skill` 工具；AC-051-07 對照不成立 | AC-13 固定執行檔＋stub 重現（18 對 17 項），違反 REQ-051 AC-051-13。AC-07 屬腳本過時：SA-051 PR #892 起 safe mode 停用 MCP（FR-051-02）。未證實：CC safe mode 是否保留內建技能 | R-safe-skill |
| SA-083 | 產品缺陷 | 全部 7 次 | FAIL |  | `marketplace add` 不存在；不存在的外掛安裝 rc=0 並註冊 | 固定執行檔重現；違反 REQ-063 FR-063-09、FR-063-15。#4b 另見 R-skill-list。#5a 斷言過時（FR-063-05 不得刪目錄） | R-mkt、R-skill-list |
| SA-099 | 產品缺陷 | 全部 7 次 | FAIL | 是 | case 4 條目數 0；case 5 列表行寬 97>60 | case 5 已重現（寬 126，見根因）。case 4 是腳本過時：D-042（2620d149c）在數字與右框間補空白，腳本正規式要求緊鄰。未證實：AC-080-05 沒有明訂逐行 ≤60 欄 | R-mb-1 |
| SA-134 | 產品缺陷 | 全部 7 次 | FAIL |  | 1c/1d 互動 `/plugin install` 為 Unknown command | 固定執行檔腳本實跑（PTY、stub）；違反 REQ-125 FR-125-01／02。#5 `'repo'` 斷言過時：AC-125-05(a)（D-093）改走 marketplace 查找。`-p` 手動實測為 `/plugin isn't available` | R-slash-plugin |
| SA-203 | 產品缺陷 | 全部 7 次 | FAIL |  | 5：plan 模式寫本會話計畫檔回 `Cannot write to … while in plan mode` | 違反 REQ-203-plan-mode.md FR-203-06、AC-203-05。2d／3c／4e／6b／6c 為腳本過時（D-314，PR #962，不再詢問而直接擋）。修正後僅剩 5 與 8（文件缺 REQ-203 連結） | R-planfile、R-plandoc |
| SA-213 | 產品缺陷 | 全部 7 次 | FAIL |  | 7a／7b：.env、config/secrets.json 未複製到 worktree | 固定執行檔重現；違反 REQ-189 FR-189-08(a)、AC-189-07 | R-mb-2 |
| SA-220 | 產品缺陷 | 全部 7 次 | FAIL |  | `session list` 不列背景會話；attach／logs／stop `Session not found` | 違反 REQ-219-session.md FR-219-02～05、AC-219-01～04；固定執行檔最小重現成立。腳本另有過時：仍用已作廢的 `create`／`respawn-one`（FR-219-08、09），`--background` 未給信任 | R-session |
| SA-271 | 產品缺陷 | 全部 7 次 | FAIL |  | Unknown flag `--stack` for /code-review | 固定執行檔重現；違反 REQ-265 FR-265-01／03。`review_stack` 僅有函式與單元測試，未接到指令 | R-cr-stack |
| D-004 | 腳本過時 | 全部 7 次 | FAIL | 是 | 3b instance.rs 無 fake 單元測試 | 測試已移至 `src/instance/tests.rs` 與 `tests/it/instance.rs`（D-305 PR #897），含 `install_fake_herdr`；腳本仍查舊路徑 | R-s-path |
| D-023 | 腳本過時 | 全部 7 次 | FAIL |  | 7-user：`--permission-prompts user` 三次呼叫詢問數 0 | `echo` 屬唯讀命令，D-172（PR #761）後免詢問。改用 `touch` 後 17/17 PASS | R-ro |
| D-031 | 腳本過時 | 全部 7 次 | FAIL | 是 | start／reload／ensure 未附加 --task | d962f3c26（PR #870）在 pane run 行加入 `$OMMD_LIVE_ENV`；腳本只抽單行執行，`unbound variable` | R-s-liveenv |
| D-033 | 腳本過時 | 全部 7 次 | FAIL | 是 | #1 critique rc=0 0s；#2 critique 未逾時 | 腳本把 autoMode 寫在專案層；D-191（PR #906）起不採用（REQ-067 FR-067-07）。改寫到使用者層後 #1～#3 全 PASS | R-ma-4 |
| D-036 | 腳本過時 | 全部 7 次 | FAIL | 是 | url-only server 未回 HTTP MCP transport not yet supported | SA-359 PR #947 起支援 HTTP；REQ-319 OQ-4：只有 url 視為 http。固定執行檔實測改報 `server/discover` 連線失敗 | R-s-http |
| D-044 | 腳本過時 | 全部 7 次 | FAIL |  | 4 --label rm 回空；5 critique 請求格式不符；6 分類器 0 次 | 4：label 改前綴比對（D-099，PR #886）。5：critique 改為逐類 custom／relation 結構，使用者規則仍在請求內（D-192，PR #919）。6：cwd 內 Write 不送分類器（PR #970）；寫入目標移到 cwd 外後 6 PASS、4 PASS。副本只剩 5 | R-perm-1、R-perm-4 |
| D-048 | 腳本過時 | 全部 7 次 | FAIL | 是 | 3-json／3-streamjson 截斷串流 rc=124、無 result | D-106（PR #600）起預設重試 10 次，超過腳本內 60s。加 `CLAUDE_CODE_MAX_RETRIES=2` 後全 PASS | R-ma-2 |
| D-053 | 腳本過時 | b6298 ffe17 418e6 | FAIL |  | 6b add-json ws 應 rc=1 且不寫入，實得 rc=0 | D-087 PR #1068 已實作 ws；REQ-066 FR-066-04 過渡期結束，終態為接受 `ws` | R-s-ws |
| D-057 | 腳本過時 | 全部 7 次 | FAIL |  | d／b2：echo hello 直接執行；e2：plan 下 Write 沒有審批理由 | d、b2：唯讀 Bash 在 auto／plan 放行（REQ-304 FR-304-16）；改 sh -c 後 PASS。e2：plan 下編輯直接拒絕、不詢問（REQ-203，D-314，PR #962）。副本只剩 e2 | R-perm-1、R-perm-3 |
| D-058 | 腳本過時 | 全部 7 次 | FAIL | 是 | 3／11 plan 判成 bypassPermissions；4／12 auto 寫檔=有 | 3／11：拒絕文字改為「while in plan mode」，腳本 cls() 只認「Plan mode」（PR #962），檔案未寫出。4／12：cwd 內寫入不送分類器（PR #970）。副本通過 | R-perm-1、R-perm-3 |
| D-070 | 腳本過時 | 全部 7 次 | FAIL | 是 | 5a～5c、6b：分類器 0 次，touch 已執行 | cwd 內 touch 直接放行（REQ-289 FR-289-05 e，PR #970）。改為複合命令後副本通過 | R-perm-1 |
| D-071 | 腳本過時 | 全部 7 次 | FAIL |  | `background session "" not found`（11 項全倒） | `c06b12629`（PR #945）把 `--bg -p` 改為 `--bg`，未信任目錄即拒絕啟動（D-114，PR #693）。腳本補信任後 11/11 PASS | R-trust |
| D-081-ext | 腳本過時 | 全部 7 次 | FAIL |  | X2 total_cost_usd 0.009，ommd usage 0.0099 | REQ-034 第 102 行：`-p` 不乘 1.1、`/usage` 乘 1.1（SA-034，PR #1010）。backlog D-081-ext 已 Rejected，X2 期望值待 qa 修 | R-ma-5 |
| D-082 | 腳本過時 | 全部 7 次 | FAIL | 是 | 1b、1d、2～4：分類器請求 0 次 | 同上（PR #970）。改 sh -c、寫 cwd 外後 1a、1b、4 PASS。3：遮罩字樣為 [redacted]（prompt.rs:27，D-119，PR #956），腳本要 ***。1d、2 的剩餘 FAIL 是副本路徑含 .. 造成（實際 prompt 路徑已正規化，長度差 8 字元） | R-perm-1、R-perm-5 |
| D-089-moda-ui | 腳本過時 | 全部 7 次 | FAIL |  | U1～U4 輸出無 moda-reason-d089 | 主對話走 `/v1/messages`（REQ-323 第 24 行），stub 在該路徑不回 reasoning；U4 的 chat/completions 顯示出口不在 D-089 範圍（backlog 裁決 (5)）。腳本自述「不判定」卻以 FAIL 結束。未證實：主路徑切換的 PR 編號未查 | R-ma-6 |
| D-092 | 腳本過時 | 全部 7 次 | FAIL | 是 | 5：外掛技能撞名時找不到中文警告 | SA-348（PR #942）改為英文 `skill 'qaplug' is already loaded, skipped`，registry 外掛 0 個元件。改斷言後 13/13 PASS | R-plugin-msg |
| D-095 | 腳本過時 | 全部 7 次 | FAIL | 是 | write／edit／webfetch／mcp 判「逾時」，實際畫面已出現核准選單 | 選單改三項（SA-355，PR #953），腳本要求第 2 項是 No。修 ASK 與 No 鍵位後 117/117 PASS | R-menu |
| D-095-supp | 腳本過時 | 全部 7 次 | FAIL |  | `--tools` 未知名稱應 rc=2，實得 rc=0 | SA-017 PR #797；REQ-016 T08、REQ-250 AC-250-R04：未知名稱靜默忽略。SendMessage 現已提供 | R-s-tools |
| D-101-collision | 腳本過時 | 全部 7 次 | FAIL |  | b1／b2 未見中文略過警告，B 仍顯示已自動載入 | SA-348 PR #942（0b6c67cfc）：同名改逐技能略過（FR-311-03），警告為 `skill 'qadup' is already loaded, skipped` | R-s-collide |
| D-105 | 腳本過時 | 全部 7 次 | FAIL |  | a11～a21：ncls=0 | touch 直接放行（PR #970）。改 sh -c 後僅 a20 FAIL：腳本要求每個主對話請求都帶 thinking；工具續回合的 assistant 沒有 thinking block 時 ommd 刻意不帶（model/src/thinking.rs tool_turn_lacks_thinking）。AC-180-20 只要求主對話有帶，首個請求有帶 | R-perm-1 |
| D-106 | 腳本過時 | 全部 7 次（逾時） | TIMEOUT |  | 22a／22b 請求=2 rc=0；28c；整支逾時 | 22a／b：D-109（PR #913）斷線或 overloaded 後重送／續寫（REQ-168 FR-168-27、28）。28c：D-110（PR #915）新增 api_retry（FR-168-29）。實跑 439s 可跑完，未卡住 | R-ma-2、R-ma-12 |
| D-114 | 腳本過時 | 全部 7 次（逾時） | TIMEOUT |  | AC-293-20 出現信任對話框；AC-293-22 `--bg` 被拒；逾時 | 20：SA-031（PR #1018）起互動模式忽略 `--output-format`（REQ-031 FR-031-07）。22：D-118（PR #945）後腳本改用不帶 `-p` 的 `--background`，未信任即拒（FR-293-14）。實跑 378s。高負載重跑另有 18、19 FAIL，原回歸輸出為 PASS | R-ma-7、R-ma-8、R-ma-12 |
| D-125 | 腳本過時 | 全部 7 次 | FAIL | 是 | 分類器回覆各情境皆 0 次請求、直接執行 | PR #970。改 sh -c、cwd 外目標後副本通過 | R-perm-1 |
| D-128 | 腳本過時 | 全部 7 次 | FAIL | 是 | 分類器請求 0 次，標記檔產生 | PR #970。改 sh -c 後副本通過 | R-perm-1 |
| D-148 | 腳本過時 | 全部 7 次 | FAIL |  | 02fs／04fs／05fs／06fs／18fs 無法實測 | 同上；僅這 5 項 FAIL。REQ-298 條文仍寫 fs，需 PM／SA 同步 | R-perm-2 |
| D-151 | 腳本過時 | 全部 7 次 | FAIL |  | AC-299-07：請求數 20，期望 10 | 僅此一項 FAIL；標頭值全為 <>、警告 0。MCP 連線現在先送 server/discover 再 initialize（D-307，PR #1038）；stub 重現單一伺服器 POST：server/discover、initialize、notifications/initialized。腳本假設每伺服器 1 個請求 | R-perm-6 |
| D-156 | 腳本過時 | 全部 7 次（逾時） | TIMEOUT |  | 輸出空白、逾時；放寬後 140 次全為「hook 子程序未啟動」 | D-188（PR #987）起 `-p` 收 SIGINT 不執行 Interrupt hook（REQ-109 AC-109-09）。探針：turn 已登記、SIGINT 後印 Interrupted、hook 未跑。每次空等 20s，全程 392s | R-ma-9、R-ma-12 |
| D-164 | 腳本過時 | 全部 7 次 | FAIL |  | 互動案「沒有詢問／沒有收到結果」，連帶 3l | -p 部分均未寫出外部檔。腳本 ASK 只認兩選項選單，Bash 核准現為四選項（2＝不再詢問、4＝No）；選 No 中斷回合後腳本不送下一則訊息（SA-355，PR #963）。修正三處後副本 41 PASS、0 FAIL | R-perm-7 |
| D-179 | 腳本過時 | 全部 7 次 | FAIL |  | 14ctl-srcg／14a-srcg 外掛 MCP 未啟動 | PM 2026-12-26 裁決兩項移至 SA-384 驗收（backlog D-179 列），腳本未移除。功能缺口仍在（SA-384 In Progress，REQ-333） | R-s-plugmcp |
| D-184 | 腳本過時 | 全部 7 次（逾時） | TIMEOUT |  | 找不到 `Allow this action? [y/n]:`；多數 AC FAIL；逾時 | SA-355（PR #839）改為選單（REQ-316 FR-316-08）。只改問題字串與列擷取後，04、07～09、12、15、17、18 通過；其餘見下方「D-184 剩餘項」（部分未證實）。實跑 666s | R-ma-3、R-ma-11、R-ma-12 |
| D-187-deploy-stderr | 腳本過時 | 全部 7 次 | FAIL |  | --version 失敗，實得 gf6b02cfa8、stderr 空 | 腳本寫死版號 `ge88564be6`；輸出本身符合條件 | R-s-ver |
| D-196 | 腳本過時 | 全部 7 次 | FAIL |  | 07：互動答是未執行 m2、提示=0 | pty 驅動只認 `Allow this action`、送 y／n；現為 `Do you want to proceed?` 選單（SA-355）。改驅動後 07 PASS | R-menu |
| D-198 | 腳本過時 | 全部 7 次 | FAIL |  | 08：工作中貼上 5 行「未排入且留在輸入列=False」 | 佔位符改為 `[Pasted text #1 +5 lines]`（SA-303，PR #961）。改比對後 14/14 PASS | R-paste |
| D-204 | 腳本過時 | 全部 7 次 | FAIL |  | #2 仍有 `/compact`；#3 未收到 assistant 訊息 | `/compact` 已實作（D-295 PR #859；提示改建議 /compact 為 SA-347）。`-p` 斜線指令本機執行、只回 result（SA-318 PR #1057） | R-ma-10 |
| D-205 | 腳本過時 | 全部 7 次 | FAIL |  | T2、只移除 1 則、T6、TUI 兩項無移除提示 | SA-347（PR #959）刪除丟舊訊息的壓縮；REQ-310「自動完成：不留訊息」。探針：stub 回報大用量時確有摘要壓縮；T3 預算提示仍 PASS | R-ma-10 |
| D-212 | 腳本過時 | 全部 7 次 | FAIL | 是 | 轉跑 SA-093.sh，exit 1 | 同 SA-093 的 4d／8d（D-212 自身項目皆 PASS） | R-perm-10 |
| D-217 | 腳本過時 | 全部 7 次（逾時） | TIMEOUT |  | L1-f 無 NEXT-OK；L4 50 次不合條件；逾時 | L1-f：每次請求都斷線，現會重試 10 次（D-106、D-109）。L4：舊提示字串、選項回答後移除（FR-316-08）。改字串並設重試 1 次後 L1-f PASS，L4 抽列 3 例為詢問出現、單一請求、無寫檔。實跑 383s | R-ma-2、R-ma-3、R-ma-12 |
| D-218 | 腳本過時 | 全部 7 次 | FAIL |  | 7：詢問中 Esc 與工作中 Esc payload 不同；6-*：基準 ommd.prev 無法取得 | 7：FR-316-06 要求詢問中 Esc 用 `permission_denied`，實測相符，腳本斷言「兩者相同」錯誤。6-*：缺基準執行檔（環境），終端設定皆還原。2a 原輸出 FAIL、重跑 PASS（取樣執行緒與 Esc 競速，屬腳本不穩定）。未證實：缺基準，AC-316-06 新舊比對未驗 | R-d218 |
| D-221 | 腳本過時 | 全部 7 次 | FAIL |  | 4a 找不到 wait_slow_requests | D-305（PR #897）把測試移到 `tests/it/`。改路徑後 PASS | R-ma-1 |
| D-231 | 腳本過時 | 全部 7 次 | FAIL |  | D-178-01、D-234-01、D-233-01 檔案不存在 | 同上。改路徑後全 PASS | R-ma-1 |
| D-233 | 腳本過時 | 全部 7 次 | FAIL |  | D-233-01、03 檔案不存在 | 同上。改路徑後全 PASS | R-ma-1 |
| D-234 | 腳本過時 | 全部 7 次 | FAIL |  | d224_markdown_details.rs 不存在或缺少測試 | 8159043c0（D-305）把測試移到 `cli/tests/it/`；新路徑存在，且含腳本要找的「輸入編號後」 | R-mb-3 |
| D-235 | 腳本過時 | 全部 7 次 | FAIL |  | 19e0：`--continue` 無會話時 rc=1；21b：原目錄刪除後 pwd 未回主樹 | 19e0：REQ-010 FR-010-10、AC-010-05 規定非互動 exit 1；與 REQ-189 AC-189-19「視為全新會話」衝突。21b：前置失效，`rm -rf <原目錄>` 在 bypass 下被關鍵路徑保護擋下（D-136，PR #973），目錄未刪。未證實：19e0 的 CC 行為未實測，需 PM 定條文 | R-d235 |
| D-236 | 腳本過時 | 全部 7 次 | FAIL |  | 17-1b、17-seg：回覆首列列號一致=False | 滿屏串流時內容捲動，列號必然改變；空白列、進度列、status 皆 OK。兩次結果相同。AC-315-17 字面「列號不變」未處理滿屏。未證實：缺 PM 裁決（qa 2026-12-26 已提出，見 `docs/acceptance/D-236.md` #17-1b） | R-scroll |
| D-244 | 腳本過時 | 全部 7 次 | FAIL | 是 | case 3：message_stop 前斷線，回覆仍顯示 | D-109（PR #913，213ceacbd）依 REQ-168 FR-168-28／AC-168-39 保留已完成文字並附通知；rc=1 符合。腳本仍要求不顯示 | R-mb-4 |
| D-248 | 腳本過時 | 全部 7 次 | FAIL |  | L1a／L1b／L2a／L6a：`this folder is not trusted` | 同 D-071。補信任後 7/7 PASS。「讀不到 moda 金鑰檔」警告無影響（外層 token 沿用） | R-trust |
| D-280 | 腳本過時 | 全部 7 次 | FAIL |  | E-bgwork-roundtrip 第 1 回合請求數=0 | c06b12629（PR #945）改用 `--background hi`，指令立即返回，腳本未等待即計數；同次 respawn PASS（請求 0→2、帶假金鑰） | R-s-bg |
| MAIN-CI-fail-cd682be20296 | 腳本過時 | 全部 7 次 | 未跑 | 是 | 找不到 tag v0.0.0-main.g<sha> | main 部署不再管理版本、不打 tag（55881222f）；腳本仍要求 tag | R-tag |
| SA-013 | 腳本過時 | 全部 7 次 | FAIL | 是 | `-p "/permissions"` 回 isn't available | REQ-013 AC-013-05 現行條文就是此訊息；172b7c63d（SA-318） | R-mb-6 |
| SA-051 | 腳本過時 | 全部 7 次 | FAIL |  | AC-051-01／03／14 FAIL | 腳本錯誤：(01) heredoc 產生無效 settings JSON，觸發 fail-closed，且兩個分支都呼叫 `ng`；(03) `--tools Bash` 使請求本無技能清單；(14) tmux 指令結束後 pane 消失，擷取為空。專案 AGENTS.md 在 safe mode 不送出（已實測）。未證實：AC-051-14 實際行為 | R-s-sa051 |
| SA-058 | 腳本過時 | 全部 7 次 | FAIL | 是 | 5 對照差異多出 `tools` | SA-021 PR #885：`--bare` 會縮減工具；腳本寫死差異僅 `max_tokens,system` | R-s-bare |
| SA-063 | 腳本過時 | 全部 7 次 | FAIL |  | 4b manifest 不存在；5a 外掛目錄仍存在 | D-267 PR #781：manifest 在 `.claude-plugin/plugin.json`（固定執行檔實測）；REQ-063 FR-063-05（2026-12-29）明定不得刪 `~/.claude/skills/<plugin>` | R-s-init |
| SA-065 | 腳本過時 | 全部 7 次 | FAIL |  | doctor 格式：段標題、R3、R6、R9 不符 | 新增 `Agent files` 段（e77c86578，SA-381；REQ-332 FR-332-03）使段落索引位移；R3 把 bash 版號 `5.3.9(1)` 誤判（該行來自 ee7a767b8，D-225） | R-mb-7 |
| SA-067 | 腳本過時 | 全部 7 次 | FAIL |  | AC-067-02／03／04 FAIL | 02、04：腳本把規則寫在專案 .claude/settings.json，專案層 autoMode 已不讀（D-191，PR #906；FR-067-07）。03：仍用英文前綴，AC-067-03 已改中文（732684d96）。副本修正後僅 05 FAIL，原因是副本在 home 建了 .ommd，使「home 為空」檢查不成立 | R-perm-8、R-perm-9 |
| SA-082 | 腳本過時 | 全部 7 次 | PASS |  | 2 logs／3a stop／5a respawn | qa 於 c5ceefb89 改腳本後 PASS（七份皆 FAIL 屬舊腳本） | R-fixed |
| SA-087 | 腳本過時 | 全部 7 次 | FAIL |  | 3b security discussion: read → allow=[] | AC-067-03 改中文前綴（PM 裁決，732684d96）。副本通過 | R-perm-8 |
| SA-091 | 腳本過時 | 全部 7 次 | FAIL |  | case 4：加旗標 rc=2、不加 rc=1，要求相同 | FR-071-03 要求無 `--print` 時非零報錯，AC-071-04 只要求錯誤或忽略且不 panic。不加旗標的 rc=1 來自資料夾信任（D-114，f70e8ec8b）。固定執行檔已實測 | R-mb-8 |
| SA-093 | 腳本過時 | 全部 7 次 | FAIL | 是 | 4d／8d：PATH 沒有 socat 仍在沙箱內執行 | socat 相依已移除（SA-336，49e82d0bc，PR #958；commit 訊息記 pm 裁決），僅這 2 項 FAIL。REQ-073 第 579 行仍寫 bubblewrap/socat，需同步 | R-perm-10 |
| SA-097 | 腳本過時 | 全部 7 次 | FAIL |  | `vim --enable` 未顯示「已啟用」 | f711c7cb7（D-246）依 REQ-077 FR-077-11 改為說明設定方式 | R-mb-9 |
| SA-100 | 腳本過時 | 全部 7 次 | FAIL | 是 | case 5：`-p /usage-credits` 回 isn't available | REQ-081 FR-081-06 現行條文就是此訊息；172b7c63d（SA-318） | R-mb-6 |
| SA-113 | 腳本過時 | 全部 7 次 | FAIL | 是 | 無參數未顯示 50%；設 0 未提示 /compact | 預設改 auto（209c2b7d6，SA-347；REQ-310 FR-310-06、REQ-094 訂正註記）；訊息改寫為 7c3a2084c（D-204），AC-094-03 未要求設定當下提 /compact | R-mb-10 |
| SA-118 | 腳本過時 | 全部 7 次 | FAIL |  | payload 仍要求舊格式 `source.type`；下一句正常=False | REQ-109 修訂後格式（D-188）；`--bg` stop、SIGTERM 不觸發（FR-109-10）；hook 失敗不顯示（FR-109-07）；中斷後下一句與 tool_result 併在同一則 user 訊息，stub 誤判。四處修正後 22/22 PASS | R-interrupt |
| SA-131 | 腳本過時 | 全部 7 次 | FAIL | 是 | case 5：每次 get 請求 +2（要求 +1） | req.log 為 `server/discover`＋`initialize`，每次 get 仍只有 1 次 initialize；D-307 新增時代偵測；sha、核准狀態未變 | R-mb-11 |
| SA-133 | 腳本過時 | 全部 7 次 | FAIL |  | 3 互動：STEP1 MISS | 分類器有呼叫、有詢問；答 No 後畫面為「Interrupted · by user」，回合中斷故沒有 SA133-DONE，之後 PING 得 PONG、行程存活（SA-355 新選單，PR #963）。1、1b～1d、2、4、5 在寫 cwd 外的副本全 PASS（原腳本因 PR #970 得 0 次分類器） | R-perm-1、R-perm-7 |
| SA-172 | 腳本過時 | 全部 7 次 | FAIL |  | 16：No such tool available: fs | fs 工具已移除（D-182，a3c578ff8，PR #690）；僅此一項 FAIL | R-perm-2 |
| SA-173 | 腳本過時 | 全部 7 次 | FAIL |  | 3e、4b、5c、11b、11d、14k、15m：分類器 0 次 | PR #970。-p 案改 sh -c 後副本通過（75 PASS） | R-perm-1 |
| SA-175 | 腳本過時 | 全部 7 次 | FAIL | 是 | 11a：subagent model=opus 未被拒 | REQ-175 AC-175-11（OQ-8 改裁決）：改用主模型並警告；fec6cba69（D-166，PR #984）。run.log 有該警告 | R-mb-12 |
| SA-184 | 腳本過時 | 全部 7 次 | FAIL |  | 7 ANTHROPIC_ 命中 61；19d setup-token；24 互動啟動 | 7：腳本固定抽舊版文件（REV=00c66170a）且掃全部 docs。19d：未給 stub，打到本機預設端點（D-258 起先驗證；手動實測回 400 `No connected db`，屬環境因素）。24：畫面已印 `not sending`，非 TTY 實測行為正確。未證實：24 推定為 pty_drive 在 EOF 與 waitpid 間的競態 | R-s-sa184 |
| SA-197 | 腳本過時 | 全部 7 次 | FAIL |  | 4：答 No 後無 tool_result；11：`--bare` 下 write 不可用 | 4：No 直接中斷回合（REQ-316 FR-316-23），且 Write 選單第 2 項不一定是 No。11：`--bare` 僅 Bash／Edit／Read、不跑 hooks、精簡 prompt（SA-021，PR #885，FR-021-08、AC-021-01／05）。修正後 20/20 PASS | R-menu、R-bare |
| SA-200 | 腳本過時 | 全部 7 次 | FAIL |  | 同 D-023（共用 `tool_render_lib.py`） | 同上。SA-200 未另以修改版重跑，共用同一函式 `c7user` | R-ro |
| SA-201 | 腳本過時 | 全部 7 次 | FAIL |  | 6-slash：`/` 命令含遺失佔位符，畫面找不到「取消／cancel」 | 訊息改為「命令未執行，原文保留在輸入列」（SA-303，PR #961）；模型請求 0 次。改斷言後 16/16 PASS。通知重複兩次已知，`e1089c6d8` 尚未部署 | R-paste |
| SA-210 | 腳本過時 | 全部 7 次 | FAIL |  | 12：左右鍵移動游標=0 | 兩處腳本錯：`grep -m1 '❯'` 取到對話列；REQ-207-interactive-layout.md 第 64 行明定左右鍵「不在本條驗收」。修 grep 後仍顯示 `❯ acb`（游標移動尚未實作，REQ-335 FR-335-01，SA-396 In Progress） | R-cursor |
| SA-212 | 腳本過時 | 全部 7 次 | FAIL | 是 | 1：rc=124；4：`server did not answer the conversation request` | 假伺服器仍是舊協定；SA-395（PR #1014）改為 conversation 請求。AUTH、拒絕、連線失敗各項 PASS。未證實：未以新版 ommd 伺服器實測往返 | R-remote |
| SA-215 | 腳本過時 | 全部 7 次 | FAIL | 是 | AC-213-02/03 錯誤字串不符；C2/C3 對照不成立 | SA-035 PR #924（e5686ab09）：`--agents` 依 REQ-035 直接接受檔案路徑，錯誤改為 CC 格式 | R-s-agents |
| SA-242 | 腳本過時 | 2d505 8d004 b6298 ffe17 418e6 | FAIL |  | 240-5：兩句含 git 與 do not 的提示被判為禁止 git | 213a7957e（D-336）新增「不相依呼叫並行、不重複檢查」提示，沒有禁止 git；`git init` 實際成功。啟發式誤判 | R-mb-13 |
| SA-253 | 腳本過時 | 全部 7 次 | FAIL |  | 3b2 選拒絕後仍 forced update | 畫面選單為 4 項，`2`＝Yes, and don't ask again，`4` 才是 No；腳本仍送 `2`（1de6f8fde 只改比對文字） | R-s-menu |
| SA-314 | 腳本過時 | 全部 7 次 | FAIL |  | AC-294-10：未註明「未能保存」 | 腳本用 `exit 3`；9588b7f28 起 AC-294-10 限有效結束碼。複本改 `exit 0` 在固定執行檔實測 PASS | R-mb-14 |
| SA-321 | 腳本過時 | 全部 7 次 | FAIL |  | 31-1：allow Edit(src/**) 經連結寫入成功 | 腳本寫錯：run_case 固定帶 --permission-mode bypassPermissions，AC-298-31「不放行」不可能成立。a31 改 default 後副本全 PASS（31-1 回需核准、未寫入） | — |
| BOOT-3 | 環境 | 8c259 b6298 418e6 | 未跑 | 是 | §3-1 rc=124，模型未呼叫 git stash | 418e683be 輸出 HTTP 500 重試後逾時；七份中 PASS 4 次。未重跑（需真 HOME） | R-model |
| D-005 | 環境 | 418e6 | 未跑 |  | 2 CI ERROR gh 未登入 | 本支列在 .regress-realhome（真 HOME），非假 HOME 缺設定；本機 gh 已登入且 ci-result.sh --sha f6b02cfa8 回 CI PASS。gh auth status 當時失敗原因未證實。未重跑腳本（需真 HOME） | R-gh |
| D-027 | 環境 | 8c259 b6298 418e6 | PASS |  | 5a rc=124 | 418e683be 輸出連續 HTTP 500 重試後逾時（模型端點）；f6b02cfa8 重跑 3/3 PASS | R-win |
| D-101 | 環境 | 8c259 | PASS | 是 | --plugin-url 下載本機 stub 失敗 | f6b02cfa8 重跑 2/2 PASS；本機 stub 伺服器未回應。未證實：原因未查出 | R-win |
| D-149 | 環境 | 8c259(T) | PASS |  | TIMEOUT，核准選單未出現 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；f6b02cfa8 重跑 3/3 PASS。未證實：由時間推定 | R-win |
| D-152 | 環境 | 8c259 | PASS |  | 未建立 worktree rc=1 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；輸出含 litellm.NotFoundError；f6b02cfa8 重跑 3/3 PASS | R-win |
| D-227 | 環境 | 全部 7 次 | FAIL |  | 42b：會話一寫入失敗，bwrap 無法建立 namespace | 腳本把整支包在外層 bwrap，本機 kernel.apparmor_restrict_unprivileged_userns=1，巢狀 bwrap 失敗（直接以 bwrap 套 bwrap 重現）。拿掉外層、只跑 AC-42 的副本：42b PASS。同副本 42a FAIL，屬條文衝突（見下「未證實／待裁決」），正式輸出中的 42a PASS 是空驗 | — |
| D-245 | 環境 | 8c259 | PASS |  | P5 rc=1 代理紀錄=2 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；輸出尾端為 model endpoint 錯誤；f6b02cfa8 重跑 2/2 PASS | R-win |
| D-249 | 環境 | 全部 7 次 | FAIL |  | 10 項全部 rc=1、結果為空 | 腳本以 `bwrap --tmpfs /tmp` 重跑自身，固定執行檔在 `/tmp/regress-pin-*` 被遮蔽。執行檔移出 `/tmp` 後 10/10 PASS | R-pin |
| D-250 | 環境 | 全部 7 次 | FAIL |  | A26a～A27a 全部 rc=1、寫入與拒絕皆 0 | 同 D-249。移出 `/tmp` 後 7/7 PASS | R-pin |
| D-268 | 環境 | 8c259 | PASS |  | 5.par A_mark=0 B_mark=0 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；輸出含 litellm.NotFoundError；f6b02cfa8 重跑 3/3 PASS | R-win |
| D-304 | 環境 | 全部 7 次 | FAIL |  | 時間戳沙盒 29 個（上限 10） | GC 乾跑 `remove=0 keep=29`，多數理由為「有行程 cwd 在其中」；舊沙盒各有 3 個 SA-021-home/stub.py 殘留行程；磁碟 98.4% | R-mb-5 |
| SA-008 | 環境 | 8c259 | PASS | 是 | 五層 marker 未出現、PONG 未輸出 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；f6b02cfa8 重跑 3/3 PASS。未證實：輸出只有「讀不到 moda 金鑰檔」警告，未見 404 | R-win |
| SA-060-swe-ommd-verify-fail | 環境 | 8c259 | PASS | 是 | 模型未呼叫 Grep | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；輸出含 HTTP 404；f6b02cfa8 重跑 2/2 PASS | R-win |
| SA-090 | 環境 | 8c259 | PASS | 是 | setup-token 後 -p exit 1 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；HTTP 401 invalid key；f6b02cfa8 重跑 2/2 PASS | R-win |
| SA-095 | 環境 | 8c259 | PASS | 是 | 3b 真實模型沒有輸出 rc=1 | 04:38～07:24 模型端點 404 窗口（本份 05:00～07:10 執行）；f6b02cfa8 重跑 3/3 PASS。未證實：錯誤碼被截斷 | R-win |
| SA-216 | 環境 | 8c259 676d5 | PASS | 是 | 未輸出 stream_event（rc=124） | 兩次失敗皆模型呼叫逾時；f6b02cfa8 重跑 2/2 PASS | R-win |
| D-137 | 不穩定 | 2d505 | PASS |  | 4-ommdyaml／ommdjson 已執行=False | 只在 2d50520f7 失敗；其後未見 D-137 修正 commit 即 PASS；f6b02cfa8 重跑 2/2 PASS。未證實：未直接觀察到同一版兩種結果 | R-flaky |
| D-199 | 不穩定 | 676d5 8d004 | PASS |  | 11 完成摘要行數=0 | 七份中 2 次 FAIL，依賴工具執行時序；f6b02cfa8 重跑 3/3 PASS。未證實：未直接觀察到同一版兩種結果 | R-flaky |
| D-267 | 不穩定 | 8c259 ffe17 | PASS |  | 新會話未列出 clp／hp | 模型把技能列成「clp:clp: d」，腳本正規式不接受附說明的格式；f6b02cfa8 重跑 2/2 PASS。未證實：未直接觀察到同一版兩種結果 | R-flaky |
| SA-103 | 不穩定 | 8c259 8d004 | PASS | 是 | rc=1 | 僅 8c259dad7、8d0049338 FAIL，其後 PASS；未見修正 commit；f6b02cfa8 重跑 2/2 PASS。未證實：未直接觀察到同一版兩種結果 | R-flaky |
| SA-114 | 不穩定 | 8c259(T) 8d004 418e6 | PASS | 是 | 5 未觀察到佇列或剪貼簿非剛完成回應 | 七份中多次 PASS／FAIL 交替，依賴模型回應時序；f6b02cfa8 重跑 3/3 PASS。未證實：未直接觀察到同一版兩種結果 | R-flaky |
| SA-251 | 不穩定 | 676d5 | PASS |  | 3 system 指示殘留 | 只在 676d51c38 失敗，取決於模型是否遵循指示；f6b02cfa8 重跑 2/2 PASS。未證實：未直接觀察到同一版兩種結果 | R-flaky |

## 根因清單（各組原文）

### 組別 permission

#### 根因清單

產品缺陷根因：無。以下為腳本／環境根因。backlog 欄的任務追的是產品變更本身，查 backlog.md 關鍵字未見專追「更新這些驗收腳本」的任務。

| 代號 | 根因（一句） | 影響腳本 | 最小重現 | REQ／依據 | 建議標題與優先度 | backlog |
|---|---|---|---|---|---|---|
| R-perm-1 | auto 模式下唯讀呼叫與 cwd 內編輯／fs 指令直接放行，舊腳本用它們觸發分類器 | D-044、D-057、D-058、D-070、D-082、D-105、D-125、D-128、SA-133、SA-173 | auto 模式 -p 讓模型呼叫 bash `touch x`：分類器 0 次；改 `sh -c 'touch x'`：有呼叫 | REQ-289 FR-289-05、REQ-304 FR-304-16 | 驗收腳本改用必送分類器的命令（P2） | D-133 In Progress |
| R-perm-2 | fs 工具移除 | D-148、SA-172 | 工具清單無 fs | a3c578ff8；REQ-298 未同步 | 移除 fs 子項並修 REQ-298（P2） | D-182（PR #690） |
| R-perm-3 | plan 模式改由權限閘直接拒絕，文字與詢問行為改變 | D-057、D-058 | plan 模式 Write → 「Cannot write to … while in plan mode.」 | REQ-203 | 更新 plan 斷言（P2） | D-314 In Progress |
| R-perm-4 | auto-mode defaults／critique 行為改版 | D-044 | `auto-mode defaults --label rm` 四類皆空 | D-099、D-192 | 更新 D-044 第 4、5 項（P2） | D-099 In Progress |
| R-perm-5 | 分類器遮罩字樣改為 [redacted] | D-082 | 參數含 api_key，看分類器 prompt | D-119（PR #956） | 更新 D-082 第 3 項（P2） | D-119 In Progress |
| R-perm-6 | MCP 多送 server/discover | D-151 | 一台 HTTP stub 跑 `mcp list`，收到 3 個 POST | D-307（PR #1038） | 改為按 method 計數（P2） | D-307 |
| R-perm-7 | 核准選單改版（選項數依工具而異；No 中斷回合） | D-164、SA-133 | 互動 manual 跑腳本檔：選單為 Yes／不再詢問／auto／No | SA-355（PR #963） | 共用「讀 No 編號」函式（P2；按固定數字 2 會誤核准，影響互動驗收可信度） | SA-355 |
| R-perm-8 | AC-067-03 前綴改中文 | SA-067、SA-087 | `--label "security discussion: read"` 空；`…: 允許閱讀` 1 條 | 732684d96 | 更新前綴（P2） | SA-087 In Progress |
| R-perm-9 | 專案層 autoMode 不讀 | SA-067 | 規則寫專案檔後 `auto-mode reset` 回「使用者設定檔不存在」 | FR-067-07（PR #906） | SF 改使用者層（P2） | D-191 |
| R-perm-10 | socat 相依移除 | SA-093、D-212 | PATH 無 socat 時 Bash 仍在沙箱執行 | PR #958 | 刪 4d／8d 的 socat 案、同步 REQ-073（P2） | SA-336 |

#### 未證實／待裁決

- D-227 AC-073-42(a)（不影響本次分類）：AC 要求「allowWrite 為指向專案內 sub 的連結時，寫入 wlink/ok 必須被拒絕並警告」；FR-073-21 寫「目標本來就在工作目錄內時照該項目開放」、「解析後位置本來就可寫不警告」。實測寫入成功、無警告，符合 FR、不符 AC。需 PM／SA 裁決改哪一邊。
- D-227 AC-41 未在副本重跑（含 rm，保留在原腳本的唯讀隔離內）；正式輸出中 41 與 41-對照 PASS。
- D-044 第 5 項、D-151、D-148、SA-172、SA-093、D-212、D-057 e2、D-105 a20 未做「修正後轉綠」的副本驗證，依據為輸出、原始碼與條文。
- D-082 1d、2 未再以修正過的路徑重跑。

### 組別 plugin_mcp_config

#### 根因清單（產品缺陷）

| 代號 | 根因 | 腳本 | 最小重現（固定執行檔、隔離 HOME）：指令／預期／實際 | REQ | 建議標題 | 優先度 | backlog |
|---|---|---|---|---|---|---|---|
| R-mkt | marketplace A 階段未實作：無 `add`，`install x@mkt` 不查清單即註冊 | SA-083 | `~/.claude/settings.json` 設 directory 型 marketplace `qa-mkt`；`timeout 60 ommd plugin install no-such-plugin@qa-mkt </dev/null`。預期 rc=1、不註冊；實際 rc=0、`plugin list` 顯示 enabled。`ommd plugin marketplace add <dir>` 預期 rc=0；實際 rc=2 | REQ-063 FR-063-09、13、15 | plugin marketplace A 階段：add 與安裝前查找 | P1 | SA-083（Redo） |
| R-cr-stack | `--stack` 未接到參數解析與指令 | SA-271 | `timeout 60 ommd -p "/code-review --stack" </dev/null`。預期依分支分組審查；實際 `Unknown flag` | REQ-265 FR-265-01～03 | `/code-review --stack` 接上指令 | P1 | SA-271 標 Deployed（與實況不符）；SA-294（Done）未含此項 |
| R-slash-plugin | 互動模式沒有 `/plugin` | SA-134 | 互動模式輸入 `/plugin install owner/repo`。預期安裝並同會話可用；實際 `Unknown command: /plugin` | REQ-125 FR-125-01、02 | 互動 `/plugin install <位址>` | P1 | SA-304（Pending）、SA-134（Redo） |
| R-safe-skill | safe mode 關閉技能探索時，內建技能與 `Skill` 工具一併移除（cli/src/tools.rs:31） | D-174 | 無任何設定檔，分別執行 `ommd -p hi` 與 `ommd --safe-mode -p hi`（stub 記錄 tools）。預期相同；實際 safe 少 `Skill` | REQ-051 AC-051-13 | safe mode 保留內建技能（先實測 CC） | P2 | 無（D-174 為 Deployed） |
| R-skill-list | `/skill available` 只掃 `skills.paths`（slash_commands.rs:86），`plugin list` 也不列 skills-dir 外掛；模型請求則含該技能 | SA-083 #4b | `ommd plugin init my-test-plugin` 後互動輸入 `/skill available`。預期列出；實際 `No skills installed`（腳本 PTY 實跑）。`-p hi` 的請求含 `my-test-plugin` | REQ-063 FR-063-08（`<name>@skills-dir`） | 技能與外掛清單納入 `~/.claude/skills` | P2 | 無專屬任務（D-103 Done；SA-083 備註提及隨 D-103 重驗） |

#### 附帶發現（不在 19 支的 FAIL 內）

- P0，僅讀碼、未重現：`oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/uninstall.rs:54-57` 仍刪除 `~/.claude/skills/<plugin>`，違反 FR-063-05。backlog SA-063（In Progress、Highest、swe-20262788）追蹤中。依限制未執行 uninstall。
- 功能缺口：外掛附的 MCP 伺服器未載入（REQ-333），SA-384 In Progress；影響 D-179 的 14ctl-srcg、14a-srcg。

### 組別 tui_session

#### 根因清單

##### 產品缺陷

**R-planfile**（建議 P1）
- 根因：`ExitPlanMode` 以 `Uuid::new_v4()` 命名計畫檔（`oh-my-moda/crates/oh-my-moda-agent/src/agent.rs:156-160`），`loop_/plan_gate.rs::is_own_plan_file` 以會話 id 比對，兩者永遠不符。單元測試兩邊都用 `"s1"`，測不出。
- 影響：SA-203（第 5 項）。
- 最小重現（互動，`permissions.mode=plan`，stub 模型）：呼叫 `ExitPlanMode{plan}` → 選 keep-planning → 對回傳的 `plan_file` 呼叫 `write`。預期寫入成功；實際 `Cannot write to …/plans/2d6ea83c-…-1.md while in plan mode.`，當次會話檔為 `78c28fd9-….json`。
- REQ：REQ-203-plan-mode.md FR-203-06、AC-203-05；FR-203-03（檔名 `<session-id>-<seq>.md`）。
- 建議標題：計畫檔以隨機 id 命名，plan 模式無法寫入本會話計畫檔。
- backlog：沒有專屬任務；SA-203、D-314 皆 In Progress。
- 未證實：`protected_paths.rs` 也取用 `ExitPlanMode::plan_files` 的同一 id，以及 retention 是否受影響，未實測。

**R-session**（建議 P1）
- 根因：REQ-219 未實作，`ommd session` 仍是記憶體版。
- 影響：SA-220。
- 最小重現（隔離 HOME、本機 stub 延遲回覆）：`ommd --bg --trust-workspace --name qa-r "long task"` 得 `31398f08`；`ommd agents` 顯示 running；`ommd session list` 顯示 `No background sessions.`；`ommd session logs 31398f08`、`session stop 31398f08` 回 `Session not found`、rc=1；`ommd stop 31398f08` 成功。
- REQ：REQ-219-session.md FR-219-02～05、AC-219-01～04。
- 建議標題：`ommd session` 子命令接上背景會話儲存（REQ-219）。
- backlog：SA-220，In Progress。

**R-plandoc**（建議 P2）
- 根因：`docs/usage.md` 的計畫模式段只寫 `SA-203`，沒有 REQ-203 連結（`oh-my-moda/docs/usage.md` 也沒有）。
- 影響：SA-203（第 8 項；腳本另指到舊路徑）。
- 最小重現：`grep -n 'REQ-203' docs/usage.md` 無輸出。
- REQ：REQ-203 AC-203-08。
- backlog：併在 SA-203（In Progress）。

##### 腳本過時與環境（多支共用或需動作）

| 代號 | 一句話 | 影響 | 修法 | 優先度 |
|---|---|---|---|---|
| R-pin | 固定執行檔放 `/tmp`，被腳本的 `--tmpfs /tmp` 遮蔽 | D-249、D-250 | `regress_pin.py` 改放非 `/tmp`，或腳本把執行檔目錄 ro-bind 回去 | P1（歷次回歸必敗） |
| R-menu | 核准畫面改為 Yes／No 選單（部分三項），No 中斷回合 | D-095、D-196、SA-197（D-218 已部分更新） | 依選單文字找 No 的編號 | P2 |
| R-trust | `--bg` 不再帶 `-p`，需資料夾信任 | D-071、D-248、SA-220 | 在清除 `OMMD_*` 之後設 `OMMD_TRUST_WORKSPACE=1` | P2 |
| R-ro | 唯讀 Bash 免詢問 | D-023、SA-200 | 改用非唯讀命令 | P2 |
| R-paste | 佔位符編號與遺失訊息改版 | D-198、SA-201 | 更新比對字串 | P2 |

單支：R-plugin-msg（D-092）、R-d218（D-218）、R-scroll（D-236）、R-d235（D-235）、R-interrupt（SA-118）、R-cursor（SA-210）、R-remote（SA-212）、R-bare（SA-197）。

##### 需 PM 裁決或另查

- D-236：AC-315-17「列號不變」在滿屏時的判定標準。
- D-235 19e0：REQ-010 FR-010-10 與 REQ-189 AC-189-19 衝突。
- 附帶觀察（未列缺陷）：會話從 repo 子目錄啟動時，`EnterWorktree` 把 worktree 建在 `<子目錄>/.claude/worktrees/`，不是庫根。REQ-189 FR-189-02 未寫明相對位置，CC 行為未實測。

### 組別 misc_a

#### 根因清單

產品缺陷根因：無。以下為腳本與文件根因。

| 代號 | 根因 | 影響腳本 | 最小重現 | REQ | 建議標題／優先度 | backlog |
|---|---|---|---|---|---|---|
| R-ma-1 | 整合測試搬到 `tests/it/`（D-305） | D-221、D-231、D-233 | 跑原腳本即 FAIL | 無 | 驗收腳本改 tests/it 路徑／P2 | 未查到修腳本任務 |
| R-ma-2 | 重試、續寫、api_retry 行為改變 | D-048、D-106、D-217 | 截斷串流 stub，`-p` 重試 10 次 | REQ-168 FR-168-16、27～29 | 腳本配合新重試；修訂 AC-168-22（仍寫只送 1 個請求）／P2 | D-106 Done、D-109 In Progress；未查到修腳本任務 |
| R-ma-3 | 核准詢問改為選單 | D-184、D-217 | 互動模式觸發 write，看問題字串 | REQ-316 FR-316-08 | 腳本改新選單；修訂 REQ-307 摘要與前一行條款／P1（覆蓋核准安全檢查） | 未查到修腳本任務 |
| R-ma-4 | 專案層 autoMode 不採用 | D-033 | 專案設 autoMode，`ommd auto-mode critique` 回「沒有自訂規則」 | REQ-067 FR-067-07 | D-033 改用使用者層／P2 | 未查到 |
| R-ma-5 | `-p` 花費不乘 1.1 | D-081-ext | stub 1500／300，比 `-p` 與 `usage` | REQ-034 | X2 期望值改 ×1.1 關係／P2 | D-081-ext Rejected（qa 待修） |
| R-ma-6 | 腳本假設 moda 走 chat/completions | D-089-moda-ui | stub 記錄請求路徑為 `/v1/messages` | REQ-323 | 改 stub 回 thinking 區塊，或移出回歸／P2 | D-089 Done |
| R-ma-7 | 互動模式忽略 `--output-format` | D-114 | pty 執行 `ommd --output-format stream-json hi` 出現信任框 | REQ-031 FR-031-07；與 REQ-293 AC-293-20、FR-293-02 衝突 | 修訂 AC-293-20／P2 | 未查到 |
| R-ma-8 | `--bg` 不可併 `-p`，未信任即拒 | D-114 | 未信任資料夾 `ommd --background hi` rc=1 | REQ-293 AC-293-22（替代前置：移除紀錄信任欄位） | AC-22 改用替代前置／P2 | D-118 In Progress |
| R-ma-9 | `-p` SIGINT 不執行 Interrupt hook | D-156 | 掛住 stub＋Interrupt hook，送 SIGINT | REQ-109 FR-109-10、AC-109-09 | D-156 改以 hook 0 次判定／P2 | D-156 Deployed；D-188 In Progress |
| R-ma-10 | `/compact` 與摘要壓縮取代舊行為 | D-204、D-205 | 見表列 | REQ-310 | 改寫或退役 D-204／D-205 腳本／P2 | D-204 Deployed；D-205 In Progress（**需 PM**：範圍已被 REQ-310 取代） |
| R-ma-11 | NotebookEdit 名稱 | D-184 | 呼叫 `notebook_edit` 回 No such tool | REQ-307 FR-307-01 | AC-10a 改名／P2 | SA-188 |
| R-ma-12 | 腳本耗時超過回歸上限 300s，均可自行跑完 | D-106(439s)、D-114(378s)、D-156(392s)、D-184(666s)、D-217(383s) | 放寬時限重跑（負載 34～61） | 無 | 修腳本後重量耗時，仍超過者加入 `regress_timeout.py` LIMITS／P1 | 未查到 |

#### 附帶觀察（不在本組 FAIL 斷言內）

- `ommd subagent create --agent default` 之後另一行程執行 `subagent send <id> hi`，回 `Error: Subagent not found`（固定執行檔已重現）。backlog SA-236（Pending）已記「缺跨行程持久化」。

#### 沙盒（交 platform 清理）

我刪掉的沙盒：無（一次刪除指令被權限系統拒絕，未執行）。下列行程已全部結束，合計約 1.6G。部分驗收腳本結束時會自行清除內部暫存子目錄。

- /home/ubuntu/ommd-sandbox/D-114-cases-729621642
- /home/ubuntu/ommd-sandbox/misc_a-D-106-3590234
- /home/ubuntu/ommd-sandbox/misc_a-D-114-3590223
- /home/ubuntu/ommd-sandbox/misc_a-D-156-3590233
- /home/ubuntu/ommd-sandbox/misc_a-D-184-3816688
- /home/ubuntu/ommd-sandbox/misc_a-D-217-3590221
- /home/ubuntu/ommd-sandbox/misc_a_156
- /home/ubuntu/ommd-sandbox/misc_a_156b
- /home/ubuntu/ommd-sandbox/misc_a_156c
- /home/ubuntu/ommd-sandbox/misc_a_184p
- /home/ubuntu/ommd-sandbox/misc_a_217p
- /home/ubuntu/ommd-sandbox/misc_a_217q
- /home/ubuntu/ommd-sandbox/misc_a_217r
- /home/ubuntu/ommd-sandbox/misc_a_293
- /home/ubuntu/ommd-sandbox/misc_a_D-033_p
- /home/ubuntu/ommd-sandbox/misc_a_D-048_p
- /home/ubuntu/ommd-sandbox/misc_a_D-221
- /home/ubuntu/ommd-sandbox/misc_a_D-231
- /home/ubuntu/ommd-sandbox/misc_a_D-233
- /home/ubuntu/ommd-sandbox/misc_a_d205
- /home/ubuntu/ommd-sandbox/misc_a_d205b
- /home/ubuntu/ommd-sandbox/misc_a_sub

### 組別 misc_b

#### 根因清單

##### R-mb-1（產品缺陷，P2）
- 根因：`context all` 列表模式不折行「逐項明細」的長路徑。
- 影響：SA-099（case 5）。
- 重現：在長路徑目錄放 `AGENTS.md`，執行 `COLUMNS=60 ommd context all </dev/null 2>&1 | head -200`。
  - 預期：降級列表且不斷行錯亂（腳本解讀為每行 ≤60 欄）。
  - 實際：`    project AGENTS.md: /home/…/AGENTS.md: 6 tokens` 寬 126 欄。
- REQ：REQ-080-context-command.md AC-080-05、NFR-080-03。
- 建議標題：`/context all` 列表模式長路徑依終端寬度換行。
- 追蹤：D-042（In Progress）。該列寫長路徑改換行，程式已在受測版內，但列表模式仍未處理。
- 同支 case 4 需另改腳本正規式（允許數字與 `║` 之間有空白）。

##### R-mb-2（產品缺陷，P1）
- 根因：`.worktreeinclude` 複製功能未實作（crates 內只有 D-171 的一行註解提及）。
- 影響：SA-213（7a、7b）。
- 重現：git repo 內 `.gitignore` 含 `.env`、`config/`；`.worktreeinclude` 含 `.env`、`config/secrets.json`；兩檔存在。執行 `ommd --trust-workspace --worktree incb -p hi`（端點指向不通的本機位址即可）。
  - 預期：新 worktree 含 `.env`、`config/secrets.json`。
  - 實際：印出 `Created worktree 'incb'`，目錄只有 `.git`、`.gitignore`、`a.txt`。
- REQ：REQ-189-worktree-tools.md FR-189-08(a)、AC-189-07。
- 建議標題：建立 worktree 時依 `.worktreeinclude` 複製被忽略檔案。
- 追蹤：SA-189（Pending，Medium）。

##### R-mb-5（環境／驗收腳本缺陷，建議 P1）
- 根因：SA-021.sh 呼叫 `start_stub` 4 次，只 kill 最後一次；每輪殘留 3 個 stub.py，GC 因此不刪該沙盒。
- 影響：D-304；磁碟 98.4% 可能影響其他支。
- 重現：`python3 -I scripts/py/sandbox_gc.py --root <repo> --base ~/Workspace/ommd-sandbox --stamps-only`（乾跑）。
- 建議標題：SA-021.sh 清除所有 stub；清掉既有殘留行程。
- 追蹤：D-304（Deployed）；殘留 stub 本身未查到任務列。

##### 腳本過時（改腳本即可）
| 代號 | 影響 | 修法 |
|---|---|---|
| R-mb-3 | D-234 | 改路徑為 `tests/it/` |
| R-mb-4 | D-244 | case 3 改依 AC-168-39 |
| R-mb-6 | SA-013、SA-100 | 斷言改為 isn't available |
| R-mb-7 | SA-065 | 段落依標題尋找，R3 排除版號 |
| R-mb-8 | SA-091 | case 4 不比對兩者 rc |
| R-mb-9 | SA-097 | 斷言改依 FR-077-11 |
| R-mb-10 | SA-113 | 改依 REQ-310；REQ-094 AC 待訂正 |
| R-mb-11 | SA-131 | 只計 initialize |
| R-mb-12 | SA-175 | 11a 改依 AC-175-11 |
| R-mb-13 | SA-242 | 收窄禁止句比對 |
| R-mb-14 | SA-314 | `exit 3` 改 `exit 0` |

#### 附註
- REQ-293 FR-293-02 舉例「沒有 `-p` 卻給 `--output-format stream-json` → 結束碼 2」，實際行為是忽略旗標（SA-031，測試 `sa012_output_format_without_print_is_ignored`）。條文待訂正，不影響上表分類。
