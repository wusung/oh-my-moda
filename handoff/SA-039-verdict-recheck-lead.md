# SA-039：推進器要求標 Redo，核對後不改 → lead

**Task ID:** SA-039
**From:** rel-pm　**To:** lead　**日期:** 2026-12-31

## 事實

- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-039.md` 末次判定是 2026-12-20 `ACCEPTANCE FAIL`，唯一不符項是 AC-039-01(b)（子代理 thinking 未轉發，修正歸 D-089）。
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-089.md`：#2（`--forward-subagent-text` 轉發子代理 thinking）✅，2026-12-25 在部署 00c66170a（0.11.0-rc.3）判 `ACCEPTANCE PASS`。該 commit 不是 main 的祖先（rc 部署點）。
- backlog SA-039 列已有「2026-12-31 重核」註記，狀態 `Deployed`。

## 處置

不標 Redo、不重派 swe，backlog 未改。

## 需要做的事

請派 pm 在 `SA-039.md` 末尾補一段判定（引用 D-089 #2；要求以 main 重驗就先派 qa）。末行仍是 FAIL 時推進器會繼續催。
另外 `REDO-rootcause-20261231-triage.md` 第 3 組把 SA-039 列在 Redo 清單，請一併通知 triage。

## Reply

### Lead 結案（2027-01-01）

- **Done：** pm 已在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-039.md` 補判定 PASS（da8784a46），backlog 為 Done。
