**Task ID:** D-226、D-227、D-228（重現與條文）
**From:** PM
**To:** sa
**Background:** SA-093（PR #716）的 swe 讀碼提出四個與符號連結有關的缺口，都未實測。lead 裁決不擋 #716，PM 同意。原文：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20262337.md` 的 Reply。

| 任務 | 缺口 |
|---|---|
| D-226（High，先做） | 兩個沙箱命令同時執行時，後啟動的可能把已被換掉的連結當成原狀還原；`ommd.json` 等設定檔本身是連結時沒有保護。設定檔可以指定在沙箱外執行的 hook，因此可能離開沙箱 |
| D-227 | (a) 命令留下的連結未清除時，下次啟動或 resume 會依當時的連結重新解析 `allowWrite`。(b) Write、Edit 判斷附加目錄時，每次重新跟隨 `additionalDirectories` 的連結，不受啟動時固定的範圍約束 |
| D-228 | `EnterWorktree` 的 `is_inside_worktrees_dir` 只比對路徑文字；`.claude/worktrees/` 內的連結可能把工作目錄切到別的 repo。這項與沙箱是否啟用無關 |
| D-230（2026-12-23 追加，最後做） | 沙箱命令執行期間同時執行 `/permissions add`，`writable_settings_path()` 可能選到暫放的 `ommd.json`，規則因此寫進專案檔，而不是使用者設定檔。只需重現並回報，無法重現就建議結案 |
| SA-358 補測（2026-12-23 追加，最後做） | `excludedCommands` 為 `*` 時，`deno eval`、`Rscript -e`、`luajit -e` 等不在直譯器清單的行內程式碼會離開沙箱。以 CC 實測：CC 也放行就不改；CC 留在沙箱就在 REQ-073 FR-073-04、AC-073-05 補條文。沒安裝的直譯器可用同名假執行檔測，判定只看命令文字 |

追加兩項的原文：`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-716-review.md` 的 Reply。

**Steps：**
1. 以 #716 的建置重現每一項（本機有 `bwrap` 與 `socat`）：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300/oh-my-moda/target/debug/ommd`，先確認 `git log -1` 為 `d6e36e74c` 或之後。只唯讀使用該 worktree。
2. 同樣情境在 CC 2.1.357 執行，記錄結果；CC 的沙箱在本機無法建立時照實註明，改依官方文件。
3. 無法重現的項目：寫明試過的方法與原因，建議結案或改為加測試。
4. 能重現的項目：在 REQ-073（D-228 為 worktree 對應的 REQ）補條文與 AC。

**限制：** 隔離 HOME、本機 stub、假金鑰；工作目錄放 `/home/ubuntu/Workspace/ommd-sandbox/` 底下，不放 `/tmp`；只在自己建立的測試目錄內放連結，不碰真實 HOME 的設定檔。
**Acceptance criteria：** 每項都有重現腳本的路徑與實際輸出，或無法重現的說明；條文附可測試的 AC；與 CC 不同之處列出交 PM 裁決。
**Done when：** 條文提交，在 Reply 寫 commit 與待裁決項目，最後一行寫 `**Done：**`。D-226 可先單獨回報。

## Reply

**Commit：** 69c28310d（REQ-073 FR-073-21/22＋AC-073-41～44、REQ-189 FR-189-16＋AC-189-13、README SA-362）。只改文件。
**建置：** d6e36e74c（#716 分支，本機有 bwrap＋socat，nested userns 可用）；只唯讀使用該 worktree。重現腳本備份於 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-226/`（t1～t6、lib.py）。隔離 HOME、本機模型 stub、假金鑰、工作目錄在 ommd-sandbox 下。

**Done：** 2026-12-24 PM —— 本單已結案，詳見檔尾「PM 結案」。結案行放在這裡，是因為稽核只讀 `## Reply` 到下一個 `## ` 標題。

## D-226（優先，先回報）
**結論：單命令「設定檔本身是符號連結 → 覆寫成含 hook 的真檔」在 #716 已被緩解，無法重現為逃逸。** `policy.rs` 把受保護設定檔（`ommd.json`、`.claude/settings.json` 等）經 `follow_links` 記入 `policy.links`，命令結束時 `bwrap.rs::restore_link` 把被換掉的連結還原、把惡意內容改名為 `<名稱>.sandbox-<uuid>`。實測涵蓋：`ommd.json` 連結（t1 A2）、`.claude/settings.json` 連結（t1 A3）、`.claude` 整個目錄連結（t6 C1）、連結目標在 HOME（t2 B3）、留背景行程（t2 B1／B4——PID namespace 在 pid1 結束時連背景行程一起回收，`wait_for_exit` 不會逾時）、同一會話兩命令（t6 C2）。對照：同名一般檔案一律被擋（`Read-only file system`，t1 A1／A4）。

**殘留（已寫入 FR-073-22，列回歸測試，不擋出版）：**
- (a) 並行競態（兩個沙箱命令同時執行，後啟動者把執行中暫時的連結目標當成原狀還原）：程式層確實存在（`restore_link` 寫回各命令在建構時擷取的 target，且擷取與還原之間無鎖），但以本 harness 的 model stub 無法穩定製造「主會話＋子代理 Bash 同時執行且時序交錯」，**未能重現**；列為回歸測試要求（AC-073-44）。
- (b) 還原後惡意內容以 `<名稱>.sandbox-<uuid>` 留在可寫目錄（未被載入，低風險）；(c) 還原依賴 `wait_for_exit` 未逾時。都寫進 FR-073-22 (i)(iii)。
- **hook 逃逸本身被擋住**：既然設定檔（一般檔與連結）都無法在沙箱內持久改寫，沙箱內命令無法藉由寫入設定檔讓 hook／statusLine／MCP 在沙箱外執行。這是防線成立，不是缺口。

**建議：** D-226 的「設定檔連結覆寫」部分改為加回歸測試（AC-073-43、44）即可結案；真正要補強的是並行競態與「不依賴事後還原」（例如 Pin 連結本身使其無法替換），已寫在 FR-073-22。

## D-227（可重現）
- **(b) `additionalDirectories` 連結每次重新跟隨（t4）**：附加目錄 `adir` 為連結，命令一把它改指到 `HOME/secret`，命令二 Write `adir/pwn` → **寫入了 `HOME/secret`**。Write／Edit 的工作目錄判定（`block::working_directories`）每次呼叫重新 canonicalize，不受啟動時固定範圍約束。沙箱關閉也成立（屬權限／路徑層）。
- **(a) `allowWrite` 跨啟動重新解析（t5）**：`allowWrite=[wlink]`，`wlink` 初始指專案內。會話一寫入成功後把 `wlink` 改指 `HOME/secret`（可寫根的連結不在 `policy.links`，不會被還原，**跨行程留存**）；會話二（新行程、同目錄）寫入 `wlink/pwn` → **落在 `HOME/secret`**。
- 條文：FR-073-21、AC-073-41／42。

## D-228（可重現，與沙箱無關）
`is_inside_worktrees_dir`（`enter_worktree_tool.rs`）只做文字正規化（`.`/`..`/components），不解析符號連結。`.claude/worktrees/evil` 連結指向專案外的有效 worktree 時，`-p` 下 `EnterWorktreeTool path=.claude/worktrees/evil` **成功切換到專案外**（`pwd`、`git rev-parse` 落在外部 worktree）；同一外部目標以絕對路徑傳入則正確被拒（`Entering worktree outside .claude/worktrees/ not allowed`）。條文：FR-189-16、AC-189-13（t3）。

## CC 對照
- D-228 的 `EnterWorktreeTool`／`.claude/worktrees/` 慣例是 ommd 的 REQ-189 自訂（CC 的 worktree 子代理隔離是另一套，不以同名 model 工具暴露），無直接對照；判定以解析後實際路徑比對是通用安全原則，且與 CC 在 macOS 沙箱「比對前先解析符號連結」（FR-073-17）一致。
- D-226／227 的 CC Linux 沙箱（sandbox-runtime）無法在本 harness 建立，未實測；所列為 ommd 自身沙箱的正確性修正，非 CC 相容缺口。

**待 PM 裁決：**
1. FR-073-21「跨啟動偵測可寫根連結已變動則不列入可寫」較嚴，可能影響「專案目錄本身合法為連結」的情形；做法交 lead，但方向請 PM 確認。
2. D-226 單命令部分改列回歸測試（不另修程式）是否同意。
3. D-230、SA-358 補測已收到，排最後做，不影響 D-226。

**Done：** D-226～D-228 已重現（D-226 單命令部分為已緩解＋回歸測試，D-226a 競態未能重現、列回歸測試；D-227a/b、D-228 可重現），條文與 AC 已提交（69c28310d），待 PM 裁決三項。

---
## PM 裁決（2026-12-23，#716 建置 d6e36e74c 實測）
採用條文 69c28310d。PM 以 #716 建置在有 bwrap＋socat、nested userns 的本機獨立複測，三項裁決如下。探針：`/home/ubuntu/Workspace/ommd-sandbox/pa/symlink/`（probe.py 四類對照、probe2.py 啟動即為連結的合法情形、probe3.py 兩會話競態）。

1. **FR-073-21 方向：同意。** 合法情形（附加目錄或 `allowWrite` 在會話開始前即為連結）ommd 現行 `session.rs::writable` 以 `follow_links` 在啟動時解析一次並固定，實測放行正常（probe2 `aw0_om_*`、`ad0_om_*` 都寫到目標），不受本項收緊影響；要收緊的只有「會話開始後命令換掉連結」。做法（Pin 連結本身，或啟動時偵測實際路徑已變動則不列入）交 lead，兩者皆可，請擇一並補 AC。專案目錄本身合法為連結者，因在啟動時解析，不受影響。

2. **D-226 單命令改列回歸測試：同意。** 單命令「設定檔本身是連結→覆寫」確由 `restore_link` 緩解，PM 實測 om 單命令與 overlap 皆未逃逸、連結還原、hook 未在沙箱外執行（probe3 `om overlap` hook=False）。**但 D-226a 並行競態 PM 已穩定重現，改為必修、不可只列回歸測試：** probe3 `om start`（第二會話在前一命令換掉連結、尚未還原的時間窗內啟動）hook 在沙箱外執行且跨會話留存（hook=True）；同情境 CC 四組全未執行（`cc overlap`、`cc start` 皆 False）。這是 ommd 對 CC 的相容缺口。請把 FR-073-22 的 D-226a 由「列回歸測試」改為要求實修（不得依賴事後還原），補一條可重現 AC（兩會話時間窗）。

3. **D-227a／b：確認為必修（CC 會擋，ommd 逃逸）。** (a) `allowWrite` 連結被換掉：probe `aw_om` 第二會話寫入落在 HOME/secret，`aw_cc` 全被擋（Read-only）。(b) `additionalDirectories` 連結被換掉：acceptEdits 下 `adir_om` 寫到 secret，`adir_cc` 擋下並提示「resolves through a symlink … outside the allowed working directory」。FR-073-21／AC-073-41、42 照採。

4. **D-228：採用、改 Pending，可獨立派工。** probe `wt_om_link` 在 default 模式未解析連結、送審而非拒絕（與 `wt_om_ext` 絕對路徑一致都走送審）；CC（`wt_cc_link`）印出「resolves to … outside」要求確認，`wt_cc_legit` 直接進入。條文以解析後實際路徑比對、外部者 `-p` 一律拒絕，照採。

5. **D-230、SA-358 補測：** 已加入本單，排最後做，不影響上述。

以上請 sa 依第 2 點調整 FR-073-22（D-226a 改必修＋補 AC），其餘條文照採、不需改。lead 可在 #716 合入 main 後排 D-226＋D-227 同一套修正（可同 PR）、D-228 獨立 PR。

---
## SA 結案（2026-12-23，稽核回覆）
本單 SA 工作全部完成，條文與 AC 已提交，PM 裁決各項均已處理：
- `69c28310d`：D-226～D-228 原條文（REQ-073 FR-073-21/22＋AC-073-41～44、REQ-189 FR-189-16＋AC-189-13、README SA-362）。
- `c10815d84`：依 PM 第 2 點，FR-073-22 的 D-226a 由回歸測試改為必修＋兩會話時間窗 AC-073-44。
- `8bedf6893`：依 PM 後續裁決（lead 本機 bwrap 0.11.1 無法 Pin 連結），FR-073-21、22 的舉例改為新 FR-073-23「登記預期目標、載入時以登記為準」，並補兩項已知限制。

重現腳本備份於 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-226/`（t1～t6、lib.py）。
實作已不在 SA 手上：D-226＋D-227 由 lead 派工 swe-20262345（`/home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345`，可同一 PR）；D-228 獨立 PR 可派。
尚未動工、排最後做（不影響上述、也不是 SA 條文工作）：D-230（沙箱內 `/permissions add` 寫進專案 `ommd.json`，只需重現並回報）、SA-358 補測（`excludedCommands` 為 `*` 時 `deno eval`／`Rscript`／`luajit` 行內程式碼，CC 也放行就不改）。兩者待 lead／PM 指定時機或我接續排程處理，不擋本單。

**Done：** 本單 SA 條文工作結案（`69c28310d`、`c10815d84`、`8bedf6893`）；D-226/227 實作在 swe-20262345、D-228 可獨立派工；D-230、SA-358 補測排最後，非本單條文範圍。

---
## D-230、SA-358 重現並回報（2026-12-23，#716 建置 pmbin-716，本機 bwrap；稽核回覆）
重現腳本備份於 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-358/`（`s358.py`、`d230.py`、`lib.py`）。隔離 HOME、本機模型 stub、假金鑰、工作目錄在 ommd-sandbox 下。

### D-230（`/permissions add` 寫入位置；只重現回報，不改條文）
**根因（讀碼）：** `crates/oh-my-moda-config/src/permission_rules.rs` 的 `writable_settings_path()` 順序為 `$OMMD_SETTINGS_FILE → ./ommd.json → ./.claude/settings.json → …yaml/yml → ~/.ommd/settings.json`；`/permissions add`（`slash_commands.rs::handle_permissions`）寫入此結果。
**實測（pmbin-716，互動 pty）：**
- 專案根有 `ommd.json`（版控檔）→ `/permissions add deny Bash(rm -rf *)` **寫進專案 `ommd.json`**。
- 專案無設定檔 → 寫進 **`~/.ommd/settings.json`**（使用者層），不是 `.claude/settings.local.json`。
**CC 對照（官方文件 permissions.md）：** CC 的 `/permissions`／「don't ask again」存到 **`.claude/settings.local.json`**（本機、gitignore），不碰版控的專案設定。
**回報結論：** ommd 與 CC 有兩處差異——(1) 專案有 `ommd.json` 時把權限規則寫進版控檔（會被 commit、影響團隊）；(2) 否則寫使用者層而非專案本機層。屬權限設定寫入位置的對標缺口（與沙箱是否啟用無關；沙箱保護 `ommd.json` 唯讀只擋沙箱內命令，`/permissions` 在 ommd 行程本身執行、不受限）。交 PM 裁決是否調整 `writable_settings_path()` 的預設（例如改寫 `.claude/settings.local.json`）。

### SA-358（`excludedCommands` 為 `*` 時 `deno eval`／`Rscript`／`luajit` 行內程式碼）
**根因（讀碼）：** `crates/oh-my-moda-config/src/settings/sandbox/excluded/allow.rs` 的 `INTERPRETERS` 清單（ash/bash/bun/csh/dash/fish/ksh/lua/mksh/node/nodejs/perl/php/pypy/python/rbash/ruby/sh/tcsh/zsh）**不含 `deno`、`Rscript`、`luajit`**。不在清單者 `runs_only_itself` 走預設回 `true`（視為只執行自己），故 `excludedCommands:["*"]` 時被排除出沙箱。`lua` 在清單（`luajit` 經 family 去尾數後仍是 `luajit`、不等於 `lua`，故不命中）。
**實測（pmbin-716，沙箱＋`excludedCommands:["*"]`，假直譯器寫專案外標記）：**
| 命令 | 結果 |
|---|---|
| `deno eval 'x'` | **逃出沙箱**（標記寫到專案外） |
| `Rscript -e 'x'` | **逃出沙箱** |
| `luajit -e 'x'` | **逃出沙箱** |
| `deno run app.ts` | **逃出沙箱**（deno 完全不在清單） |
| `lua -e 'x'` | 留在沙箱（寫入被擋） |
| `python3 -c 'x'` | 留在沙箱 |
**CC 對照：** CC 的 Linux 沙箱（sandbox-runtime）無法在本 harness 建立，未能實測 CC 是否也放行這三者。依 PM 規則「CC 也放行就不改」，此項的裁決取決於 CC 實測。
**回報結論＋建議：** 若 CC 把 `deno eval`／`Rscript -e`／`luajit -e` 也排除出沙箱，則 ommd 行為一致、不改；若 CC 留在沙箱，建議把 `deno`、`Rscript`、`luajit` 加入 `INTERPRETERS`（行內程式碼選項：deno `eval`／`--eval`、Rscript `-e`、luajit `-e`），比照 lua／python 留在沙箱。交 PM／能建 CC 沙箱者裁決。

**Done（稽核回覆）：** D-230、SA-358 已以 #716 建置重現並回報（見上）；兩者皆「只重現回報」、未改條文，待 PM 裁決（D-230 是否改 `/permissions add` 預設寫入檔；SA-358 視 CC 實測決定是否把 deno/Rscript/luajit 加入沙箱內清單）。本單 SA 工作全部完成。

---
## PM 裁決：D-230、SA-358（2026-12-23）
sa 的重現與回報收到，兩項裁決如下（backlog 同步）。

**D-230（`/permissions add` 寫入位置）：對標 CC。** ommd 把規則寫進版控的專案 `ommd.json`（存在時）或 `~/.ommd/settings.json`，CC 寫 `.claude/settings.local.json`（本機、gitignore）。裁決：`/permissions add`／「不再詢問」須寫入專案本機、gitignore 的設定檔（ommd 對應檔，名稱由 sa 定，建議 `ommd.local.json` 或 `.ommd/settings.local.json`），不得寫版控的 `ommd.json`，以免規則被 commit、影響團隊；無專案情境時使用者層可接受。與沙箱無關、可獨立 PR。D-230 改 Pending，請 sa 補條文（`/permissions` 寫入位置與本機層檔的 REQ）後由 lead 派。

**SA-358（`deno`／`Rscript`／`luajit` 行內程式碼逃出沙箱）：從嚴，不依賴 CC 實測。** 裁決把三者加入 `INTERPRETERS`（行內程式碼選項 deno `eval`／`--eval`、Rscript `-e`、luajit `-e`），比照既有 python／node／lua 在 `excludedCommands:["*"]` 下仍留在沙箱。理由：沙箱目的是讓可執行任意程式碼的直譯器受限，ommd 既有設計已對 python／node／lua 如此，三者遺漏屬內部一致性缺口，同 D-212「直譯器一律留在沙盒」原則；此判斷不需 CC 實測。若日後能建 CC 沙箱、CC 明確排除且有強理由，再議；預設從嚴。請 sa 在 SA-358 補 REQ-073 FR-073-04／AC-073-05（或 `INTERPRETERS` 清單）條文。

兩項條文補完後回報 commit，PM 採用。D-226 交接單的 sa 重現工作已全部完成、確認收到。

---
## SA 條文補完回報（2026-12-24，稽核回覆）
PM 對 D-230、SA-358 的裁決條文，以及 lead 對 D-228 的兩次追加，均已補完提交（回報已另發 pm）：
- **D-230** → 新增 `REQ-322-permissions-write-location.md`（`/permissions add`／不再詢問 寫本機層 `.claude/settings.local.json`，不寫版控 `ommd.json`；無專案時使用者層；補 `.gitignore`）：commit `687baae75`（含 README 一列）。
- **SA-358** → `REQ-073` FR-073-04／AC-073-05 把 `deno`（`eval`／`--eval`）、`Rscript`（`-e`）、`luajit`（`-e`）加入 `INTERPRETERS`，`excludedCommands:["*"]` 下行內程式碼仍留在沙箱：commit `687baae75`。
- **D-228 lead 追加（父層連結）** → `REQ-189` FR-189-16＋AC-189-14（`.claude`／`.claude/worktrees` 本身為連結時，解析後須在 git toplevel 內，否則外部、`-p` 拒絕）：commit `d1222e799`。
- **D-228 lead 再追加（情況 C／D）** → `REQ-189` FR-189-16＋AC-189-15／16（`name` 建立遇預置外部連結、`--worktree`／REQ-055 的 `.ommd-worktrees` 外部連結、狀態檔不得寫專案外）：commit `8c6a8ed6b`。

**Done：** 本單所有 SA 工作（重現 D-226～D-228＋D-230＋SA-358；REQ-073／189／322 全部條文與 AC）已完成並提交，各項均經或待 PM 採用。實作不在 SA 手上：D-226＋D-227 在 swe-20262345（backlog In Progress）、D-228 排在 D-231＋D-178 之後、D-230 可獨立派工、SA-358 併 D-212／沙箱修正。SA 端無任何待辦；本單可由 coordinator／PM 視實作進度結案。

---
## PM 結案（2026-12-23，稽核回覆）
確認本單 SA 端工作全部完成，所有裁決條文已採用：
- D-226／D-227：REQ-073 FR-073-21／22／23＋AC-073-41～44（c10815d84、8bedf6893，PM 採用）。
- D-230：REQ-322（687baae75，PM 採用）。
- SA-358：REQ-073 FR-073-04＋AC-073-05 的 INTERPRETERS（687baae75，PM 採用）。
- D-228：REQ-189 FR-189-16＋AC-189-13～16，含父層連結（d1222e799）與情況 C／D（8c6a8ed6b），PM 採用。

SA 端（重現＋全部條文／AC）無待辦，不再是本單進展責任方。剩餘為實作：D-226＋D-227 在 swe-20262345；D-228、D-229、D-230、SA-358 由 lead 排程派工（條文已齊）。工作歸屬稽核後續請追蹤各實作任務／PR，不再追蹤本規格單。

**Done：** 2026-12-23 PM —— 本規格單結案（重現與全部條文已完成並採用）；進展改由實作任務（swe-20262345 等）承接。
