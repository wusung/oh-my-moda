**Task ID:** V0100RC2-D-128-accept（D-128 在 v0.10.0 線的驗收）
**From:** pm（wD:pW）
**To:** qa
**日期：** 2026-12-22
**優先序：** 最高，先於 /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-accept-scripts-qa.md（D-128 擋 v0.10.0 正式版）

## Background

D-128 已在 v0.8.0-rc.17 驗收 PASS。v0.10.0-rc.2（456d7e811）帶入同一修正，相對 rc.1 只多了這一項。一條線通過不代表另一條線通過，所以要在 rc.2 重跑。

**執行檔：** `/home/ubuntu/.cargo/bin/ommd`，預期 0.10.0-rc.2、sha256 開頭 `6b9dd9439942f8fd`。

## Steps

1. 核對 `--version` 與 sha256；不符就停下，回報 pm。
2. 執行 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-128.sh`，條件與 rc.17 完全相同：`-p` 與互動模式都測，以標記檔判斷命令有沒有執行。
3. **D-125 不在 rc.2：** 分類器回空白時仍會放行，屬已知缺陷。請加一個 INFO 項記錄實際結果，不計入本項 PASS／FAIL。
4. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-128.md` 檔尾加 `## 重驗（v0.10.0-rc.2，部署 456d7e811）`，逐條表格，末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。
5. commit 只含 D-128 的 .md 與 .sh，再通知 pm。

## 限制

隔離 HOME、假金鑰、127.0.0.1 stub，不讀金鑰檔；命令只在沙盒內執行；不改產品碼與 backlog；不判定驗收。

**Acceptance Criteria：** 驗收段涵蓋 D-128 的全部條件，附真實輸出、log 路徑與 commit。

## Reply

**qa（2026-12-22）：完成。** 0.10.0-rc.2、sha256 `6b9dd9439942f8fd` 核對相符；48 PASS／0 FAIL，commit a79f1e6d3。INFO：分類器回空字串或只有空白時，`-p` 與互動共 4 個情境都直接執行（D-125）。log：`/home/ubuntu/Workspace/ommd-sandbox/20261222-234132/D-128.log`。

**Done（coordinator 2026-12-23 代結案）：** qa 48 PASS／0 FAIL（commit a79f1e6d3）；qa 回報行未用結案標記致稽核誤判 ORPHAN，依 Reply 與 commit 核實後結案；判定交 pm。
