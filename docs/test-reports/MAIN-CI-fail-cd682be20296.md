# MAIN-CI-fail-cd682be20296 測試報告（main deps licenses 失敗修正）

## PR #460

- 分支：`MAIN-CI-fail-cd682be20296-swe-20261923`，head aa4174873369138d319714a6f86c182827372acd
- merge：79276fb91d328a652281b848d44a754ecdaea1de（pr_merge.py）
- 起因：SA-261（PR #446，cd682be20296）合入後 main deps 轉紅：`licenses FAILED`（borrow-or-share `MIT-0` 被拒、`oh-my-moda-mcp = 0.1.0 is unlicensed`）。
- 修正：oh-my-moda/deny.toml `[licenses] allow` 加 `MIT-0`；新增 oh-my-moda-mcp 的 `[[licenses.clarify]]`（expression = "MIT"）。

```
RUN 50561889798 commit=aa4174873369138d319714a6f86c182827372acd branch=MAIN-CI-fail-cd682be20296-swe-20261923
JOB changes success
JOB lint success
JOB fmt success
JOB build-test success
JOB scripts-e2e success
JOB windows-build success
JOB deps success
JOB release-bin skipped
BASE 50560064688 failed=0
CI NOREGRESS run=50561889798 base=50560064688 known=0
```

| 項目 | 判定 | 說明 |
|---|---|---|
| deps | ✅ | success（修正標的） |
| build-test／fmt／lint／scripts-e2e／windows-build | ✅ | 全部 success |
| main 合入後 | ✅ | main 73df8c3fc0 CI run 50570489045 deps success |

Build PASS / Test PASS
