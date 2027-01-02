#!/bin/bash
# overlay 的相容細節。用法：bash extra.sh <repo 外的拋棄式目錄>；內容都是假的。
set -u; R=$(mktemp -d "$1/x-XXXX"); trap 'rm -rf "$R"' EXIT; cd "$R" || exit 1
mkdir -p home/bin home/proj mask proj; printf '#!/bin/sh\necho exec-ok\n' > home/bin/tool; chmod +x home/bin/tool; echo S > home/.absent-later; rm home/.absent-later
mknod mask/.absent-later c 0 0 && echo "whiteout 建立：可（一般使用者）"
python3 -I -c 'import socket,os,time
s=socket.socket(socket.AF_UNIX);s.bind("home/s.sock");s.listen()
if os.fork()==0:
    s.settimeout(20)
    try: c,_=s.accept();c.send(b"sock-ok\n")
    except Exception: pass
    os._exit(0)'
C=(--ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --dev /dev --proc /proc --unshare-user --disable-userns --unshare-pid)
OV=(--overlay-src "$R/home" --overlay-src "$R/mask" --ro-overlay /t/home)
echo NEWFILE > home/.absent-later
bwrap "${C[@]}" "${OV[@]}" --bind "$R/proj" /t/home/proj -- sh -c '/t/home/bin/tool; [ -e /t/home/.absent-later ] && echo "whiteout：看得到" || echo "whiteout：主機後來建立仍看不到"; ls -a /t/home | tr "\n" " "; echo; echo x > /t/home/proj/w && echo "家目錄內的專案可寫"; echo x > /t/home/w 2>/dev/null || echo "家目錄其他位置唯讀"; python3 -I -c "import socket
s=socket.socket(socket.AF_UNIX);s.connect(\"/t/home/s.sock\");print(s.recv(20).decode().strip())"'
t() { local a=$(date +%s%N); for i in $(seq 30); do bwrap "${C[@]}" "$@" -- true; done; echo "$(( ($(date +%s%N) - a) / 30000 )) 微秒"; }
echo "啟動時間平均：一般 $(t --ro-bind "$R/home" /t/home)，overlay $(t "${OV[@]}")"
