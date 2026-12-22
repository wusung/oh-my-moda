#!/usr/bin/env -S python3 -I
"""`ommd --version` 輸出解析（REBRAND-version-check，2026-12-22）：出版／部署／回歸腳本共用，版號一律完全相等。

接受兩種格式（整段輸出去掉結尾換行後須恰好一行、完全符合其一；其他一律不符）：
  舊：`oh-my-moda-cli <版號>`      v0.8.0～v0.10.0 版號線（clap 預設：<package name> <version>）
  新：`<版號> (oh my jet)`         PR #573（REBRAND-oh-my-jet-1）起的 main，對標 CC `<版號> (Claude Code)`
<版號>＝X.Y.Z[-<prerelease>]（各段數字不得前導零；prerelease 為以「.」分隔的 [0-9A-Za-z-]+）。
不放寬成「包含」：前後多字、多行、套件名不符、括號內不是 oh my jet → 不符。

用法（bash）：
  ommd_version.py parse           stdin＝--version 輸出 → 印版號（exit 0）｜不符 exit 1、不印
  ommd_version.py check <版號>    stdin＝--version 輸出 → 解析出的版號＝<版號> exit 0｜否則 exit 1、不印
Python：parse(text) → 版號｜None；matches(text, ver) → bool；expected(ver) → 訊息用的兩種格式說明；
  like(sample, ver) → 依 sample 的格式寫出 ver 的 --version（sample 不符兩種格式 → None）。
"""
import re
import sys

PKG = "oh-my-moda-cli"
BRAND = "oh my jet"
_N = r"(?:0|[1-9][0-9]*)"
SEMVER = rf"{_N}\.{_N}\.{_N}(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
RE_OLD = re.compile(rf"{re.escape(PKG)} ({SEMVER})")
RE_NEW = re.compile(rf"({SEMVER}) \({re.escape(BRAND)}\)")


def _line(text):
    if not isinstance(text, str):
        return None
    s = text[:-1] if text.endswith("\n") else text
    return None if ("\n" in s or "\r" in s) else s


def parse(text):
    s = _line(text)
    if s is None:
        return None
    for rx in (RE_OLD, RE_NEW):
        m = rx.fullmatch(s)
        if m:
            return m.group(1)
    return None


def matches(text, ver):
    return bool(ver) and parse(text) == ver


def expected(ver):
    return f"「{PKG} {ver}」或「{ver} ({BRAND})」"


def like(sample, ver):
    s = _line(sample)
    if s is None:
        return None
    if RE_OLD.fullmatch(s):
        return f"{PKG} {ver}"
    if RE_NEW.fullmatch(s):
        return f"{ver} ({BRAND})"
    return None


def main(argv):
    if argv[:1] == ["parse"] and len(argv) == 1:
        v = parse(sys.stdin.read())
        if v is None:
            return 1
        print(v)
        return 0
    if argv[:1] == ["check"] and len(argv) == 2:
        return 0 if matches(sys.stdin.read(), argv[1]) else 1
    print("用法：ommd_version.py parse | check <版號>（stdin＝ommd --version 輸出）", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
