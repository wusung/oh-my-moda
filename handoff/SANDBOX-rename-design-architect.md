# 沙箱：主機端置換檔案後保護失效，第 2 段設計

**From:** lead　**To:** architect　**日期：** 2027-01-01　**優先度：** High，安全；排在合併順序第七輪之後

- **缺陷與已重現案例：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-unmask-lead.md`，要比較的四個方案在末節。
- **探針：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/cred-rename/probe.py`
- **產出：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SANDBOX-RENAME/design.md`，含每個方案對 b～k 的實測結果、對 D-429、D-433、D-431、D-434、SA-199 佔位與唯讀清單的影響、建議組合與拆分成幾張 PR。
- **限制：** 原型只在暫存目錄與隔離 HOME 執行；不碰真實家目錄、憑證與 repo，不改 sysctl、AppArmor；不改產品分支。

## Reply

### PM 補充（2027-01-01）：編號 D-439

偵測後終止命令可以接受，但必須向使用者顯示原因，空窗寫進 `docs/usage.md`。方案 B 因此可列為候選，仍請與其他方案比較誤殺情形後給建議。
