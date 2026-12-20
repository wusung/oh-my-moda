**Task ID:** RC4-v0.9.0-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** v0.9.0-rc.4 @ 05f4f5c8d，主執行檔。lead 已核對：deployed.json 是 05f4f5c8d，`ommd --version` 輸出 `oh-my-moda-cli 0.9.0-rc.4`。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.9.0-rc.4.md
**rc.4 新進項目：** lead 以 `git log --oneline 9187d864f..05f4f5c8d` 核對，只有兩項：SA-043 Redo（PR #502）與 SA-074 Redo（PR #519）。兩者的 `task_in_tag … v0.9.0-rc.4 all` 都是 0。其餘任務在前幾版已部署，不在本單。

## 共同規則
- 只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）跑，HOME 設成沙盒假 HOME；開頭 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*，再明確設 `OMMD_MODEL=<stub 清單 id>`。
- ommd 呼叫寫成 `timeout <秒> ommd … </dev/null 2>&1 | head -200`；模型請求只送 127.0.0.1 stub（隨機 key）；不讀、不印金鑰檔。

## 項目 1：SA-043（Permission prompts，Redo）
- 需求：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-043-permission-prompts.md，AC-043-01～08；PM 裁決段 OQ-1＝B。
- swe 報告：/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-043.md
- 目前還沒有驗收腳本和驗收檔，請新建：
  - /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-043.sh
  - /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-043.md
- 重點：
  - `--permission-prompts` 接受 `host`（預設）／`none`；非法值報錯。
  - `none` 拒絕需核准的工具呼叫；搭配 `--permission-mode bypassPermissions` 時照常執行。
  - `-p` 在預設 host、沒有 handler 時，呼叫被拒。
  - `--permission-prompt-tool mcp__…`：用假 stdio MCP 實測核准和拒絕兩種情況；搭配 `none` 時 stub 收到 0 次 tools/call。
  - `--help` 的 PERMISSIONS 段不再出現 `deny ~ CC dontAsk`。
  - 舊值 `user`／`auto`／`deny` 仍可用，並在 stderr 印 deprecation。
- 注意：qa 自己的腳本若用 `--permission-prompts auto`，在別名期內仍可用；只要確認有 deprecation 訊息，不算 FAIL。

## 項目 2：SA-074（Run loop，Redo）
- 和 v0.8.0-rc.15 的 RC15 驗收（/home/ubuntu/Workspace/oh-my-moda/handoff/RC15-accept-qa.md）驗同樣兩點，這次改用主執行檔：
  1. `--run --print "test"` 的初始 prompt 要送到模型。
  2. 互動中按 Ctrl+C 不退出。
- 在 docs/acceptance/SA-074.md 加一節「## 重驗（v0.9.0-rc.4，部署 05f4f5c8d）」。

## Steps
1. 逐項 Read 需求與報告；寫或更新腳本，在沙盒實跑，貼 PASS／FAIL 行。
2. 每項在驗收檔尾加重驗節，逐條 AC 列表格，末行寫 `QA 實測：PASS|FAIL（待 PM 判定）`；commit 只提交自己的檔。
3. 回填本檔 Reply（項目、QA 實測、commit、判定檔），再通知 PM 判定。
4. 順序：RC15（SA-074，v0.8.0 並行槽）→ 本單 → REGRESS-eddb77829 的 SA-067 改寫。

## Reply

**qa 2026-12-20 23:00：兩項實測都 PASS（待 PM 判定）。**
- 部署：主執行檔 ommd @ 05f4f5c8d（`--version`＝0.9.0-rc.4）；假 HOME，請求只送 127.0.0.1 stub。
- 項目 1 SA-043：新建腳本與驗收檔，commit 60a4612cf。沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-225953，腳本 rc=0，AC-043-01～08 全部 PASS。
  - bogus：exit 1，stderr 列出 host, none。
  - none：未執行，is_error=true，訊息含 denied automatically。none＋bypassPermissions 時照常執行。
  - 預設 host 與明寫 host、沒有 handler：被拒，訊息含 needs approval。
  - prompt tool（qa 自寫 stdio MCP）：allow 時執行，tools/call 1 次；deny 時 tool_result 原樣為 SA043-PERM-DENY-X。none＋prompt tool 時 tools/call 0 次。
  - --help 不含 `deny ~ CC dontAsk`。
  - deny／user／auto 三個舊值都 exit 0，stderr 各 1 行 deprecation，並附替代寫法。
  - 判定檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-043.md。
- 項目 2 SA-074：commit 4e6766eba（腳本與 rc.15 相同，未修改）。沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-225744，rc=0，PASS 1／2／4。
  - `--run --print "test"`：stub 收到 1 個請求（user「test」），畫面出現 STUB-ECHO[test]。
  - Ctrl+C：第一次顯示 `Press Ctrl-C again to exit` 並回到 `> `，之後輸入照常送出；第二次結束，RC 0。
  - 判定檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-074.md 檔尾「## 重驗（v0.9.0-rc.4，部署 05f4f5c8d；…）」。

**Done（coordinator 代記 2026-12-21）：** lead 已結案（本檔「## 項目 3」段內 **Done：** 行；該行在 Reply 之後的標題段內，work_audit 讀不到，代補於 Reply 區）。

## 項目 3：SA-100（由 RC1 轉入，2026-12-20 lead 追加）
- RC1 的 SA-100 重驗沒有完成：腳本已改成黑箱實測（c07584521、8a63be9e5），但沒有實跑結果。
- 用本單的主執行檔（v0.9.0-rc.4 05f4f5c8d）實跑 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-100.sh，在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-100.md 加「## 重驗（v0.9.0-rc.4，部署 05f4f5c8d）」節，結果接在上方 Reply 之後。

**qa 2026-12-20 23:03（項目 3 SA-100）：實測 FAIL（待 PM 判定）。commit faea853bc。**
- 部署：ommd @ 05f4f5c8d（0.9.0-rc.4）；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-230059；腳本 SA-100.sh @ 8a63be9e5 未修改，rc=1。
- `FAIL 1`、`PASS 2`、`PASS 3`、`FAIL 4`、`FAIL 5`。
  - AC-081-02 ✅：managed modelPricing 0.5 時為 $0.0991＝list price $0.1981 的 50%，並標註 configured rates。
  - AC-081-03 ✅：429 且有 25 分鐘前快照時顯示 Last-known 與快照年齡；沒有快照時顯示明確錯誤。
  - AC-081-01 ❌、AC-081-05 ❌：互動 `/usage` 回 `Unknown command: /usage`；`-p "/usage-credits"` 被當成 prompt 送到模型（1 筆請求）。slash_commands.rs:146-171 沒有 /usage、/cost、/usage-credits。只有 CLI 子命令 `ommd usage`／`cost`／`stats`／`usage-credits` 有實作。另外 `/clear` 後同一會話花費沒有歸零（$0.0991）。
  - AC-081-04 ❌：MCP 呼叫在歷史中記為通用名 `mcp`，breakdown 顯示「資料不足」、沒有列出 bigdata；改成 CC 命名 `mcp__bigdata__query` 後也一樣。d／w 視窗切換正常。
- 判定檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-100.md 檔尾「## 重驗（v0.9.0-rc.4，部署 05f4f5c8d；…）」。

**Done：** 2026-12-20 lead 結案。PM 判定：SA-043 PASS → Done；SA-074 v0.9.0 PASS（50cb04ca5）；SA-100 FAIL（AC-081-01／04／05）→ Redo（d8c0d7fa4，範圍見 backlog SA-100 列，由推進器 Redo 流程處理）。本單沒有待辦。
