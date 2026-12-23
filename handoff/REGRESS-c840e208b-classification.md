# 驗收回歸 c840e208b（v0.10.0-rc.6）FAIL 分類

- 來源：`oh-my-moda/docs/bootstrap/regress-c840e208b.md`（12-23 11:46，REGRESS FAIL 63）。唯讀分析，未重跑任何腳本或 cargo。
- 類別：A 腳本／環境問題；B 產品缺陷；C 不穩定；D 無法判定。混合項以主要且仍待處理者歸類，次要成因寫在根因欄。
- 「行」＝回歸報告行號。腳本行號取目前 main，報告之後部分腳本已修改，行號可能與當時不同。
- 「連續」＝往回數 c840e208b、b192613bb、f6c832a19、a10d154f3、6dda6cdcc 五份連續 FAIL／TIMEOUT 的輪數（「不在此版」跳過不中斷；上限 5）。五份混合 v0.8／v0.9／v0.10 三條線，失敗子項各輪可能不同。
- 報告每項只保留輸出末 20 行；FAIL 行被截掉的項目，依驗收檔或 qa 交接單判定並註明。

## 1. 摘要

| 類別 | 數量 |
|---|---|
| A 腳本／環境 | 29 |
| B 產品缺陷 | 33 |
| C 不穩定 | 1 |
| D 無法判定 | 0 |
| 合計 | 63 |

- B 類 33 項都有對應任務或缺陷單。其中 SA-063 #5a（目錄殘留）沒有明確條目，見第 4 節。
- A 類中，報告之後已修腳本的：D-023、D-040、D-057、D-059、SA-121、SA-200、SA-202、SA-272、SA-294、SEC-ommd-env（10 項）。D-020 #1b 也已修，但該項因 #1a 列 B。

## 2. 逐項表

| 任務 | 類 | 根因 | 依據（行號） | 連續 | 單號／狀態 |
|---|---|---|---|---|---|
| D-018 | A | 腳本在沙盒跑 cargo test，被 cargo-gate 擋下 | 200; D-018.sh:9,18 | 5 | D-018(Done)；未修 |
| D-020 | B | #1a 非 UTF-8 位元組被默默丟棄；#1b 為期望值過期（已修 1862089ca） | 223; waivers | 1 | D-185；已豁免(rc.6, 限 #1a) |
| D-023 | A | 舊腳本找不到 ● Bash( 標頭（依賴真實模型）；已整支改寫 b4cede656、897e591d1 | 237; D-023-SA-200-check1-qa、V0110-regress-scripts2-qa A 節 | 5 | 腳本已修 |
| D-040 | A | D-065 起 -p 不提供 plan 工具，斷言過時 | 261 | 1 | 已豁免；已修 4ace237c8 |
| D-044 | B | auto mode 分類器請求不含任何 autoMode 規則（預期應含使用者規則） | 284; accept/D-044 #6 | 3 | D-044(Redo)；相關 D-119 |
| D-053 | B | #6a2/#6b3 錯誤訊息缺 unknown "type"/ws1；#2 另為讀 approved 欄位過時(D-086，推測) | 299; D-053.sh:83 | 3 | D-053(Redo)；修正 524ab8066 在 main |
| D-056 | A | 腳本假設有預設模型；D-064(452c795f8) 起未設定即報錯，兩路徑皆空字串 | 319; D-056.sh:100 | 5 | 任務 Done(PASS)；腳本無單 |
| D-057 | A | 只取畫面前 200 字元，被分隔線佔滿 | 342 | 1 | 已豁免(#e1)；已修 0bc049212 |
| D-059 | A | D-065 起 -p 無 EnterPlanMode | 367 | 1 | 已豁免；已修 a21963c4e |
| D-065 | B | #2 硬呼叫訊息為 Tool X not found，預期 No such tool available…；#1b(--input-format) 依 PM 不計入(屬 SA-031)，腳本應改 SKIP | 386; accept/D-065 PM 12-22 | 1 | D-065(In Progress) |
| D-088 | B | -p "/code-review" 未執行審查（0 筆審查請求） | 410 | 1 | D-138(#634 已合入 main)；已豁免 |
| D-094 | B | deniedMcpServers 比對／錯誤訊息缺口（FAIL 行在報告被截掉，依驗收檔） | 433; accept/D-094 PM 12-22 | 1 | D-094(#635 已合入，歸 v0.11.0) |
| D-095 | B | deny create/get/list/terminate_subagent 不生效 | 457; V0110-regress-scripts-qa | 1 | D-095(Redo)＋D-144 |
| D-159 | B | /output-style 切換後下一則請求 system prompt 不含該風格 | 481 | 4 | D-159(Pending) |
| qa_lib | A | 輔助模組被回歸器當腳本執行，argv 不足 Traceback | 493; regress-acceptance.sh:30 | 5 | 無單 |
| REBRAND-oh-my-jet-1 | B | #3/#4 --version、--help 無 oh my jet（預期有）；#5 沙盒無 gh 登入、#6 缺 docs（環境） | 502; V0110-regress-scripts2-qa A 節 | 5 | 改名部分延至 v0.11.0(PR #573) |
| SA-001 | A | 真實模型端點 HTTP 402 錢包餘額不足（#1～#5 輸出被截掉，推測同因） | 522; SA-001.sh:71 | 5 | 任務 Done；腳本未改用 stub |
| SA-018 | A | head -5 全被 verbose TRACE 佔滿，看不到 hello（且連真實模型） | 545; SA-018.sh:76-85 | 5 | 任務 PM PASS；腳本無單 |
| SA-039 | B | 子代理 thinking 未轉發（模型層不解析） | 558; accept/SA-039 PM 12-20 | 5 | D-089 |
| SA-060-swe-ommd-handoff-location-defect | A | 任務已作廢；S2 依真實模型寫檔落點判定 | 576; .sh:36 | 3 | 作廢；未列 .regress-skip |
| SA-062 | A | #2/#3a/#4a 呼叫舊的 `ommd session logs/stop/rm` 並用假 ID dummy1；#5 respawn --all 是產品缺口 | 592; SA-062.sh:50-66; backlog SA-220 | 5 | D-127(#693 已合入)；腳本無單 |
| SA-063 | B | #5a plugin uninstall 後外掛目錄仍在（預期移除；是否屬缺陷為推測） | 616; SA-063.sh:109; accept/SA-083 舊 #5 | 5 | SA-063(Redo)；目錄殘留未見明確條目 |
| SA-066 | B | #4a/#4b add-json 拒絕訊息不符；#6 讀 .mcp.json approved 過時(D-086，推測；6r 通過) | 632; SA-066.sh:111 | 5 | D-053 |
| SA-067 | B | auto-mode --label 子字串比對，AC 要求前綴 | 656; waivers(rc.9) | 3 | D-099 |
| SA-078 | A | 回歸未傳 fixture，#1/#4 無法執行 | 679; SA-078.sh:3,164 | 5 | 任務 PM PASS(12-20) |
| SA-082 | B | --resume 不認短 ID；respawn --all 不存在 | 702 | 3 | SA-082(Redo)、D-127 |
| SA-083 | B | 無 marketplace add；不存在的外掛也顯示安裝成功；init 後不載入 | 722; accept/SA-083 rc.18 | 3 | SA-083(Redo)、SA-324/325 |
| SA-085 | A | 任務已作廢(併入 SA-065)，腳本仍在跑 | 738; backlog L129 | 5 | 作廢 |
| SA-086 | B | #4a/#4b websocket/ws 拒絕訊息不符 AC | 762 | 3 | D-053 |
| SA-087 | B | #3a/#3b --label organization／security discussion 回 0 條 | 781 | 4 | D-099、D-104 |
| SA-088 | B | #2b 無 ~/.ommd 時寫入設定失敗(os error 2)；#4b 摘要不符 | 798 | 5 | SA-088(併 D-155，#654 已合入) |
| SA-093 | B | 沙箱未隔離 $HOME 寫入（靠真實模型回報）；另整支逾 300s | 816; SA-093.sh:37 | 5 | SA-093、D-141、D-142 |
| SA-100 | B | 互動 /usage 無用量條、last-known、breakdown；GET /usage 0 次 | 839; accept/SA-100 3i/4i | 5 | SA-100(In Progress，#623 已合入) |
| SA-102 | A | #4 驗 /install 排隊；AC-102-04 已由 PM 作廢 | 862; SA-102.sh:71 | 5 | 任務 PM PASS |
| SA-117 | A | 1a 只認 denied/deny/拒；實際為「需核准…」且 .git 未建立（已擋下） | 882; SA-117.sh:110-111 | 5 | 任務 PM PASS；腳本無單 |
| SA-121 | A | stderr 後備設定警告混入 JSON 比對 | 901 | 1 | 已修 0bc049212（任務本身 Pending） |
| SA-131 | A | #5 要求 .mcp.json approved=true(D-086 後不寫該欄，推測)；P 停在核准詢問未回答(屬 SA-304) | 923; SA-131.sh:126,165 | 5 | 任務 PM PASS；D-091 另案 |
| SA-134 | B | 05a 單段名稱 'repo' 直接註冊成功（預期報錯）；01c/d 無互動 /plugin install | 949; accept/SA-134 | 3 | D-093、SA-304 |
| SA-172 | B | 經懸空 symlink 可寫到工作目錄外；glob 列出外部；resume 無 is_error(7b/8b/8c/13) | 973; V0110-regress-scripts-qa | 5 | SA-172(#667 已合入 main，歸 v0.11.0) |
| sa180_fake_cls_server | A | 假伺服器被當腳本執行，缺 CLS_SCENARIO | 1020 | 5 | 無單 |
| SA-173 | B | --safe-mode、高層設 false 可解除閘門且無警告(14x/15x 等，FAIL 26) | 996; accept/SA-173 | 3 | D-174、D-175、SA-173 |
| SA-180 | B | #1b --model 時分類器 model 空；#3c 使用者 settings env 未生效 | 1030; V0110-regress-scripts2-qa | 5 | SA-180(In Progress) |
| SA-197 | B | 警告重複 3 次；清理後 scratchpad 殘留；symlink 根目錄照用無警告 | 1054; accept/SA-197 | 5 | SA-197(歸 v0.11.0) |
| SA-200 | A | 依賴真實模型(402/400)；已整支改寫，新版僅 7-字面，再修後 17/0 | 1077; D-023-SA-200-check1-qa | 5 | 腳本已修 |
| SA-201 | B | 佔位符少 #N(1-enter、4-ctrl-*)；先前 PM FAIL 的「貼上即送出」本輪未再出現 | 1101; SA-303-gap-after-598-pm:37 | 5 | 併入 SA-303 |
| SA-202 | A | D-065 起兩模式工具清單不同 | 1123 | 1 | 已豁免；已修 e7e328c1b |
| SA-203 | B | plan 檔豁免不成立(other.md 也被寫入)；另逾時(17/4) | 1146; accept/SA-203 #1、#5 | 5 | SA-203(Redo) |
| SA-204 | C | 真實模型 20s 內未完成 6a/6b；各輪失敗子項不同(4c 時有時無) | 1173; SA-204.sh:133,139 | 5 | 任務單；腳本無單 |
| SA-207 | A | 任務作廢(併 SA-103)，--ssh 本就未實作 | 1197; SA-207.sh:10 | 5 | 作廢 |
| sa210_pty | A | 輔助程式被當腳本執行，只印用法 | 1212 | 5 | 無單 |
| SA-210 | B | #12 左右鍵不移動游標(FAIL 行被截掉，依驗收檔與 triage) | 1217; accept/SA-210 | 5 | SA-303 |
| SA-214 | A | 任務作廢(併 SA-197)；#11 與 SA-197 #11 PASS 矛盾(其餘 5 項輸出被截掉) | 1240; SA-214.sh:132 | 5 | 作廢 |
| SA-217 | B | agent-prompt 找不到自訂 agent，退回 default | 1264; accept/SA-217 | 5 | SA-217(修正已合入，歸 v0.11.0) |
| SA-220 | B | session stop/rm/respawn 回 Session not found | 1280; accept/SA-220 | 5 | SA-220(Redo) |
| SA-240 | A | 任務 Rejected；#4 依真實模型行為 | 1304; SA-240.sh:34 | 5 | Rejected |
| SA-252 | B | 命名慣例未帶入；類別方法 2 空格誤判為 4 | 1313; accept/SA-252 | 3 | SA-252(In Progress) |
| SA-253 | A | 3b 要求擋 force push；REQ-243 FR-243-03 已改為不硬擋 | 1337; SA-253.sh:174-183; REQ-243:25-27 | 3 | PM 判非實作缺陷；腳本未更新 |
| SA-255 | B | 1d 同一行 2 則警告（修訂後 AC 要求各占一行） | 1356; accept/SA-255、backlog | 5 | SA-255(Redo) |
| SA-271 | B | /code-review --stack 回 Unknown flag | 1373 | 5 | SA-271(Pending) |
| SA-272 | A | D-180 後核准提示折行 | 1397 | 1 | 已豁免；已修 0bc049212 |
| SA-294 | A | 背景完成通知被算成審查請求 | 1409 | 1 | 已豁免；已修 0bc049212 |
| SEC-ommd-env | A | #4 在沙盒跑 cargo test 被 cargo-gate 擋 | 1432 | 5 | 已修 023e3f5e3 |
| turn_queue_probe | A | 輔助程式被當腳本執行，IndexError | 1443 | 5 | 無單 |

## 3. 腳本問題按共同根因分組

依「一個修法可解決的未修項數」排序。

| 順位 | 根因 | 項目 | 修法 | 狀態 |
|---|---|---|---|---|
| 1 | 作廢／Rejected 任務的腳本仍納管 | SA-085、SA-207、SA-214、SA-240、SA-060-swe-ommd-handoff-location-defect（5） | 列入 `tests/acceptance/.regress-skip` 或移出目錄（qa） | 未修 |
| 2 | 輔助檔被當驗收腳本執行（`scripts/regress-acceptance.sh:30` 收所有 `*.sh`、`*.py`） | qa_lib、sa180_fake_cls_server、sa210_pty、turn_queue_probe（4） | 回歸器排除輔助檔，或輔助檔改副檔名／移子目錄 | 未修、無單 |
| 3 | 斷言仍是舊行為或舊介面 | D-056(D-064)、SA-062(舊 session 子命令)、SA-102(AC 作廢)、SA-253(REQ-243 修訂)（4）；另 D-065 #1b | 逐支改期望值 | 未修 |
| 4 | D-086 後 `.mcp.json` 的 `approved` 不再作為核准依據（`commands/mcp/config.rs:229`、`session_load.rs:16`），腳本仍讀該欄（推測） | SA-131 #5；併修 D-053 #2、SA-066 #6（此二項另有 B 類失敗條） | 改用 `mcp list` 顯示的核准狀態判定 | 未修；修前先以實測確認 |
| 5 | 依賴真實模型或端點額度 | SA-001(402)、SA-018（另有 head -5 截斷）；相關：SA-204(C)、SA-240、SA-060-defect | 改用本機假端點（比照 D-023／SA-200） | 未修 |
| 6 | 沙盒內跑 cargo test | D-018、SEC-ommd-env（2） | 改 SKIP 並引用 CI | SEC 已修；D-018 未修 |
| 7 | 畫面／輸出比對寫法過窄 | SA-117、SA-018（未修）；D-057、SA-272、SA-294、SA-121（已修） | 比對完整語意，stdout／stderr 分開 | 部分已修 |
| 8 | 缺外部前置 | SA-078(fixture)；REBRAND #5/#6(gh、docs) | 腳本自備 fixture，缺前置記 SKIP | 未修 |
| 9 | D-065 起 `-p` 無 plan 工具 | D-040、D-059、SA-202 | — | 已修 |
| 10 | 舊腳本整支過時 | D-023、SA-200 | — | 已修 |

順位 1＋2 共 9 項 FAIL，不需動任何斷言。

**下一輪風險：** 共用模組 `tests/acceptance/tool_render_lib.py`（b4cede656 新增）匯入 `qa_lib`，後者在模組層解 `sys.argv[1:5]`。回歸器會直接執行它，推測下一輪新增一個同型 FAIL，且不在基準報告中，可能被算成「新出現」。應與順位 2 一併處理。

## 4. 尚無單的產品缺陷

| 建議標題 | 嚴重度 | 依據 | 確定度 |
|---|---|---|---|
| `ommd plugin uninstall` 後 `~/.claude/skills/<name>/` 目錄仍存在 | Low | SA-063 #5a；`accept/SA-083.md` 舊 #5 有相同觀察，但 rc.18 的 PM 剩餘範圍只列 #2b、#2c、#4b | 推測。開單前先對照 Claude Code 行為，並確認 SA-063／SA-083 重做範圍是否已含 |

其餘 B 類失敗均已有任務或缺陷單。

## 5. 未能確認的部分

- D-094、SA-210、SA-180 的 FAIL 行未出現在報告中，依驗收檔／qa 交接單判定。
- SA-001 #1～#5、SA-214 其餘 5 項、SA-085 各項的輸出未完整出現。
- SA-173 的 26 項、SA-100 的 5 項只能看到部分 FAIL 行。
- 「已合入 main」不代表 v0.10.0-rc.6 含該修正；上表只說明單號狀態，未逐一以 tag 核對。
