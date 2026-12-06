**Task ID:** SA-153（M2 實作：非互動權限模型對齊 Claude Code）
**From:** Lead（wD:pT）→ **To:** swe-1066（優先序最高（PM 2026-12-05）；前置：BOOT-3 已合入 develop @ 82bf7d1（含 deny 執行引擎與 hooks），開工即以當下 develop 為準，與 SA-010/SA-012 衝突處 rebase）
**派工依據：** REQ-153-permission-model.md（2026-12-05，commit 2cd069d）＋ **PM 裁決 handoff/SA-153-154-pm-ruling.md（2026-12-05）**。REQ 內「須 PM 核准」之現況變更**已全部核准**（見裁決 (1)～(6)）。

**里程碑範圍（PM 裁決）：M2 = FR-153-01～18（不含 19）＋ FR-153-20～25；FR-153-06（複合命令拆分／wrapper 剝離）實作延 M3，M2 僅文件化缺口；FR-153-17/18（Phase 1：文件＋`sandbox` settings 鍵規格草案＋denyRead 軟檢查）併入 M2。NFR-153-01～06 全採。AC 依 REQ 原文，下列 PM 裁決優先於 OQ 原文。**

**PM 裁決對照表（實作必須照此，逐項對應 REQ 條目）：**
1. **BypassPermissions 下 deny 生效**（FR-153-05/FR-153-24(1)，FR-153-05 矩陣 BypassPermissions×deny＝拒）。BOOT-3 不推翻、此為其上變更。
2. **DontAsk 改 CC 語意**：deny 命中→拒、ask 命中→拒、allow 命中→放、其餘→拒（REQ-153 矩陣 D 列；現行「全放行」廢除）。
3. **Auto 改「全放行＋deny/ask 優先」**：無 classifier；deny 命中拒、ask 命中（非互動）拒、其餘放行；`--help` 與文件須標示「ommd auto ≠ CC auto（無 classifier 安全網）」（FR-153-09）。
4. **settings 解析失敗 fail-closed**（FR-153-12/13/15，OQ-2：不採 fail-fast）：非互動→需權限呼叫一律拒絕；互動→退回 Manual 逐次提示。permissions 區段型別錯誤＝「存在但未知的 deny」，套 fail-closed；其他區段照常載入。解析失敗不得產生任何 allow 效果。
5. **非互動 `--permission-prompts user` fail-fast**（FR-153-02）：stdin 非 TTY 時首次需權限呼叫即以明確錯誤拒絕（不阻塞、不 EOF 迴圈）。
6. **acceptEdits 擴充 fs 指令集**（FR-153-05）：僅**工作目錄內**放行 `mkdir`、`touch`、`mv`、`cp`、`rm`、`rmdir`、`sed`、`ln`（含 `-p` 等常見旗標）；任何路徑引數（含 `..` 逃逸、絕對路徑出界）→ 不放行（退回提示/拒絕）。「工作目錄內」= 以 cwd 為界，路徑正規化後前綴檢查。
7. **Manual 唯讀工具免提示**（OQ-3 核准）：Read/Grep/Glob（ommd 既有唯讀工具）不提示；deny 仍優先。
8. **Plan 維持現況**：寫入類需核准（提示），不改為一律拒絕（OQ-4）；唯讀放行。
9. **ask 規則**：FR-153-07 新增 `ask` 規則型別；命中＝互動提示，非互動拒絕；ask 優先於 allow、低於 deny（FR-153-04）。
10. **複合命令拆分移 M3**；M2 必須在 README 與 `--help` 明示缺口：「`Bash(git stash)` 精確規則可被 `cd x && git stash` 繞過」（不得宣稱 CC 對齊）。
11. **sandbox**：FR-153-17/18 Phase 1——(a) README/`--help` 警告 Bash 無 OS 沙盒；(b) `sandbox` settings 鍵規格草案寫入 REQ-153 或 docs（僅規格，如採納另案）；(c) denyRead 軟檢查：settings 可解析且 `sandbox.filesystem.denyRead` 為路徑前綴清單時，Bash 執行前對命令字串中的絕對/家目錄路徑做前綴比對，命中→拒絕該呼叫（標明「軟邊界、非 OS 強制」），未解析→ fail-closed（同 FR-153-12）。**不引入 bubblewrap/socat 等新依賴（FR-153-19 不採納）**。
12. **FR-153-06/19 不實作**；FR-153-10（多層合併）不在本 REQ（歸 REQ-011）；FR-153-09 文件化；OQ-9：支援 `mcp__<server>__<tool>` 精確比對與 `mcp__<server>__*` 前綴比對（tool-name 位置支援 `*`）。
13. **OQ-10**：`denyInsteadOfPrompting`（REQ-128）不併入矩陣；文件互相引用即可。
14. **FR-153-21/22**：`--help` 與使用者文件寫入 `--permission-prompts`↔CC modes 對應表（REQ 內表格）與兩軸正交說明；NFR-153-06 不洩漏 env。
15. **BOOT-3 分界（FR-153-23）**：不推翻 BOOT-3 已裁決行為（serde default、deny>auto、Tool(pattern) 語法、無法解析 deny 逐條警告跳過、is_error tool_result 回饋、PreToolUse hook 攔截）。

**Acceptance Criteria（REQ 原文為準＋PM 裁決）：**
- AC-153-01（BOOT-2 不回退）、AC-153-02（deny 阻擋實測，沿用 BOOT-3 A7）、AC-153-03（**矩陣以裁決後語意逐格驗**：Manual{deny拒/ask問/allow放/唯讀免問}、AcceptEdits{deny拒/edit放行/fs 指令集 cwd 內放行/cwd 外問}、Auto{deny拒/ask非互動拒/其餘放}、DontAsk{deny拒/ask拒/allow放/其餘拒}、BypassPermissions{deny拒}）、AC-153-04（語法損毀→fail-closed 啟動警告＋非互動拒）、AC-153-05（deny 型別錯→區段 fail-closed、其他區段照常）、AC-153-06（deny 旗標＋user 非 TTY fail-fast）、AC-153-07（bare/prefix/exact 比對）、AC-153-08（ask 命中行為）、AC-153-09（allow 放行）、AC-153-10（拒訊息含規則原文＋「denied by settings」語意，不洩漏 env）、AC-153-11（`--help`＋文件含對應表、正交性、auto≠CC auto、複合命令缺口聲明）。
- 新增：denyRead 軟檢查命中/未命中/settings 損毀 fail-closed 三測；acceptEdits fs cwd 內放行／cwd 外拒 兩測；矩陣單元測試須為純函式（NFR-153-05）。
- **全部假端點（127.0.0.1 mock）＋暫存 HOME；不讀真實 ~/.claude/settings.json 內容**。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（附 hash＋`wc -l`）；本單；REQ-153 全文；`handoff/SA-153-154-pm-ruling.md`；`handoff/BOOT-3-swe-1063.md`（含追加 A7）；`crates/oh-my-moda-agent/src/loop_.rs`、`crates/oh-my-moda-config/src/settings.rs`、`permission_rules.rs`、`crates/oh-my-moda-cli/src/main.rs`。
2. worktree：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-153-permission-swe-1066 /home/ubuntu/Workspace/oh-my-moda-wt/SA-153-permission-swe-1066 develop`（N 派工時填入；若 BOOT-3 已合入 develop，分支建於其後；若本單開始時 BOOT-3 尚未合入，先完成 REQ 對應的解析層工作並明確標註衝突風險，或等待——派工時由 lead 決定）。
3. 實作順序：(a) 規則求值器（純函式 mode×rules×call→decision，含 ask、mcp 名稱比對、acceptEdits fs 集）→ (b) check_permission 接入 → (c) fail-closed 路徑（settings 載入失敗傳遞）→ (d) fail-fast non-TTY user → (e) denyRead 軟檢查 → (f) 文件／--help。
4. 測試：`cargo test --workspace` 全綠；新增矩陣純函式測試＋整合測試（PTY 非必要；非互動路徑以 pipe/stdin 模擬）。
5. 報告 `docs/test-reports/SA-153.md`＋`docs/qa/SA-153.md`（AC 逐項＋真實輸出；矩陣附測試名）。
6. 收尾：`git add <本任務檔案>`（禁 -A）→ commit（含 `SA-153`）→ rebase develop → `cargo build --workspace` → ff 合入 develop → 清理 worktree／分支。
7. 回覆 lead：hash、測試摘要、AC 逐項、rebase 情況、worktree 清理。不動 backlog、不部署、不標 Deployed/Done（PM 驗收）。

**不做：** FR-153-06（複合命令，M3）、FR-153-19（OS sandbox）、FR-153-10（多層 settings，歸 REQ-011）、FR-153-02 以外之 stdin 行為改動、BOOT-3 已落地語意變更以外的重構、classifier 任何形式。
