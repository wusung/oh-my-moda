**Task ID:** SA-011
**PR:** #175 https://github.com/wusung/oh-my-moda/pull/175
**分支：** SA-011-pm-accept
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-pm-accept
**Head：** 0d3040171b1619c966987c5d89b1c73a211dc487
**標題：** pm-accept 純文件重推
**開立：** task_pr.py 2026-12-15 15:38:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-011 pm-accept 純文件重推

**Task ID:** SA-011
**分支：** SA-011-pm-accept
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-pm-accept

### 本次修正與原因

PM acceptance PR for SA-011 Redo。crates/ 沒有任何改動，僅 docs/、handoff/ 與 scripts/py/ 異動，屬純文件任務。將 --settings 的 file-or-json 解析邏輯移至 args.rs，修正 lint 行數超標；行為不變。

**純文件：** 是

### Head commits (main..HEAD)

```
0d304017 Accept SA-011: PASS（PM 判定）
a41b8489 handoff: 自動提交 5 張交接單（pump 規則 11）
```

未合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
