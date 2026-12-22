**Task ID:** RC1-v0.9.0-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ eddb77829（v0.9.0-rc.1；lead 已核對 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json`＝eddb77829，`ommd --version`＝0.9.0-rc.1）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.9.0-rc.1.md（release/v0.9.0 @ eddb778；cut main 69ad4f6＋cherry-pick D-076-backport 5aecc7f＋revert 8c2e6d9 D-023）
**backlog：** lead 已把下列 39 項標 Deployed（commit 364a2af1c）。

## 共同規則
- 只驗部署版 eddb77829。每個 ommd 呼叫都寫成 `timeout <秒> ommd … </dev/null 2>&1 | head -200`（互動模式用 PTY，同樣加 timeout），只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）跑；HOME 設為沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*。
- 自 D-064 起未設模型不送請求：每個需要模型的呼叫都要明確設 `OMMD_MODEL=<stub 清單中的 id>`。
- 模型請求一律送 127.0.0.1 stub（隨機 key，stub 記錄請求）；不讀、不印金鑰檔。
- AC 以 backlog 該列與該列引用的 REQ／驗收檔為準。`docs/acceptance/<ID>.md` 已存在者：檔尾加「## 重驗（v0.9.0-rc.1，部署 eddb77829）」節；不存在者新建。腳本放 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`。逐條 AC 列表格，末行 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 要相同（只比 hash）。
- 每項驗完就 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」；在本單 Reply 表格記 hash，並通知 PM（wD:pW）判定。項目多，依下列順序做，每做完 5 項更新一次 Reply。

## 項目（依優先序）
1. **High（先做）：** D-030、D-052、D-063、D-066、D-076、SA-202、SA-209-swe-ommd-edit-failure-defect、SA-221
2. **P0／P1：** SA-249、SA-253、SA-254、SA-261、SA-294
3. **Medium：** D-008、D-021、D-039、D-043、D-044、D-045、D-050、D-053、SA-013、SA-016、SA-039、SA-064、SA-096、SA-100、SA-104、SA-117、SA-124、SA-130、SA-131、SA-133、SA-134、SA-142
4. **Low／P2：** D-009、SA-251、SA-252、SA-267

**特別說明：**
- D-076 是出版載具（只改測試）：驗法＝`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 5aecc7f85` 只動測試檔，且 CI run 50612565003 為 success；不需跑 ommd。
- SA-130／SA-131 的實作是以 SA-121／SA-122 的 Task ID 合入（PR #388／#389），依 SA-130／SA-131 的 REQ 驗收。
- D-039 為測試隔離缺陷：以 `cargo test` 不可在本機跑為原則，改以 CI run 50612565003 的 `tool::todo::tests` 結果＋原始碼（不再用全域 env）為證。

**已知干擾（不在本單，觀察到記疑點、不要判）：** D-070（`--permission-prompts auto` 仍走分類器）、D-073（`-p` 一律印 tool calls denied 提示）、D-074（子流程空模型名）。

**不要做：** 不改程式碼、不改 backlog、不判 Done（由 PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply

| 項目 | QA 實測 | commit | 判定檔 |
|---|---|---|---|
| D-030 | PASS | 358759117 | oh-my-moda/docs/acceptance/D-030.md（## 重驗） |
| D-008 | PASS | 41d9a2fd4 | oh-my-moda/docs/acceptance/D-008.md（## 重驗；另送 triage：--resume 續接把前輪 assistant 回覆併入單一 user 訊息） |
| D-021 | PASS | 20b9affc0 | oh-my-moda/docs/acceptance/D-021.md（## 重驗；疑點：PR #412 windows-build 失敗） |
| D-009 | PASS | 11a36a524 | oh-my-moda/docs/acceptance/D-009.md（## 重驗） |
| D-039 | PASS | cd916ffdc | oh-my-moda/docs/acceptance/D-039.md（新建；依 CI run 50612565003＋原始碼） |
| D-076 | PASS | a389fc517 | oh-my-moda/docs/acceptance/D-076.md（新建；PM 已判 PASS 8dadfac9e） |
| D-066 | FAIL | f54387045 | oh-my-moda/docs/acceptance/D-066.md（新建；#4 permissions.additionalDirectories 不生效，block.rs:152 只讀頂層；已送 triage） |
| SA-209-swe-ommd-edit-failure-defect | FAIL | 91b5ec153 | oh-my-moda/docs/acceptance/SA-209-swe-ommd-edit-failure-defect.md（## 重驗；2-2 BOM 寫回遺失、2-4 old_string 含 \r\n 回歸 String not found；已送 triage） |
| SA-202 | PASS | d4b8bd353 | oh-my-moda/docs/acceptance/SA-202.md（## 重驗；上輪 ❌ #1/#2/#5/#6 已修） |
| D-052 | PASS | 94f9dbdde | oh-my-moda/docs/acceptance/D-052.md（新建；疑點 user scope 存放位置／mcp add 無 -s 已送 triage） |
| D-063 | PASS | d6ff58c27 | oh-my-moda/docs/acceptance/D-063.md（新建；疑點 --resume 歷史重建同 D-077） |
| SA-221 | PASS | 23820545c | oh-my-moda/docs/acceptance/SA-221.md（## 重驗；上輪 ❌ #2～#5、#9 已修，#9 PTY 實操） |
| SA-249 | PASS | b9fd3a03a | oh-my-moda/docs/acceptance/SA-249.md（## 重驗；改以 stub 記錄的 system prompt 比對） |
| D-043 | PASS | f0e0591e4 | oh-my-moda/docs/acceptance/D-043.md（新建） |
| SA-253 | FAIL | ef58af813 | oh-my-moda/docs/acceptance/SA-253.md（新建；AC-243-03(b) force push 未攔截，僅提示層引導；FR-243-03「必須禁止」是否以提示層達標待 PM 裁決；已送 triage） |
| SA-254 | PASS | fa1204150 | oh-my-moda/docs/acceptance/SA-254.md（新建；疑點：settings deny 訊息回顯完整命令） |
| D-045 | PASS | d372988be | oh-my-moda/docs/acceptance/D-045.md（新建） |
| D-053 | FAIL | 8d656fd98 | oh-my-moda/docs/acceptance/D-053.md（新建；#6 `mcp add-json` 仍接受 websocket（add_json.rs:36-37），裁決 5 只寫 `mcp add`，範圍待 PM；已送 triage；user scope 位置記 D-079、-s 記 D-078） |
| D-044 | FAIL | 539aff333 | oh-my-moda/docs/acceptance/D-044.md（新建；#6 auto mode 分類器未帶使用者 autoMode 規則；backlog 修法「規則生效」vs lead 指引限 CLI，範圍待 PM；已送 triage） |
| SA-261 | PASS | 46596d267 | oh-my-moda/docs/acceptance/SA-261.md（新建；另送 triage：憑證拒絕錯誤訊息被吞成泛用連線錯誤） |
| D-050 | PASS | 057413016＋29deb7a24 | oh-my-moda/docs/acceptance/D-050.md（新建；另送 triage：--agents 自訂類型執行時退回 default prompt，若 PM 認定屬「可用」則 #6 改 FAIL） |
| SA-294 | PASS | 77849d09c | oh-my-moda/docs/acceptance/SA-294.md（新建；rc.1 eddb77829 驗；PM 已判 PASS f65080821） |
| SA-016 | PASS | 136375965 | oh-my-moda/docs/acceptance/SA-016.md（## 重驗，改以 v0.9.0-rc.2 b2581e467 驗；上輪 ❌ #1～#5 已修） |
| SA-013 | PASS | bbf8c4cbb | oh-my-moda/docs/acceptance/SA-013.md（## 重驗，rc.2；疑點：--allowed-tools 未列工具仍在 tools 清單、-p 下被拒，若 PM 要求移除則 #1 改 FAIL） |
| SA-039 | FAIL | 1105fcbc9 | oh-my-moda/docs/acceptance/SA-039.md（## 重驗，rc.2；AC-039-01(b) thinking 未轉發；PM 已判 FAIL bdcbbefa4） |
| SA-096 | PASS | d376c27ff | oh-my-moda/docs/acceptance/SA-096.md（## 重驗，rc.2；上輪「執行端未實作」已修，AC-076-01～06 PTY 實測全 ✅） |
| SA-064 | FAIL | 2c622c1e2 | oh-my-moda/docs/acceptance/SA-064.md（## 重驗，rc.2；#5b TTY Ctrl-C 取消無訊息；PM 已判 FAIL 28e4bf521） |
| SA-124 | PASS | 4d3be0ca0 | oh-my-moda/docs/acceptance/SA-124.md（## 重驗，rc.2；上輪 AC-115-01～05 ❌ 已修；疑點：REQ 字串格式 vs 實作物件格式） |
| SA-104 | PASS | d2cd973ee | oh-my-moda/docs/acceptance/SA-104.md（## 重驗，rc.2；--bg 實程序＋PTY attach；疑點：respawn 重送原 prompt、D-077） |
| SA-117 | PASS | 0888d598c | oh-my-moda/docs/acceptance/SA-117.md（## 重驗，rc.2；上輪 #1 ❌ 已修；疑點：hash 變更拒絕訊息像 settings deny） |
| SA-142 | PASS | b881987ac | oh-my-moda/docs/acceptance/SA-142.md（新建，rc.2；疑點：--strict 失敗時仍印 ✓ valid） |
| SA-130 | FAIL | 8e4a9c2bb | oh-my-moda/docs/acceptance/SA-130.md（新建，rc.2；依 REQ-121；#6 `name@marketplace --json` stdout 先印註冊行致 jq 失敗；若 AC-121-06 僅涵蓋本地外掛可改判；已送 triage） |
| SA-133 | PASS | 7aa32e0b3 | oh-my-moda/docs/acceptance/SA-133.md（新建，rc.2；依 REQ-124；註：b2581e467 無 CI run） |
| SA-131 | FAIL | e463d6125 | oh-my-moda/docs/acceptance/SA-131.md（新建，rc.2；依 REQ-122；AC-122-01～05 在 `mcp get` 全 ✅；❌ 互動 `/mcp` Unknown command，backlog 註歸 SA-304，請拆判；另送 triage：C1 控制字元未過濾） |
| SA-134 | FAIL | e7d873daa | oh-my-moda/docs/acceptance/SA-134.md（新建，rc.2；依 REQ-125；CLI 三種位址 ✅；❌ AC-01(c)(d) 互動 /plugin 未實作、技能未載入，AC-05(a) 單段名稱不報錯（與 PR #479 lead 決定衝突），請裁；已送 triage） |
| SA-252 | FAIL | 8efef7536 | oh-my-moda/docs/acceptance/SA-252.md（新建，rc.2；依 REQ-242；❌ AC-242-01／02 請求中無縮排／命名慣例（code_conventions 未接入），AC-242-03 ✅；已送 triage） |

**Done：** 2026-12-20 lead 結案。39 項中 38 項已有 qa 實測與 PM 判定（backlog 已改為 Done／Redo／Pending／Rejected）。唯一未完成的是 SA-100：qa 已把驗收腳本改成黑箱實測（c07584521、8a63be9e5），但 qa tab 在實跑前關閉，沒有留下結果。SA-100 改到 /home/ubuntu/Workspace/oh-my-moda/handoff/RC4-v0.9.0-accept-qa.md 的「項目 3」，用 v0.9.0-rc.4 主執行檔驗。本單沒有其他待辦。
