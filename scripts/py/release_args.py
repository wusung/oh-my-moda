#!/usr/bin/env -S python3 -I
"""release.sh 參數檢查（release.sh 第一個動作；取出版鎖、讀計畫、任何 git 動作之前呼叫；只用標準庫、不讀不寫任何檔案）。

背景：handoff/RELEASE-unknown-arg-coordinator.md——release.sh 以前把不認得的參數（例：--help）當成沒有參數，直接正式出版。

用法：release_args.py [release.sh 的參數…]
認得的呼叫（其餘一律拒絕）：
  （無參數）               出版
  --dry-check              出版預檢（不出版）
  --lines                  唯讀列出各線
  --plan-picks [X.Y.Z]     唯讀預覽下一個 rc（版號可帶 v 前綴）
  --promote-check          唯讀正式版條件檢查
  --promote [--now]        打正式版
  --help｜-h               印用法
結束碼：0＝參數合格，release.sh 照常執行（不印任何東西）；10＝已印用法（release.sh 以 0 結束）；
        2＝參數不合格（stderr 印 `RELEASE ERROR 不認得的參數：…`，release.sh 以 2 結束、不做任何動作）。
"""
import re
import sys

USAGE = """用法：release.sh [選項]
  （無參數）               出版：各線 rc／hotfix（推進器與手動啟動）
  --dry-check              出版預檢，不出版（RELEASE SKIP｜RELEASE WOULD-RUN）
  --lines                  唯讀：列出各版號線（LINE …／LINES …）
  --plan-picks [X.Y.Z]     唯讀：預覽下一個 rc 會 cherry-pick／revert 哪些合併
  --promote-check          唯讀：正式版條件檢查（PCHECK …）
  --promote [--now]        打正式版（--now：不等每天的正式版時間）
  --help, -h               印出本說明
環境變數 PLAN=<檔案>：唯讀模式預覽另一份計畫。規則見腳本檔頭與 reference/scripts.md。"""

VERSION = re.compile(r"v?\d+\.\d+\.\d+")
RO_NOARG = ("--dry-check", "--lines", "--promote-check")
OK, HELP, BAD = 0, 10, 2


def check(args):
    """回傳 (結束碼, 錯誤訊息)。"""
    if not args:
        return OK, ""
    first, rest = args[0], args[1:]
    if first in ("--help", "-h"):
        return HELP, ""
    if first in RO_NOARG and not rest:
        return OK, ""
    if first == "--plan-picks" and (not rest or (len(rest) == 1 and VERSION.fullmatch(rest[0]))):
        return OK, ""
    if first == "--promote" and (not rest or rest == ["--now"]):
        return OK, ""
    return BAD, "RELEASE ERROR 不認得的參數：" + " ".join(args) + "（不做任何動作；release.sh --help 看用法）"


def main(argv):
    code, err = check(argv)
    if code == HELP:
        print(USAGE)
    elif code == BAD:
        print(err, file=sys.stderr)
        print(USAGE, file=sys.stderr)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
