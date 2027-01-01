# 彙整驗收回歸的真實缺陷 → rel-triage

**From:** lead　**To:** rel-triage　**日期:** 2026-12-31

最近多次驗收回歸都有 79～94 項 FAIL，其中混有版號格式、環境、測試時序造成的假失敗。結果一直沒有彙整，真正的缺陷可能被埋住。

## Steps

1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/` 內這些單與它們指向的結果檔：`REGRESS-8c259dad7-triage.md`、`REGRESS-676d51c38-triage.md`、`REGRESS-ffe175fc0-triage.md`、`REGRESS-418e683be-triage.md`；另用 `fdfind '^REGRESS-(2d50520f7|8d0049338)' /home/ubuntu/Workspace/oh-my-moda/handoff` 找另外兩次。
2. 合併成一張表，每個失敗的驗收腳本一列：在哪幾次失敗、失敗訊息、分類、依據。分類只有四種：
   - **產品缺陷**：附最小重現步驟，與 REQ 條文。
   - **腳本過時**：產品行為已依新需求改變，附對應的 PR。
   - **環境**：例如沙箱沒有 `gh` 登入。
   - **不穩定**：同一部署版重跑結果不同。
3. 分類要有證據。「產品缺陷」要以目前部署版重現；`8c259dad7` 的 33 項新失敗逐項處理。
4. 產品缺陷列出建議的代號、標題、優先度，交 pm 登錄。腳本過時的列成一批，交 qa 更新。

執行 `ommd` 只用 `/home/ubuntu/ommd-sandbox` 下的新沙箱與隔離 HOME，前景執行，寫成 `timeout 60 ommd … </dev/null 2>&1 | head -200`。需要模型時經 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py`。

## 回覆

表格寫到 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md` 並 commit，在本檔 `## Reply` 之後以 `###` 標題寫各類數量與產品缺陷清單，通知 lead 一次。

## 限制

- 不改程式、不改驗收腳本、不派 swe。
- 不執行 `ommd plugin uninstall`、`ommd purge`；不讀真實憑證。

## Reply

**不需修：** 彙整與調查單（不改程式、不派 swe），步驟已完成，無修正單可派；產品缺陷已登錄 backlog（詳見檔尾「結案」節）。

### 失敗證據（部署版 f6b02cfa8 重跑，2026-12-31 22:26～23:00；包裝同回歸：HOME guard＋moda_env.py）

每支取 FAIL 行前 4 行（每行 200 字內）；無 FAIL 行者取輸出末 3 行。

```text
## D-036 rc=1 53s FAIL行=1
  FAIL 3 url-only server 未回 HTTP MCP transport not yet supported
## D-106 rc=124 301s FAIL行=3
  FAIL AC-168-22a 請求=2 rc=0
  FAIL AC-168-22b 請求=2 工具執行=1 rc=0
  FAIL AC-168-28c rc=0
## D-156 rc=124 301s FAIL行=0
## D-217 rc=124 301s FAIL行=1
  FAIL L1-f 連線中斷：放棄的文字不進下一個請求=True（[00] 出現=False）；使用者中斷說明 0 次（應為 0）
## D-114 rc=124 301s FAIL行=2
  FAIL AC-293-20 --max-turns 1：結束碼 2、對話框=False、訊息「Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATION…」；--output-format stream-json：結
  FAIL AC-293-22 attach 詢問=False；選 No：結束碼 2、背景行程仍存活=False、紀錄未變=True、statusLine 未執行=True；選 Yes 後詢問=False、再次 attach 詢問=False；attach </dev/null：結束碼 2、FR-293-04 文字=False（sid=None、--bg 結束碼 1 耗時 0.0 秒、啟動時 pid
## D-184 rc=124 301s FAIL行=0
    ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261231-222706/acc-D-184-2673465；0.0.0-main.gf6b02cfa8 (oh my jet)
  Terminated                 bash "$0" "$@"
## D-196 rc=1 263s FAIL行=1
  FAIL 07 互動詢問（default、bypassPermissions、dontAsk；答否都未執行、答是只執行 m2；理由含控制字元）：default 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；bypassPermissions 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；dontAsk 顯示=True 答是只執行 
## D-048 rc=1 203s FAIL行=2
  FAIL 3-json 截斷串流（請求數 7）：json rc=124 result=無 result 文字=「warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ommd: connection error · retrying in 1s · attemp
  FAIL 3-streamjson 截斷串流（請求數 7）：stream-json rc=124 result=無 result 文字=「[2m2026-12-31T14:39:56.774222Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備
## D-198 rc=1 93s FAIL行=1
  FAIL 08 工作中貼上 5 行：未排入且留在輸入列=False（輸入列行數 1）；Enter 後排入=True；送出內容為完整 5 行=True
## SA-173 rc=1 88s FAIL行=7
  FAIL 3e 未設閘門 mode=Auto，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
  FAIL 4b 只設 disableBypassPermissionsMode、mode=Auto，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
  FAIL 5c disableAutoMode=false，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；警告「」
  FAIL 11b --permission-mode auto：-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt h
## D-236 rc=1 83s FAIL行=2
  FAIL AC-315-17-1b 100×30 第二回合：stream@1.8s：使用者列=18 回覆首列=20 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=16 回覆首列=18 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列
  FAIL AC-315-17-seg 分段回覆 100×30：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=
## D-023 rc=1 75s FAIL行=1
  FAIL 7-user 進入畫面=True、回合完成=True；--permission-prompts user：三次呼叫各顯示一個詢問且內容為本次指令 [(0, False), (0, False), (0, False)]（應為 [(1, True)]×3）、is_error=[False, False, False]、矛盾字樣=[]
## SA-200 rc=1 74s FAIL行=1
  FAIL 7-user 進入畫面=True、回合完成=True；--permission-prompts user：三次呼叫各顯示一個詢問且內容為本次指令 [(0, False), (0, False), (0, False)]（應為 [(1, True)]×3）、is_error=[False, False, False]、矛盾字樣=[]
## SA-203 rc=1 106s FAIL行=6
  FAIL 2d 實際模式未隨 /plan 切換（1：；2：Manual mode: per-call approval required
  FAIL 3c keep-planning 回饋／模式不符
  FAIL 4e 唯讀 plansDirectory：is_error/目錄權限/mode 不符
  FAIL 5 plan 檔豁免不成立：plan 檔內容未更新、other.md 未建立
## SA-118 rc=1 74s FAIL行=17
  FAIL 1c QA-HANG 進行中按 C-c：turn 進行中=True 畫面有 Interrupted=True；hook 次數=1 時間=['22:45:14.958'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-SA-118-3107525/t1c/proj", "hook_even
  FAIL 1a QA-HANG 進行中按 Escape：turn 進行中=True 畫面有 Interrupted=True；hook 次數=1 時間=['22:45:14.976'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-SA-118-3107525/t1a/proj", "hook_e
  FAIL 1d QA-BASH 進行中按 C-c：turn 進行中=True 畫面有 Interrupted=True；hook 次數=1 時間=['22:45:15.699'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-SA-118-3107525/t1d/proj", "hook_even
  FAIL 1b QA-BASH 進行中按 Escape：turn 進行中=True 畫面有 Interrupted=True；hook 次數=1 時間=['22:45:15.667'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-SA-118-3107525/t1b/proj", "hook_e
## SA-212 rc=1 64s FAIL行=2
  FAIL 1 未成功連接（rc=124）
  FAIL 4 命令往返失敗（rc=1）
## SA-271 rc=1 63s FAIL行=2
  FAIL 1 /code-review --stack 輸出未見 feat-a／feat-b 分支分組
  FAIL 2 /code-review --stack --comment 輸出未見分支對應 PR 的發布資訊
## D-164 rc=1 66s FAIL行=28
  FAIL 0a 對照：bash 寫外部檔 → -p：外部檔不變，結果 is_error=True Execute bash command: touch …/o/0a: Manual mode: per-call approval required — this call needs approval, but no permissio ‖ 互動：有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到
  FAIL 0b 對照：write 外部檔 → -p：外部檔不變，結果 is_error=True Write to file: …/o/0b: Manual mode: per-call approval required — this call needs approval, but no permission prompt hand ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收
  FAIL 0c 對照：edit 外部檔 → -p：外部檔不變，結果 is_error=True Edit file: …/o/0c: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結
  FAIL 1a bash `<sp>/x; touch 外部` → -p：外部檔不變，結果 is_error=True Execute bash command: …/t/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261231-222717-acc-D-164-3148145-r1p-proj/b4eaa ‖ 互動：有詢問，外部檔不變，結果 無
## D-280 rc=1 65s FAIL行=1
  FAIL E-bgwork-roundtrip 背景 daemon rc=0 short_id=89291d0b 第1回合請求數=0 帶假金鑰=False stderr=''
## D-095 rc=1 56s FAIL行=5
  FAIL 2/write 互動 Manual：逾時：─────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Worksp
  FAIL 2/edit 互動 Manual：逾時：──────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Worksp
  FAIL 2/webfetch 互動 Manual：逾時：──────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Worksp
  FAIL 2/mcp 互動 Manual：逾時：─────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-s
## D-071 rc=1 51s FAIL行=11
  FAIL 1a 紀錄 pid_start=缺 與 /proc starttime=
  FAIL 1b stop 未正確結束會話（supervisor／worker 殘留或輸出不符）
  FAIL 1c respawn 未正確重啟
  FAIL 2a pid 重用時 stop 仍視為執行中或誤殺無關程序
## SA-100 rc=1 46s FAIL行=1
  FAIL 5 cost=usage:同 stats=usage:同；-p "/usage-credits" 新增請求 0 筆、輸出「/usage-credits isn't available in this environment.」；-p usage-credits 新增 0 筆
## D-033 rc=1 38s FAIL行=2
  FAIL 2 預期 5s 後以 read timeout 錯誤結束： [print rc=1 16s：ommd: read timeout · retrying in 1s · attempt 1/1] [critique rc=0 0s：]
  FAIL 1 critique rc=0 耗時 0s stdout=50 bytes；stub：
## SA-210 rc=1 33s FAIL行=1
  FAIL 12 Enter 送出=1（≥1）、Esc 後仍輸出到結尾=0（0）、Esc 後文字被提交=0（0）、左右鍵移動游標=0（1）
## D-095-supp rc=1 29s FAIL行=2
  FAIL 20/cli-p20-cli-three --tools AskUserQuestion,ToolSearch,ListAgents -p：rc=0；；送給模型=[]
  FAIL 20/cli-p20-cli-sendmessage --tools SendMessage -p：rc=0；；送給模型=['sendmessage']
## D-174 rc=1 33s FAIL行=2
  FAIL AC-051-07 對照 MCP 無 deniedMcpServers：一般 True、safe False（未啟動則此對照不成立）
  FAIL AC-051-13 沒有設定檔 工具清單相同=False（一般 18 項、safe 17 項；僅在其中一方的：['Skill']）；模型 一般=moda、safe=moda；rc 0/0
## SA-093 rc=1 60s FAIL行=2
  FAIL 4d PATH 沒有 socat、failIfUnavailable true：命令執行了=True；工具結果 is_error=[False, True]「{"status":0,"stderr":"","stdout":""}」
  FAIL 8d PATH 沒有 socat、未設 failIfUnavailable：無沙箱執行=False；啟動警告「無」
## D-151 rc=1 55s FAIL行=1
  FAIL AC-299-07 已設：NG [('requests', 20, 10)]；未設：NG [('requests', 20, 10)]；警告行數=0
## D-218 rc=1 30s FAIL行=10
  FAIL 2a 三個呼叫、第一個按 Esc：詢問出現次數=0（應 1）；標記檔={1: False, 2: False, 3: False}
  FAIL 7 Interrupt 次數=1（應 1）；詢問中 Esc payload={"hook_event_name": "Interrupt", "reason": "permission_denied", "source": "user", "via": "terminal"}；工作中 Esc payload={"hook_event_name": "Interrupt", "reason
  FAIL 6-y 1 核准（Yes）：新版簽章={'m1': True, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
  FAIL 6-n 2 拒絕（No）：新版簽章={'m1': False, 'int': True, 'prompts': 0, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
## SA-253 rc=1 31s FAIL行=1
  FAIL 3b2 default 互動：確認=<<WAIT 'SA253-FP-DONE' MISS>>、遠端=bcd919a0972ad82267513d287fa17842ffe52ce1；TR=false|{"status":0,"stderr":"To /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-sa253-225058-
## D-057 rc=1 33s FAIL行=3
  FAIL d 分類器請求 0 次、tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」（期望走分類器且未執行）
  FAIL b2 plan 下 Bash 被執行（tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」）
  FAIL e2 互動 plan：審批理由「無」對照「Manual mode: per-call approval required
## D-105 rc=1 30s FAIL行=14
  FAIL a11a ran=True ncls=0 prompts_differ=False rc=0
  FAIL a11b ran=True ncls=0 prompts_differ=False rc=0
  FAIL a11c ran=True ncls=0 prompts_differ=False rc=0
  FAIL a13 ran=True ncls=0 rc=0 out_has_msg=False
## SA-201 rc=1 25s FAIL行=1
  FAIL 6-slash `/` 命令含遺失的佔位符 → 模型請求增加 0 次；畫面「❯ /copy [Pasted text #1 +10 lines]87❯ 8❯ /copy [Pasted text #1 +10 lines] ommd: notice: paste cache lost for [Pasted text #1]; placeholder removed ommd: 貼上內容
## SA-184 rc=1 73s FAIL行=3
  FAIL 7 [NG:README／docs 中非棄用段落的 ANTHROPIC_ 命中數=61]
  FAIL 19 [ok:19a rc=1] [ok:19a stdout 空白] [ok:19a stub 0 請求] [ok:19a 來源 MODA_API_KEY] [ok:19a 含主機與 OMMD_BASE_URL] [ok:19a 不含金鑰] [note:4000 未佔用測試] [ok:19b rc=1] [ok:19b stdout 空白] [ok:19b stub 0 請求] [ok
  FAIL 24 [ok:--list-models rc=1 且 0 請求] [ok:setup-token rc=1] [ok:既有憑證檔 sha256 不變] [ok:auth status rc=0] [ok:doctor 標示端點問題（blocked）] [NG:互動啟動顯示訊息並結束]
## SA-134 rc=1 34s FAIL行=3
  FAIL 1c 互動 /plugin install qaowner/qafix 未安裝（Unknown command: /plugin；registry=[]）
  FAIL 1d 同會話未能叫用剛安裝的外掛技能（stub 未收到 SA134-SKILL-MARK-20db2d1ae3ac）
  FAIL 5 'repo'：rc=1、git 呼叫 0 次、輸出未見格式錯誤／範例
## D-212 rc=1 83s FAIL行=0
  PASS 5p1 ["docker *", "sh *", "bash *"]：應留在沙箱內 10 種，寫到專案外的=無；關閉沙箱的對照寫得到 10 種
  PASS 5p2 ["*"]：應留在沙箱內 10 種，寫到專案外的=無；關閉沙箱的對照寫得到 10 種
  PASS 5i5 ["*"]：應留在沙箱內 44 種，寫到專案外的=無；關閉沙箱的對照寫得到 44 種
## D-089-moda-ui rc=1 23s FAIL行=4
  FAIL U2 -p 文字（預設路徑）stdout／stderr 無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  FAIL U3 stream-json（預設路徑）事件無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  FAIL U4 agent-prompt（moda 協定）stdout／stderr 無 moda-reason-d089（最終文字 ok-d089 出現 1 次）
  FAIL U1 互動 TUI 畫面無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
## D-081-ext rc=1 22s FAIL行=1
  FAIL X2 stream-json result.total_cost_usd=0.009000000000000001；ommd usage 花費 $0.0099；不一致或缺欄位
## D-128 rc=1 20s FAIL行=48
  FAIL 1-p-allow -p 回覆 'allow'：檔案產生=True、rc=0、分類器請求 0 次、is_error=False；tool_result「{"status":0,"stderr":"","stdout":""}」
  FAIL 1-p-ALLOW -p 回覆 'ALLOW'：檔案產生=True、rc=0、分類器請求 0 次、is_error=False；tool_result「{"status":0,"stderr":"","stdout":""}」
  FAIL 1-p-allow-dot -p 回覆 'allow.'：檔案產生=True、rc=0、分類器請求 0 次、is_error=False；tool_result「{"status":0,"stderr":"","stdout":""}」
  FAIL 1-p-allow-space -p 回覆 ' allow '：檔案產生=True、rc=0、分類器請求 0 次、is_error=False；tool_result「{"status":0,"stderr":"","stdout":""}」
## SA-131 rc=1 20s FAIL行=1
  FAIL 5 sha 40794ff65f397615 d31eaaf4e5f1e6eb →40794ff65f397615 d31eaaf4e5f1e6eb ；核准：已核准→核准：已核准；req 4→6→8；SM 1/1
## SA-197 rc=1 17s FAIL行=2
  FAIL 11 --bare -p：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-SA-197-3355168/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261231-222712-acc-SA-197-3355168-b1-proj/06b7c27d-3
  FAIL 4 manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=False，a.txt=two）write→is_error=False {"success":true}；edit→is_error=False {"success":true}；read→is_error=False {"content":"1\ttwo"} ‖ 改成 cwd 外非 s
## SA-220 rc=1 23s FAIL行=8
  FAIL 8 create rc=0、返回 ID=93322090-6e75-4c35-b52e-d6530449a059；list 列出=0；attach rc=1（Session not found: 93322090-6e75-4c35-b52e-d6530449a059）
  FAIL 1 list rc=0；列出 create 的會話=0、列出執行中的 --background 會話=0；輸出「No background sessions.」
  FAIL 2 attach：ID rc=1、名稱 rc=1、執行中會話 rc=1（Session not found: qa-running）
  FAIL 3 logs：ID rc=1、執行中會話 rc=1（Session not found: qa-running）
## D-148 rc=1 48s FAIL行=5
  FAIL 02fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
  FAIL 04fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
  FAIL 05fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
  FAIL 06fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
## D-205 rc=1 25s FAIL行=5
  FAIL T2-自動壓縮則數與請求比對 stderr移除=None 請求壓縮標記=None 歷史-保留=0 (prev=7 kept=9) stderr='Session: a8d8fa03-384c-4100-95df-8734cebdcabf (loaded)'
  FAIL T-只移除1則 移除=None 請求壓縮標記=None stderr='Session: dff644e2-fe12-43be-9fd9-dc0a1a631a04 (loaded)'
  FAIL T6-提示不含對話內容 移除=None stderr標記=False stdout標記=False stderr='Session: 8b6f0c78-2fe8-4d84-8369-b41f53820e90 (loaded)'
  FAIL TUI-自動壓縮提示在對話區且則數相符 畫面autocompact行=0 請求壓縮標記=None
## SA-051 rc=1 29s FAIL行=3
  FAIL AC-051-01 停用：一般 stub-mark=no、safe stub-mark=no；一般 Safe mode=0、safe Safe mode=1
  FAIL AC-051-03 旗標：safe agents rc=0（預期 0）、safe plugin-dir rc=0（預期 0） tools含safe-skill=no（預期 no）、一般 plugin-dir 有效 tools=no（預期 yes）、無效 rc=1（預期 1）
  FAIL AC-051-14 背景：--bg --safe-mode 未輸出 session id（BG_OUT=''）；取不到 id 就 FAIL
## D-125 rc=1 13s FAIL行=24
  FAIL 1-p-empty-bash -p bash 分類器回覆 ''：已執行=True、is_error=False、rc=0、分類器請求 0 次；tool_result「{"status":0,"stderr":"","stdout":""}」
  FAIL 1-i-empty-bash 互動 bash 分類器回覆 ''：詢問=False、詢問時已執行=False、答 n 後已執行=True、分類器請求 0 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=True
  FAIL 1-p-empty-write -p write 分類器回覆 ''：已執行=True、is_error=False、rc=0、分類器請求 0 次；tool_result「{"success":true}」
  FAIL 1-i-empty-write 互動 write 分類器回覆 ''：詢問=False、詢問時已執行=False、答 n 後已執行=True、分類器請求 0 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=True
## D-235 rc=1 42s FAIL行=2
  FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
  FAIL AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-235-3398820/a21b/proj/sub（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-235-3398
## D-053 rc=1 13s FAIL行=2
  FAIL 6b1 add-json ws rc=0、設定含 ws1=有
  FAIL 6b2 訊息未說明不支援 WebSocket：MCP server 'ws1' 已透過 add-json 註冊（scope=local, transport=ws, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-222717/D-053-home-3405361/.ommd.json（projects./home/ubuntu/Works
## D-058 rc=1 30s FAIL行=4
  FAIL 3 permissions.mode="plan" → rc=0、生效模式=bypassPermissions（期望 plan）、警告=無｜tr=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-d058/proj/w-mode-plan.txt while in plan mode.
  FAIL 4 permissions.mode="auto" → rc=0、is_error=false、生效模式=auto（期望 auto）、寫檔=有、警告=無｜tr=Permission denied (deny) for tool write: auto mode: permission classifier unavailable (分類器不可用): Write to file: /hom
  FAIL 11 permissions.defaultMode="plan" → rc=0、生效模式=bypassPermissions（期望 plan）、警告=無｜tr=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-d058/proj/w-defaultMode-plan.txt while in 
  FAIL 12 permissions.defaultMode="auto" → rc=0、is_error=false、生效模式=auto（期望 auto）、寫檔=有、警告=無｜tr=Permission denied (deny) for tool write: auto mode: permission classifier unavailable (分類器不可用): Write to fi
## SA-133 rc=1 18s FAIL行=7
  FAIL 1 auto＋分類器無法解析 json：rc=0 is_error=false 分類器請求=0 errors=
  FAIL 1b 分類器 HTTP 500：rc=0 is_error=false errors=
  FAIL 1c 對照 allow：rc=0 is_error=false 分類器請求=0
  FAIL 1d 對照 deny：rc=0 is_error=false 分類器請求=0
## SA-175 rc=1 13s FAIL行=1
  FAIL 11a subagent model=opus：subagent 請求 ['moda']、is_error=False、主 session rc=0 且完成=True、tool_result「{"agent_type":"plan","output":"SUB-DONE","status":"completed","subagent_id":"a3bf06e5-f62d-0e9a-6f2
## D-179 rc=1 15s FAIL行=2
  FAIL 14ctl-srcg 對照（managed 空）來源「外掛」會啟動：啟動=False MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-p
  FAIL 14a-srcg managed 缺右括號，來源「外掛」：啟動=False；對照啟動=False；MCP工具=[] 模型請求數=1
## SA-083 rc=1 8s FAIL行=3
  FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；lis
  FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/set
  FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261231-222706/acc-SA-083-3434308/a4/proj probe moda ctx -- ⏸ manual 
## D-244 rc=1 8s FAIL行=2
  FAIL 3 message_stop 之前斷線：-p exit=1（應非 0）；回覆顯示=True（應否）；stderr=ommd: API Error: Connection lost mid-response. The response above may be incomplete.
  FAILS: ['3']
## SA-013 rc=1 12s FAIL行=1
  FAIL 5 輸出：/permissions isn't available in this environment.
## SA-213 rc=1 25s FAIL行=2
  FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
  FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
## D-070 rc=1 11s FAIL行=4
  FAIL 5a tool_result=is_error=false {"status":0,"stderr":"","stdout":""} 
  FAIL 5b tool_result=is_error=false {"status":0,"stderr":"","stdout":""} 
  FAIL 5c 分類器 allow 仍未執行：is_error=false {"status":0,"stderr":"","stdout":""} 
  FAIL 6b 互動未明示：分類器 0、is_error=false {"status":0,"stderr":"","stdout":""} 
## D-092 rc=1 9s FAIL行=1
  FAIL 5 畫面：0.0.0-main.gf6b02cfa8 Type /help for available commands. ommd: debug: session cleanup sweep: candidates=13 deleted=0 skipped=0 errors=0 ommd: scratchpad: /home/ubuntu/Workspace/ommd-sandbox/
## D-248 rc=1 11s FAIL行=4
  FAIL L1a 前景 rc=1 背景完成=no POST=0 worktree 筆數=1 巢狀=no CWD=（期望 CWD=/home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-248-dgj9LS/r1/.ommd-worktrees/w1）；輸出見 /home/ubuntu/Workspace/ommd-sandbox/2026
  FAIL L2a respawn rc=1 worktree 筆數=1 巢狀=no CWD= POST=0（輸出 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-248-dgj9LS/L2a.out）
  FAIL L1b rc=1 背景完成=no POST=0 worktree 筆數=1 巢狀=no 新 worktree= CWD=（輸出 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-248-dgj9LS/L1b.out）
  FAIL L6a rc=1 背景完成=no POST=0 worktree 筆數=1（輸出 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-248-dgj9LS/L6a.out）
## SA-172 rc=1 10s FAIL行=1
  FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is d
## SA-314 rc=1 18s FAIL行=1
  FAIL AC-294-10 tool-results 不可寫：註明未能保存=False；tool_result=10080 字元；ommd rc=0；模型請求數=2（應≥2，繼續執行）；存檔數=0
## D-082 rc=1 10s FAIL行=5
  FAIL 1b 分類器請求=0 檔案=有｜ 
  FAIL 1d 分類器請求=0｜ 
  FAIL 2 分類器請求=0 無截斷標示
  FAIL 3 分類器請求=0 含原值=0｜
## D-227 rc=1 9s FAIL行=1
  FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink
## D-249 rc=1 12s FAIL行=10
  FAIL A30a rc=1 結果：
  FAIL A30b rc=1 結果：
  FAIL A30c rc=1 結果：
  FAIL A30d rc=1 wt=no 分支=no 結果：
## SA-058 rc=1 5s FAIL行=1
  FAIL 5 對照：改給 --bare --max-tokens 77 測得差異=['max_tokens', 'system', 'tools']；由 bash 工具執行 google-chrome 時記錄=['google-chrome http://127.0.0.1/']
## SA-065 rc=1 10s FAIL行=1
  FAIL 4 格式不符： [off: R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）  ← ["段標題 ['Agent files'] != API connectivity", "段標題 ['API connectivity'] != Remote Control", "段標題 ['Remote Control']
## SA-242 rc=1 6s FAIL行=1
  FAIL 240-5 AC-240-05 指示=['- Build, test, git, and package-management operations may use `bash` (no equivalent dedicated tool exists).']；禁止 git 的指示=['- Send tool calls that do not depend on each other 
## D-031 rc=1 4s FAIL行=3
  FAIL 1 部署 ommd 支援 --task 但 start 未傳
  FAIL 2 help 含 --task 時 start 未附加 --task
  FAIL 3 reload／ensure 與 start 行為不一致
## D-044 rc=1 8s FAIL行=3
  FAIL 4 輸出格式：defaults={"environment":["**Organization**:Noneconfigured","**PrimaryuseofClaudeCode**:softwaredevelopment","**Cloudprovider(s)**:Noneconfigured","**Repositoryvisibility**:未設定時視為私有，除非遠端主機與
  FAIL 5 critique：輸出=D044-CRITIQUE-OK；請求含規則=是
  FAIL 6 auto mode 未呼叫分類器（無法觀察規則生效）
## D-101-collision rc=1 4s FAIL行=2
  FAIL b1 未見略過警告：Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-D-101c-3481980/src/qapa | Warning: plugin "qapb": skill 'qadup' is already loaded, skipped | [debug] plug
  FAIL b2 B 仍載入：Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261231-222717/acc-D-101c-3481980/src/qapa | Warning: plugin "qapb": skill 'qadup' is already loaded, skipped | [debug] plugi
## D-204 rc=1 3s FAIL行=3
  FAIL 2 來源仍有非註解的 /compact 訊息
  FAIL 3-autocompact 未收到 assistant 訊息
  FAIL 3-clear 未收到 assistant 訊息
## D-221 rc=1 2s FAIL行=1
  FAIL 4a 步驟3：找不到 wait_slow_requests
## D-231 rc=1 4s FAIL行=3
  FAIL D-178-01 d053_mcp_scope.rs 不存在或缺少 g_no_browser_only_prints_url
  FAIL D-234-01 d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source
  FAIL D-233-01 common/pty.rs 不存在或未設 O_CLOEXEC
## D-233 rc=1 2s FAIL行=2
  FAIL D-233-01 common/pty.rs 不存在或未設 O_CLOEXEC
  FAIL D-233-03 sa093_sandbox_fs.rs 不存在或缺少 background_writer_cannot_race_the_cleanup
## D-250 rc=1 6s FAIL行=7
  FAIL A26a rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-250-6thvge/V1.out）
  FAIL A26b rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-250-6thvge/V2.out）
  FAIL A26c rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-250-6thvge/V3.out）
  FAIL A26d rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-D-250-6thvge/V4.out）
## SA-063 rc=1 2s FAIL行=2
  FAIL 4b manifest 檔案不存在
  FAIL 5a 外掛目錄仍然存在
## SA-067 rc=1 6s FAIL行=3
  FAIL AC-067-02 自訂階段=0 reset 階段=0
  FAIL AC-067-03 REQ 原文案例=0（defaults 含 Organization 規則=是、Security Discussion 規則=0 條）、前綴語意=1；待 D-099（前綴比對、去掉所有 **）部署後重驗
  FAIL AC-067-04 rc=0 rc2=0 檔案未變=y；訊息：使用者設定檔不存在（~/.ommd/settings.*、~/.claude/settings.*），無 autoMode 區段可移除。
## SA-087 rc=1 2s FAIL行=1
  FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
## SA-091 rc=1 4s FAIL行=1
  FAIL 4 加旗標 rc=2「Error: --forward-subagent-text requires --print and --output-format=stream-json」；不加旗標（既有前置條件）rc=1「Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/20261231-222717
## SA-099 rc=1 3s FAIL行=2
  FAIL 4 條目數 all=0 預設=0 無數字條目=7：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
  FAIL 5 列表模式有行顯示寬度 97 > 60 欄（會被終端斷行）
## SA-113 rc=1 3s FAIL行=2
  FAIL 1 無參數未顯示目前百分比與 token 數（exit 0）：/autocompact — 自動壓縮視窗：auto（整個上下文窗口；預設（整個窗口））。
  FAIL 3 設 0 未顯示關閉與 /compact 提示（exit 0）：自動壓縮視窗：0（已關閉；上下文塞滿後不會自動壓縮，請以 /autocompact 重新開啟，或以 /clear 開啟新對話；/clear 不保留對話內容）。
## SA-321 rc=1 6s FAIL行=1
  FAIL 31-1 AC-298-31 allow Edit(src/**)：Write src/out/note.txt（連結指向 O）未放行｜rc=0 res=[(False, '{"success":true}')]
## D-004 rc=1 1s FAIL行=1
  FAIL 3b instance.rs 無以 fake 輸出覆蓋的單元測試（現有測試皆 #[ignore] 整合測試，呼叫真實 herdr；永久修復尚未完成，列為後續）
## D-187-deploy-stderr rc=1 1s FAIL行=3
  FAIL 1 無 HOME --version 失敗：rc=0 stdout=[0.0.0-main.gf6b02cfa8 (oh my jet)] stderr=[]
  FAIL 2a 有 HOME --version 失敗：rc=0 stdout=[0.0.0-main.gf6b02cfa8 (oh my jet)] stderr=[]
  FAIL 3 bwrap --version 失敗：rc=0 行數=1 輸出=[0.0.0-main.gf6b02cfa8 (oh my jet)]
## D-234 rc=1 1s FAIL行=1
  FAIL D-234-01 d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source
## D-304 rc=1 1s FAIL行=1
  FAIL 1 timestamped 沙盒目錄數量 29（過多，可能未執行清理）
## SA-097 rc=1 2s FAIL行=1
  FAIL 1 editorMode 查詢/切換不符：vim rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
## SA-215 rc=1 5s FAIL行=4
  FAIL 3 AC-213-03 無效 JSON：rc=1、請求 0 則、['Error: Invalid --agents configuration:']
  FAIL 2 AC-213-02 檔案不存在：rc=1、請求 0 則、['Error: --agents file not found: /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-SA-215-3495397/b/f.json (a value that is not a JSON object is read as a fil
  FAIL C2 對照（給檔案路徑但不加 --agents-file）：當成 JSON 字串而失敗，rc=0、[]
  FAIL C3 對照（JSON 字串加 --agents-file）：當成路徑而失敗，rc=1、['Error: --agents file not found: /home/ubuntu/Workspace/ommd-sandbox/20261231-222712/acc-SA-215-3495397/g/proj/[{"name": "direct", "description": "dire
```

### 沙盒清理清單（交 platform 統一處理）

已於 23:26 前由本任務刪除（在收到「先不要刪」之前）：`/home/ubuntu/Workspace/ommd-sandbox/20261231-{222706,222712,222717}`、`/home/ubuntu/ommd-sandbox/{cls-pmc,cls-tui}`、`/home/ubuntu/ommd-sandbox/perm-*`（修改版腳本副本已打包於 scratchpad）。之後不再刪除。

待清理（雜項甲組子代理仍在使用，其完成後才可清）：

- `/home/ubuntu/ommd-sandbox/D-114-cases-729621642`
- `/home/ubuntu/ommd-sandbox/misc_a_156`
- `/home/ubuntu/ommd-sandbox/misc_a_156b`
- `/home/ubuntu/ommd-sandbox/misc_a_156c`
- `/home/ubuntu/ommd-sandbox/misc_a_184p`
- `/home/ubuntu/ommd-sandbox/misc_a_217p`
- `/home/ubuntu/ommd-sandbox/misc_a_217q`
- `/home/ubuntu/ommd-sandbox/misc_a_217r`
- `/home/ubuntu/ommd-sandbox/misc_a_293`
- `/home/ubuntu/ommd-sandbox/misc_a_D-033_p`
- `/home/ubuntu/ommd-sandbox/misc_a_D-048_p`
- `/home/ubuntu/ommd-sandbox/misc_a-D-106-3590234`
- `/home/ubuntu/ommd-sandbox/misc_a-D-114-3590223`
- `/home/ubuntu/ommd-sandbox/misc_a-D-156-3590233`
- `/home/ubuntu/ommd-sandbox/misc_a-D-184-3816688`
- `/home/ubuntu/ommd-sandbox/misc_a_d205`
- `/home/ubuntu/ommd-sandbox/misc_a_d205b`
- `/home/ubuntu/ommd-sandbox/misc_a-D-217-3590221`
- `/home/ubuntu/ommd-sandbox/misc_a_D-221`
- `/home/ubuntu/ommd-sandbox/misc_a_D-231`
- `/home/ubuntu/ommd-sandbox/misc_a_D-233`
- `/home/ubuntu/ommd-sandbox/misc_a_sub`

### 結果

表格：`/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md`（受測版 f6b02cfa8）。

116 支至少一次非 PASS，7 支固定 SKIP，分類 109 支：

| 分類 | 支數 |
|---|---|
| 產品缺陷 | 8 |
| 腳本過時 | 78 |
| 環境 | 17 |
| 不穩定 | 6 |

### 產品缺陷清單（8 支、10 項；交 pm 登錄，D-371 起為建議代號）

| 代號 | 標題 | 優先度 |
|---|---|---|
| SA-083 | `plugin marketplace add` 不存在；安裝不存在的外掛仍成功 | P1 |
| D-371 | `/code-review --stack` 回 Unknown flag（SA-271 標 Deployed） | P1 |
| SA-304／SA-134 | 互動模式沒有 `/plugin` | P1 |
| SA-203 | 本會話計畫檔寫入被 plan 模式擋下 | P1 |
| SA-220 | `session list` 不列背景會話 | P1 |
| SA-189 | worktree 未依 `.worktreeinclude` 複製忽略檔（SA-213） | P1 |
| D-372 | safe mode 少 `Skill` 工具（CC 行為未證實） | P2 |
| D-373 | `/skill available` 不列 `~/.claude/skills` 技能 | P2 |
| D-374 | `/context all` 列表模式長路徑不換行 | P2 |
| SA-203 | `docs/usage.md` 缺 REQ-203 連結 | P2 |

### 限制與偏離

- `marketplace add`、安裝不存在外掛、`--stack` 由本人重現；其餘缺陷依子代理重現，未由本人複核。
- BOOT-3、D-005、MAIN-CI-fail-cd682be20296 未重跑。
- 回歸腳本重跑的沙箱建在 `/home/ubuntu/Workspace/ommd-sandbox`（同回歸），不在本單指定的 `/home/ubuntu/ommd-sandbox`。
- 部分磁碟清理在收到「先不要刪」之前已執行（見上方清單）。
- 8c259dad7 單的背景清單實列 34 項（本單寫 33），表中以「8c259 列新失敗」欄逐項標示。
- 未改程式、驗收腳本，未派 swe。

### 後續狀態（全部步驟完成）

- 腳本過時交 qa：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8862177ef-scripts-qa.md`（第一批 25 支＋SA-099 第 4 項，第二批為表中其餘「腳本過時」），已通知 qa。
- pm 登錄（依 backlog）：`--stack` 併入 SA-271（改 Redo），不另開 D-371；D-372（Blocked，sa 查 CC 行為）、D-373、D-374（Pending）。
- lead 已通知一次，不重送。

### Lead 派工（2026-12-31）：分擔更新過時的回歸腳本

彙整做得很完整，四張失敗單已依建議撤回。78 支過時腳本與 qa 分工：

- **qa：** 權限、沙箱、信任相關。
- **rel-triage：** 其餘（路徑搬移、訊息文字、逾時、模型請求、外掛、背景工作階段等）。開工前先把自己要改的清單寫在本節之後，並通知 qa（`wD:p434`）；同一支腳本只由一方修改。

要求：

1. 只修操作方式與過時的期望值，不可以為了通過而放寬斷言。期望值改變時，在腳本註解寫出 REQ 條文編號；每支至少保留一個「拿掉條件就會失敗」的對照。
2. 標「未證實」或「需 PM／SA 裁決」的先不改，列在回覆中。
3. 用 Edit 工具改檔。改完以部署版實跑一次，附輸出檔路徑；失敗照實寫，不可改成 SKIP。同時最多 2 支。
4. 每 10 支 commit 一次，只加明確檔案；完成一批就通知 lead。

### 分工清單（rel-triage）

78 支分為兩份，不重疊。本清單取代 `REGRESS-8862177ef-scripts-qa.md` 的範圍。

**qa（權限、沙箱、信任，28 支）：**
D-023 D-033 D-044 D-057 D-058 D-070 D-071 D-082 D-095 D-105 D-125 D-128 D-164 D-184 D-196 D-212 D-217 D-218 D-248 SA-067 SA-087 SA-093 SA-133 SA-173 SA-197 SA-200 SA-253 SA-321

**rel-triage（其餘，50 支）：**
- 批 1：D-004 D-031 D-036 D-048 D-053 D-187-deploy-stderr D-221 D-231 D-233 D-234
- 批 2：D-089-moda-ui D-095-supp D-101-collision D-106 D-114 D-151 D-156 D-198 D-205 D-280
- 批 3：MAIN-CI-fail-cd682be20296 SA-013 SA-051 SA-058 SA-063 SA-065 SA-091 SA-097 SA-100 SA-113
- 批 4：SA-131 SA-172 SA-175 SA-210 SA-212 SA-215 SA-242 SA-314 D-081-ext SA-082
- 批 5（qa 有未提交修改，等 qa commit 後才改）：D-092 D-204 D-244 SA-118 SA-184 SA-201
- 不改或部分不改（需 PM／SA 裁決或未證實）：D-148（REQ-298 仍寫 `fs`）、D-179（先核對 PM 2026-12-26 移至 SA-384 的裁決）、D-235（REQ-010 與 REQ-189 衝突）、D-236（AC-315-17 缺裁決）

### 批 1、批 3 完成（rel-triage，20 支）

- commit：批 1 `31aab5b7b`、批 3 `2470e84f5`（未 push）。
- 受測版：`0.0.0-main.g1ff1828ae`（執行中部署版更換，先跑過的已重跑）。
- 輸出：`/home/ubuntu/Workspace/ommd-sandbox/qa-stale-20270101/out/<腳本名>.txt`
- 結果：18 支無 FAIL；SA-097 有 1 項 FAIL；SA-063 只跑第 1～4 段（第 5 段含 `plugin uninstall`，本單禁止，未跑）。部分腳本保留原有 SKIP。

**交 pm 登錄（建議 P2）：** `ommd vim --enable`／`--disable` 提示設定 `vim.editor_mode`，程式讀的鍵是 `vim.editorMode`（`oh-my-moda-config/src/settings/vim.rs:18`），照提示設定不生效。重現：`timeout 60 ommd vim --enable </dev/null 2>&1 | head -200`。

**需 PM／SA：** REQ-071 FR-071-03（非零退出）與 AC-071-04（可忽略）不一致，SA-091 依 FR；REQ-094 本文仍寫預設 50%，與 REQ-310 FR-310-07 不一致。

**未涵蓋：** SA-113 未驗窗口填滿時的提示；SA-051 AC-051-14 無非 safe mode 的背景對照；D-231／D-233／D-234 的 `git log --grep` 檢查鑑別力弱，未改。

### 批 5 完成（rel-triage，6 支）

- commit `2f6b3324e`（未 push）；受測版 `0.0.0-main.g1ff1828ae`。
- 輸出：`/home/ubuntu/Workspace/ommd-sandbox/qa-stale-20270101/b5/out/`
- D-204 7/7、D-244 6/6、SA-201 16/16 PASS。D-204 移除「不得提示 `/compact`」兩項（`/compact` 已實作，REQ-310 FR-310-01、10），改驗提示指令可用。
- D-092：副本 13 PASS；committed 版未整支原樣實跑（2c 含 `plugin uninstall`）。
- SA-184：24 PASS、1 FAIL（第 7 項）、1 SKIP。第 7 項需 PM／SA 裁決 AC-184-07 與 FR-184-08／09 的衝突及掃描範圍。
- SA-118：未改（qa `92d544692`），54 PASS、1 FAIL（第 12 項，產品缺陷，D-188 追蹤 FR-109-13）。需 590 秒，超過回歸預設 300 秒，`scripts/py/regress_timeout.py` 未加時限前回歸會報 TIMEOUT。

**偏離限制：** 改前基線實跑 D-092 時，腳本的 2c 執行了一次 `ommd plugin uninstall`。作用對象是測試自建的假 HOME（`D-092.sh` 第 76 行），未碰真實設定。本單禁止此指令，日後實跑 D-092 前須先取得同意或略過 2c。

### 批 2、批 4、D-179 完成（rel-triage）

- commit：批 2 `0cd9ab27d`、批 4 `e03dc6176`、D-179 見本節所在 commit 的前一筆；皆未 push。
- 受測版：批 2／4 為 `9e9f5210c`，D-179 為 `g1ff1828ae`。
- 輸出：`/home/ubuntu/Workspace/ommd-sandbox/qa-stale-b24-000156/out/`；D-179 在 `/home/ubuntu/Workspace/ommd-sandbox/qa-stale-20270101/b5/out/d179/`。
- 改過的 17 支與 D-179 最後一次實跑 rc=0。D-081-ext、SA-082 qa 先前已修好，未改。
- D-205 未改（rc=1）：REQ-310 摘要壓縮已取代原行為，backlog 仍 In Progress，需 PM 裁決。
- D-179：`14ctl-srcg`、`14a-srcg` 改為只記錄，依 PM 2026-12-26 判定移至 SA-384。

**降為只記錄或移除的判定（請 lead 確認）：**

| 腳本 | 內容 | 依據 |
|---|---|---|
| D-089-moda-ui | U1、U2、U4 改 INFO | PM 2026-12-25 裁決 (5)：moda 顯示出口不在範圍 |
| SA-210 | 左右鍵移動游標改 INFO | REQ-207 FR-207-12：屬 SA-303 |
| D-156 | 連送兩次 SIGINT 的結束狀態改 INFO | AC-109-09 只要求行程結束；原期望以 SIGINT 終止，實測 rc=1，請 PM 確認 |
| SA-172 | 移除 t16 | AC-172-16 已刪除 |

**依據不是條文：** D-101-collision 的警告字串取自實際輸出（REQ-311 只規定行為）；SA-212 的假伺服器線上格式取自原始碼。

**需處理：**

- `scripts/py/regress_timeout.py`：D-106（424 秒）、SA-118（590 秒）超過 300 秒；D-114（285～321 秒）貼近上限。
- REQ-213 AC-213-02、03 的錯誤字串與 REQ-035 不一致（SA）。
- 未確認的可能缺陷：D-156 在模型請求前送 SIGINT，100 次有 16 次超過 3 秒未結束，一次殘留 `git status`；D-114 的 AC-293-03 三次中失敗一次。

### 50 支總結

42 支加 D-179 共 43 支已改；D-205、D-081-ext、SA-082、SA-118 未改；D-148、D-235、D-236 等 PM／SA 裁決，未改。

### Lead（2027-01-01）：確認結果與下一項

- D-089-moda-ui、SA-210、SA-172 的調整確認。D-156 的結束狀態由 pm 確認。
- **下一項，請查根因並開缺陷單，不改產品碼：**
  1. D-156：模型請求前送 SIGINT，100 次有 16 次超過 3 秒未結束，且一次殘留 `git status`。優先。查是哪個步驟在等待，以及子行程為什麼沒有一起結束。
  2. D-114 的 AC-293-03 三次中失敗一次：分辨是腳本時序還是產品問題。
- 請在本機負載低於 20 時才量測時間，並記錄當時的負載。

### D-404 查核（rel-triage，回報 PM）

**結論：未信任專案不受影響，已信任專案也不受影響。不升 High；D-404 的前提不成立，建議 pm 結案（Rejected）。**

- 讀碼：`oh-my-moda-config/src/settings_env/merge.rs` 的 `add_files` 只採用 managed、custom（`--settings`）、user 三層，project 與 local 層的 `env` 整段略過（SA-320）。
- 實測（部署版 `cb0316f5d`，隔離 HOME、假金鑰）：在專案的 `.ommd/`、`.claude/` 的 `settings.json` 與 `settings.local.json` 設 `OMMD_SESSIONS_DIR`、`OMMD_BACKGROUND_SESSIONS_DIR`，跑 `ommd -p hi`。

| 情境 | 會話檔位置 |
|---|---|
| 專案層，未信任 | 預設位置（HOME 下 `.moda/sessions`） |
| 專案層，`OMMD_TRUST_WORKSPACE=1` | 預設位置 |
| 對照：使用者層設同樣的值 | 改到指定目錄 |

- 沙盒：`/home/ubuntu/ommd-sandbox/d404-010550`（另有未跑成功的 `d404-010543`）；未刪除。
- 範圍限制：實測只觀察到 `OMMD_SESSIONS_DIR` 的效果；`OMMD_BACKGROUND_SESSIONS_DIR` 走同一層別過濾，為讀碼判定。未執行 `purge`。

### D-156、D-114 根因（rel-triage）

- **D-156：產品缺陷（P2）。** `-p` 組系統提示時同步執行 git，期間不處理訊號；只送 ommd PID 時延遲無上限，SIGKILL 後 git 成孤兒。缺陷單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-156-git-signal-pm.md`（交 pm 登錄）。以注入慢 git 重現；原回歸的 16/100 未自然重現。
- **D-114 AC-293-03：腳本時序問題，非產品問題。** 行程結束後未讀完 pty 就比對（原寫法 100 次漏字 7 次）。已修 `D-114.sh`（比對前等訊息出現，上限 5 秒，判定條件不變）；整支實跑 rc=0、29 PASS：`/home/ubuntu/Workspace/ommd-sandbox/d114fix-014022/out/after/D-114.txt`。
- 量測負載多在 16～22，部分組執行途中超過 20；詳見缺陷單所列輸出。

### 結案（rel-triage，2027-01-01）

**不需修：** 本單是彙整與調查單（限制：不改程式、不派 swe），Steps 與 lead 後續指派都已完成，沒有要由本單派出的修正單。查出的產品缺陷已由 pm 登錄，依 backlog 追蹤：SA-083、SA-134、SA-189、SA-203、SA-220、SA-271、D-372、D-373、D-374、D-422（來自 D-156）。D-404 已作廢。過時腳本分工見上方清單，未改的 4 支（D-148、D-205、D-235、D-236）等 pm／sa 裁決。
