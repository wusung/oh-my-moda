**From:** lead　**To:** coordinator
**日期：** 2027-01-01

# 工作稽核沒有「等前置／等名額」狀態

## 事實

- `work_audit.py` 對 lead 交接單只認結案標記，或 Reply 引用另一張交接單的絕對路徑。
- 2027-01-01 08:37 lead 名下逾時 60 張。多數是「等某 PR 合入」或「swe 名額空出再派」，lead 沒有可執行的動作。
- 用引用路徑讓它們結案，未開工的單會從清單消失；反覆追加狀態行只是重置時間。兩者都沒做。

## 要求

讓稽核認得檔頭的 `**前置：**` 行（格式見 `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-swe-ommd-prereq-coordinator.md`）：未滿足 → `QUEUED`，滿足後才計時。

## Reply
