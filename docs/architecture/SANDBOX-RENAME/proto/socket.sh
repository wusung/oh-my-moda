#!/usr/bin/env bash
cd "$1"
python3 -I -c 'import socket,os
s=socket.socket(socket.AF_UNIX);s.bind("home/s.sock");s.listen()
if os.fork()==0:
    s.settimeout(6)
    try:
        while True: c,_=s.accept();c.send(b"sock-ok");c.close()
    except Exception: pass
    os._exit(0)'
P='import socket
s=socket.socket(socket.AF_UNIX);s.connect("/t/home/s.sock");print(s.recv(20).decode())'
C="--ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 --dev /dev --proc /proc --unshare-user --disable-userns"
O="--overlay-src $1/home --overlay-src $1/mask --ro-overlay /t/home"
echo "一般掛載：$(bwrap $C --ro-bind $1/home /t/home -- /usr/bin/python3 -I -c "$P" 2>&1 | tail -1)"
echo "overlay：$(bwrap $C $O -- /usr/bin/python3 -I -c "$P" 2>&1 | tail -1)"
echo "overlay＋掛回 socket：$(bwrap $C $O --ro-bind $1/home/s.sock /t/home/s.sock -- /usr/bin/python3 -I -c "$P" 2>&1 | tail -1)"
