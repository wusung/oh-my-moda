**Task ID:** INTEGRATE-3128a43（develop ↔ main README 衝突修復）
**From:** Lead（wD:pT）→ **To:** swe（新實例，swe-1068）
**Date:** 2026-12-05

**背景：** `integrate.sh` 對 develop @ 3128a43（SA-153）整合失敗：main（Readme 重寫三個 commit：504e6a1／4791b2f／5c31b17，使用者 2026-12-05 指示）與 develop（3128a43 SA-153 新增「權限模型」章節）皆改了 `README.md`，`Auto-merging README.md` → `CONFLICT (content)`。**main 未變動**。僅 README.md 衝突（integrate-last.log 最後 40 行已確認）。

**目標：** 產生一個以 develop 為祖先、已含 main 的 merge commit（main 的 README 重寫為基底，SA-153 權限模型章節保留），可供 develop ff 合入；推進器隨後自動重跑 integrate.sh。

**步驟：**

1. 建立 worktree：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b INTEGRATE-3128a43-swe-1068 /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-3128a43-swe-1068 develop`
2. `cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-3128a43-swe-1068/oh-my-moda && git merge main`
3. 解 `README.md` 衝突：**以 main 版本為基底**（移除的「安裝與建置」「已實作功能清單」等段落不得復活），保留 main 現有章節（為什麼選擇 ommd／現況／安裝／基本用法／未來目標／授權）。在 `## 未來目標` **之前**插入以下章節（SA-153 已核准文件，原文照錄）：

```markdown
## 權限模型（SA-153 / REQ-153）

權限由**兩個正交的軸**共同決定，兩者互不取代：

1. **`permissions.mode`（settings.json）**：決定核准策略矩陣——`manual`（預設，逐次詢問）／`acceptEdits`（自動放行唯讀、檔案編輯與 cwd 內 fs 指令）／`plan`／`auto`／`dontAsk`／`bypassPermissions`。
2. **`--permission-prompts`（CLI）**：決定矩陣判定「需要詢問」時**由誰回答**——`user`（互動詢問，預設）／`auto`（自動放行）／`deny`（自動拒絕）。

### `--permission-prompts` 與 Claude Code 權限模式對照

| ommd | Claude Code 近似對應 | 說明 |
|------|----------------------|------|
| `--permission-prompts user` | CC default（互動詢問） | 未命中規則且矩陣要求詢問時，由使用者逐次核准 |
| `--permission-prompts auto` | CC **bypassPermissions**（**不是** CC 的 auto mode） | 未命中 deny 規則一律放行；**ommd auto ≠ CC auto：ommd 沒有 classifier 安全網**，`deny`／`ask` 規則仍然優先生效 |
| `--permission-prompts deny` | CC dontAsk | 不詢問；未明確放行即拒絕 |

### 決策順序

`deny` 規則 > `ask` 規則 > `allow` 規則 > mode 預設行為。

- **deny 規則永遠優先**，即使在 `bypassPermissions` 下也生效。
- **ask 規則**（FR-153-07）：互動環境詢問；非互動環境（含 `--permission-prompts auto`）拒絕。
- **fail-closed**：settings 無法解析時不產生任何 allow 效果；非互動環境一律拒絕，互動環境退回逐次詢問（FR-153-12/15/16）。
- `permissions` 區段型別錯誤視為「存在但未知的 deny」，套用 fail-closed；其他區段照常載入（FR-153-13）。

### 已知限制

- **複合命令（FR-153-06，M3 才實作）**：`Bash` 命令**不**拆分子命令。`Bash(git stash)` 精確規則可被 `cd x && git stash` 繞過——ommd 的 deny 規則**不得**視為複合命令的硬邊界，請勿宣稱與 CC 對齊。
- **Bash 沒有 OS 級沙盒**：已放行的 Bash 呼叫以你的完整使用者權限執行。`sandbox.filesystem.denyRead`（見 [oh-my-moda/docs/sandbox-settings-draft.md](oh-my-moda/docs/sandbox-settings-draft.md)）僅為路徑前綴的**軟邊界**軟檢查（命中即拒絕該呼叫、標明「軟邊界，非 OS 強制」），不是 OS 強制；且僅在 settings 可正常解析時生效。
- `denyInsteadOfPrompting`（REQ-128）不併入本權限矩陣，兩者語意不同，僅互相參照。
- `ommd auto` 沒有 classifier（FR-153-09）；若需 CC auto 的自動判斷能力，目前不提供。

```

   注意：文中相對連結 `oh-my-moda/docs/sandbox-settings-draft.md` 以 repo 根目錄為基準；README 位於 repo 根，連結有效（不需改）。`git status` 確認除 README.md 外**無其他衝突檔案**；若出現其他衝突檔案，**停下回報**，不要自行解決。
4. `git -C <worktree>/oh-my-moda add README.md && git -C <worktree>/oh-my-moda commit --no-edit`（保留 merge commit；訊息含 INTEGRATE-3128a43 即可，可 `git commit --no-edit` 後 `git commit --amend -m` 附加 Task ID；**不得** `git add -A` 以外的整批加入——本單僅 README.md）。
5. 健全性檢查：`cargo build --workspace`（docs-only，應快速通過；附真實輸出）。
6. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only INTEGRATE-3128a43-swe-1068`
7. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-3128a43-swe-1068 && git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d INTEGRATE-3128a43-swe-1068`
8. 回報：merge commit hash、`git log --oneline -3`（develop）、`git diff develop main --stat`、build 輸出尾部。

**禁止：** 改 main（不切 main、不 commit 到 main）；不動 backlog；不部署；不重跑 integrate.sh（推進器自動重跑）；不解決未列出的衝突；不載入 skill；不 `git clean`／`reset --hard`／`checkout .`。

**完成標準：** develop 含 main 全部 commit 且為 3128a43 的後代（含 merge commit）；README 同時含 main 新版內容與權限模型章節；build 通過；worktree／分支已清理。
