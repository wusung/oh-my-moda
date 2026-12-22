#!/usr/bin/env python3
"""sa210_pty.py: 在假 TTY 中運行 ommd，送入輸入並擷取輸出。

供 `tests/acceptance/SA-210.sh` 呼叫，作為 SA-210 互動佈局驗收的 pty 輔助程式。
不再依賴沙盒內的 `.sa210_pty.py`，由 repo 內此檔以絕對路徑呼叫。

用法:
    python3 sa210_pty.py <沙盒> <執行檔> <ommd 旗標...> -- "<輸入>" [<timeout>]

範例:
    python3 sa210_pty.py /tmp/sb ommd --permission-prompts auto -- "/exit\n" 15
"""
import fcntl
import os
import pty
import select
import struct
import sys
import termios
import time


def parse_args(argv):
    if len(argv) < 3:
        sys.stderr.write(
            "用法: sa210_pty.py <沙盒> <執行檔> <ommd 旗標...> -- '<輸入>' [<timeout>]\n"
        )
        sys.exit(2)
    sb = argv[0]
    bin_path = argv[1]
    try:
        sep = argv.index("--")
    except ValueError:
        sys.stderr.write("缺少 -- 分隔符\n")
        sys.exit(2)
    ommd_flags = argv[2:sep]
    rest = argv[sep + 1:]
    # 呼叫端以字面 \\n 表示 Enter。
    input_text = rest[0].replace("\\n", "\n") if len(rest) > 0 else ""
    timeout = float(rest[1]) if len(rest) > 1 else 30.0
    return sb, bin_path, ommd_flags, input_text, timeout


def run_pty(sb, bin_path, ommd_flags, input_text, timeout):
    cmd = [bin_path] + ommd_flags
    pid, master_fd = pty.fork()
    if pid == 0:
        # 子程序：在沙盒內執行 ommd，stdin/stdout/stderr 皆接到 pty
        # 固定 120x40：大小未知的終端不啟用固定底部區。
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        try:
            os.chdir(sb)
        except OSError:
            pass
        os.execvp(bin_path, cmd)
        os._exit(127)

    # 父程序：驅動 pty，累積輸出，在出現提示符後送輸入
    output = bytearray()
    deadline = time.time() + timeout
    input_sent = False
    try:
        while time.time() < deadline:
            remaining = deadline - time.time()
            if remaining <= 0:
                break
            r, _, _ = select.select([master_fd], [], [], min(0.2, remaining))
            if r:
                try:
                    data = os.read(master_fd, 4096)
                except OSError:
                    break
                if not data:
                    break
                output.extend(data)
                # 出現提示符後，送輸入（僅送一次；避免過早截斷歡迎畫面）
                if (
                    not input_sent
                    and input_text
                    and "❯ ".encode() in output
                ):
                    os.write(master_fd, input_text.encode("utf-8", "replace"))
                    input_sent = True
            # 子程序已退出則停止等待
            try:
                wpid, _status = os.waitpid(pid, os.WNOHANG)
                if wpid != 0:
                    break
            except ChildProcessError:
                break
        # 收殘餘輸出（子程序退出後的緩衝資料）
        while True:
            r, _, _ = select.select([master_fd], [], [], 0.1)
            if not r:
                break
            try:
                data = os.read(master_fd, 4096)
            except OSError:
                break
            if not data:
                break
            output.extend(data)
    finally:
        try:
            os.close(master_fd)
        except OSError:
            pass
        try:
            os.waitpid(pid, 0)
        except ChildProcessError:
            pass

    sys.stdout.buffer.write(bytes(output))
    sys.stdout.buffer.flush()


def main():
    sb, bin_path, ommd_flags, input_text, timeout = parse_args(sys.argv[1:])
    run_pty(sb, bin_path, ommd_flags, input_text, timeout)


if __name__ == "__main__":
    main()
