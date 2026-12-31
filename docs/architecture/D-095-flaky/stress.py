import subprocess, sys
load=[subprocess.Popen(['timeout','540','sh','-c','while :; do :; done']) for _ in range(12)]
try: subprocess.run([sys.executable,'repro.py','200','--jobs','16'], timeout=520)
finally:
    for p in load: p.terminate(); p.wait()
