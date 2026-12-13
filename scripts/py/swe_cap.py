#!/usr/bin/env -S python3 -I
"""swe 同時上限（CAP）動態調整（使用者 2026-12-13：「給我指令 以後讓我可以動態改這個數量」）。

資源上限屬使用者決策：只給使用者用；moda／ommd-moda agent 工作階段（ANTHROPIC_BASE_URL 或 OMMD_BASE_URL
＝http://127.0.0.1:4000，同 lib-roles.sh is_agent_session）執行 set → FAIL。
設定檔：<root>/docs/coordination/.pump/swe-cap（gitignore；內容一個 1～9 的整數）。
讀取方：lib-roles.sh（CAP：pump.sh、patrol.sh、swe-redo-start.sh、herdr-prompt-guard.sh）、work_audit.py swe_cap()。
檔案不存在或內容不合法 → 預設 DEFAULT（2）。改完下一輪推進器／hook 即生效，不需重啟。

用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py [show]
      python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py set <1-9>
      python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py reset      （刪設定檔，回預設）
根目錄：本檔所在 repo（測試以環境 OMMD_TEST_ROOT 注入）。
最後一行：SWE-CAP <n>（show；預設時附「（預設）」）| SWE-CAP SET <舊>→<新> | SWE-CAP FAIL <原因>（exit 0／0／1；參數錯誤 exit 2）
"""
import os
import re
import sys
import time
from pathlib import Path

DEFAULT = 2
VALID = re.compile(r"[1-9]")


def root():
    return Path(os.environ.get("OMMD_TEST_ROOT") or Path(__file__).resolve().parents[2])


def cap_file(r):
    return Path(r) / "docs" / "coordination" / ".pump" / "swe-cap"


def read_cap(r):
    """(上限, 是否來自設定檔)。"""
    try:
        s = cap_file(r).read_text(encoding="utf-8").strip()
    except OSError:
        return DEFAULT, False
    return (int(s), True) if VALID.fullmatch(s) else (DEFAULT, False)


def agent_session():
    return "http://127.0.0.1:4000" in (os.environ.get("ANTHROPIC_BASE_URL", ""), os.environ.get("OMMD_BASE_URL", ""))


def log(r, msg):
    p = Path(r) / "docs" / "coordination" / "patrol.log"
    try:
        with open(p, "a", encoding="utf-8") as fh:
            fh.write(f"{time.strftime('%F %T')} [swe-cap] {msg}\n")
    except OSError:
        pass


def main(argv):
    r = root()
    cmd = argv[0] if argv else "show"
    if cmd == "show" and len(argv) <= 1:
        n, own = read_cap(r)
        print(f"SWE-CAP {n}" + ("" if own else "（預設）"))
        return 0
    if cmd not in ("set", "reset") or (cmd == "set" and (len(argv) != 2 or not VALID.fullmatch(argv[1]))) or (cmd == "reset" and len(argv) != 1):
        print("用法：swe_cap.py [show] | set <1-9> | reset", file=sys.stderr)
        return 2
    if agent_session():
        print("SWE-CAP FAIL swe 上限屬使用者決策（資源上限），agent 工作階段不得修改")
        return 1
    old, _ = read_cap(r)
    f = cap_file(r)
    if cmd == "reset":
        f.unlink(missing_ok=True)
        new = DEFAULT
    else:
        new = int(argv[1])
        f.parent.mkdir(parents=True, exist_ok=True)
        tmp = f.with_name(".swe-cap.tmp")
        tmp.write_text(f"{new}\n", encoding="utf-8")
        tmp.replace(f)
    log(r, f"swe 上限 {old} → {new}（使用者以 swe_cap.py {cmd}）")
    print(f"SWE-CAP SET {old}→{new}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
