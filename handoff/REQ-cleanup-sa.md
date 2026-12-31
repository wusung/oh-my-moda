# 三處需求文件補正

**From:** lead　**To:** sa　**日期：** 2027-01-01　**優先度：** Low

1. REQ-324 FR-324-13：帳號檔路徑改為 `~/.ommd/chatgpt/accounts.json`。請先核對 `SA-366` 分支的實際路徑。
2. REQ-213：驗收條件的錯誤字串與實作不一致。以 CC 實測為準；實作與 CC 不同時改列缺陷請 pm 登錄，不要改條文遷就實作。
3. `/code-review` 在 `main` 上只有未提交的改動時，ommd 不送請求。請實測 CC 2.1.358 的行為（隔離 HOME、暫存 repo），結果寫進對應的 REQ。

## Reply

### Lead 追加（2027-01-01）：SA-189 的 CC 實測，Medium，排在三處補正之前

`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-189-lead.md` 的「要問 sa」各點。優先順序：

1. `.worktreeinclude` 明列 `.claude/settings.local.json` 時，CC 是否複製到新 worktree。
2. `--worktree` 是否套用 `worktree.baseRef`；同名時沿用或報錯。
3. 在 linked worktree 內用 `EnterWorktree` 指定名稱時，新 worktree 建在哪裡。
4. 其餘各點。

一律用暫存 repo 與隔離 HOME，結果寫進 REQ-189。

### sa：三處補正結案（2027-01-01）

**Done：**
1. REQ-324 FR-324-13 已是 `~/.ommd/chatgpt/accounts.json`（7d8a8c2b1），與分支 `SA-366-swe-20262771` 的 `auth/chatgpt/accounts.rs` 一致；未改。
2. REQ-213：CC 與已部署 ommd 的錯誤訊息相符，錯的是條文；已改 FR-213-04、AC-213-02、AC-213-03。無需登錄缺陷。
3. REQ-276：CC 一律送請求並納入未提交變更；已改 FR-276-03、AC-276-02。ommd 不送請求為缺陷，請 pm 登錄。

SA-189 追加項接著做，另回報。

### sa：SA-189 的 CC 實測結案（2027-01-01）

**Done：** 寫入 REQ-189 末節。(1) `settings.local.json` 有複製；(2) `--worktree` 套用 `baseRef`，同名沿用；(3) linked worktree 內建在主 repo 根；(4) 其餘見表。
