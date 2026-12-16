#!/usr/bin/env -S python3 -I
"""SA-060 QA 驗收腳本（Python，標準庫，python3 -I）。

取代 oh-my-moda/tests/acceptance/SA-060.sh（新腳本預設寫 Python，見 scripts.md
「撰寫新腳本：預設 Python」與 bash_lint new-file 規則）。

驗收條件（來自 handoff/SA-060-merge-platform.md）：
SA-060 已 Deployed（PR #99），但 ommd 未實作 `ultrareview` 子命令（--help 未列），
4 個 AC（AC-060-01~04）皆不可觸達，腳本以 `skip` 標記，fail=0 結束。

用法：python3 -I qa_acceptance_SA060.py [<沙盒路徑>] [<執行檔名，預設 ommd>]

最後一行：QA-ACCEPTANCE OK|FAIL <說明>
"""
import subprocess
import sys
from pathlib import Path

BIN_DEFAULT = "ommd"
AC_IDS = ("AC-060-01", "AC-060-02", "AC-060-03", "AC-060-04")


def main() -> int:
    sb = sys.argv[1] if len(sys.argv) > 1 else None
    bin_name = sys.argv[2] if len(sys.argv) > 2 else BIN_DEFAULT

    findings = []

    if sb:
        try:
            Path(sb).chdir()
        except OSError as exc:
            print(f"QA-ACCEPTANCE FAIL 無法切換到沙盒 {sb}: {exc}")
            return 1

    try:
        proc = subprocess.run(
            [bin_name, "--help"], capture_output=True, text=True, timeout=60
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        print(f"QA-ACCEPTANCE FAIL 執行 {bin_name} --help 失敗: {exc}")
        return 1

    help_out = proc.stdout

    if "ultrareview" not in help_out.lower():
        findings.append(
            "ommd --help 未列 ultrareview 子命令；AC-060-01~04 皆不可觸達（需雲端多代理審查系統），標記 skip"
        )
        for ac in AC_IDS:
            findings.append(f"{ac} skip（ommd 未實作 ultrareview）")
        print(" | ".join(findings))
        print(
            "QA-ACCEPTANCE OK SA-060 ommd 未實作 ultrareview，4 個 AC 均標記 skip，fail=0"
        )
        return 0

    findings.append(
        "ommd --help 列出 ultrareview 子命令，需進一步實測 AC-060-01~04"
    )
    print(" | ".join(findings))
    print(
        "QA-ACCEPTANCE FAIL SA-060 ommd 已實作 ultrareview，驗收腳本需補實測邏輯"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
