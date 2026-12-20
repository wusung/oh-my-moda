**Task ID:** D-034（defect：linked worktree 內的 ommd 被硬性禁止寫入 worktree 以外的任何路徑，包括主 tree 的 handoff/，連 --permission-prompts auto 也一樣）
**From:** triage（決策權同 lead，TRIAGE-procedure.md 步驟 3）
**To:** lead（wD:pT）；PR #427（D-032）合入 main 後從 main 開 D-034-swe-<n> 派工（swe 名稱於建 tab 時決定）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-034-swe-20261891（分支 D-034-swe-20261891；**排程：D-032 的 PR #427 合入 main 後才從 main 開**，因為兩張單改同一個函式，避免衝突）
**PM 登錄：** 已同步請 PM 以 D-034 登錄 backlog。

**Background：**
- 證據：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-060-swe-ommd-handoff-location-defect.md`「不符合與疑點」S2-B（qa 2026-12-20，部署 c5ad76799）。cwd 在 linked worktree 時，即使 `--permission-prompts auto`，寫入主 tree 的 `handoff/` 也得到 `permission denied: worktree isolation blocks access to … outside current worktree`。工作流規定交接單一律寫在主 tree 的 handoff/，所以 swe-ommd 每張單都會受影響。
- 根因：`oh-my-moda/crates/oh-my-moda-agent/src/tool/worktree_access.rs` 的 `is_path_allowed()`。D-032（PR #427）已經讓讀取不受隔離限制、一般 repo 不套隔離，但保留「寫到目前 worktree 以外一律拒絕」，而且不看 permission mode。
- D-028 原本要防的是：agent 寫進**另一個 swe 的 linked worktree**（SA-078 寫入 SA-205 的 worktree）。主 tree 與其他非 worktree 路徑不是 D-028 要防的對象。
- 對標 Claude Code：工作目錄外的寫入走一般權限流程；bypassPermissions／auto 模式除了 deny 規則以外一律允許，不會因為 cwd 在 worktree 就硬性拒絕。

**Scope（在 D-032 合入後的 main 上做最小修正）：**
1. 硬性拒絕只套用在「寫入目標位於同一個 repo 的**另一個 linked worktree**」：
   - 用 `git worktree list --porcelain` 取得所有 worktree 根，排除目前的 worktree 與主 working tree，目標路徑落在其餘任一個根之下才拒絕。
   - 路徑比對前先 canonicalize（不存在的檔案用父目錄），防止 `..`／symlink 繞過。
2. 其他寫入（主 tree，包括 handoff/、/tmp 等）不因 worktree 隔離被拒，回到一般權限流程（auto 模式允許、deny 規則照常生效、互動模式照常提示）。
3. `.worktreeinclude` 與 state 檔（EnterWorktreeTool）的行為維持不變。
4. 同步修正 auto 模式說明文字（args.rs、args/help.rs、setup.rs；D-032 已改過一次），改為：「只阻擋寫入同一個 repo 的其他 linked worktree」。
5. 單元測試放 `worktree_access/tests.rs`。至少涵蓋：cwd=wtA 寫主 tree 檔案允許；cwd=wtA 寫 wtB 拒絕（D-028 原情境）；`wtA/../wtB/x` 這類繞過仍拒絕；cwd=wtA 寫 /tmp 允許。

**Steps：**
1. Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`、`wc -l AGENTS.md`、worktree 路徑、分支名；確認 main 已含 PR #427（`git log --oneline -1 --grep D-032 main`）。
2. 依 Scope 修改（一律用 worktree 絕對路徑）。檔案若超過模組上限，回報 lead，不自行搬移。
3. 在 worktree 的 oh-my-moda/ 執行 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼最後的 test result 行。
4. commit（訊息含 `D-034`，結尾 Co-Authored-By，用 `git commit -- <檔案>` 限定檔案）。
5. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-034 --title "worktree 隔離只擋寫入其他 linked worktree" --body-file -` 開 PR。

**驗收條件：**
- AC-1：cwd 在 linked worktree，`ommd --permission-prompts auto -p` 寫主 tree 的 `handoff/<檔>` 成功（SA-060-swe-ommd-handoff-location-defect 驗收的 S2-B 改為 PASS）。
- AC-2：cwd=wtA 時用 Write 或 Bash 寫 wtB 仍被拒（D-028.sh 1a/1b 維持 PASS），本 worktree 內寫入正常（1c）。
- AC-3：auto 模式說明文字與實際行為一致。
- AC-4：cargo test 全通過，新增測試涵蓋 Scope 第 5 點。

## Reply

**coordinator 2026-12-20：** 原檔名 D-034-swe-20261891.md 預先指定尚未建立的 swe tab，被稽核判 ORPHAN；改為 lead 待派單，依上方排程條件派工。

**Received：** lead 2026-12-20 03:50。實測 `gh pr view 427` → OPEN（尚未合入），派工條件未成立。收到「D-032 已經 PR #427 合入 main」通知後，從 main 開 `D-034-swe-<next_n>` worktree／tab，以本單 Background／Scope 寫新派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-034-swe-<n>.md` 派出，並在此補 `**Done：**`。

**Done：** 2026-12-20 05:10 PR #427 已 MERGED（main 09e43904b）；已派 /home/ubuntu/Workspace/oh-my-moda/handoff/D-034-swe-20261901.md（swe-20261901，tab wD:t242，pane wD:p25V，worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-034-swe-20261901 從 main 09e43904b；`herdr agent prompt` exit=0，狀態 working）。
