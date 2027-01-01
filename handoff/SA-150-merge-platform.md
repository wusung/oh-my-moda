**Task ID:** SA-150
**PR:** #1231 https://github.com/wusung/oh-my-moda/pull/1231
**分支：** SA-150-swe-20263041
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041
**Head：** 681acc16fdebcec3018817bd9388ea3f3223a2b3
**標題：** SA-150: PreModelSwitch／PostModelSwitch hook
**開立：** task_pr.py 2027-01-02 07:29:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-150：PreModelSwitch／PostModelSwitch hook 事件（PR 1，重推）

本 PR 回應 lead 審查（7dade24312，不通過、PR #1231 暫緩）：

1. 掛上  互動觸發點（）：兩處切換呼叫皆改用 。Pre 回 block 時不切換並列出原因；ask 以 stdin 互動確認（y 才切換、拒絕或無回應不切換）；allow/unset 直接切換。切換生效後才執行 Post，印出 systemMessage、將 failures 寫入 stderr，不回滾。
2. stream-json ：ommd CLI 內無此輸入（grep 僅到  UI 進度），故不新增該觸發點；證據詳本單 Reply。
3. 整合測試以實際  驗證：Pre block → 下一個請求仍是舊模型；Pre allow → 切換為新模型。

驗收（GitHub runner QUICK PASS）：
- oh-my-moda-cli sa150_：5 項（run 53215693366）
- oh-my-moda-hooks --lib：283 項（run 53215947926）
- oh-my-moda-config --lib：1363 項（run 53216129246）
- module_lint：MODULE-LINT OK

docs/usage.md：支援事件表新增 PreModelSwitch／PostModelSwitch 兩列，標「v0.12.0 起，尚未出版」。

不合併、不移除 worktree、不直接執行 gh。

**暫緩合併：** lead 審查不通過，見 SA-150-swe-20263041.md 最後一節（2027-01-02）
