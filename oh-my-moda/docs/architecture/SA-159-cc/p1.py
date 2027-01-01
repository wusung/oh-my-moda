import os,subprocess,sys,json,time
exe=sys.argv[1]; os.makedirs('/tmp/c/bin'); os.makedirs('/tmp/c/h'); os.makedirs('/tmp/c/w')
for n in ('x-terminal-emulator','xterm','gnome-terminal','fake-term'):
    open('/tmp/c/bin/'+n,'w').write('#!/usr/bin/python3\nimport sys,json,os\nopen("/tmp/c/argv","a").write(json.dumps({"term":os.path.basename(sys.argv[0]),"argv":sys.argv[1:],"cwd":os.getcwd()})+chr(10))\n'); os.chmod('/tmp/c/bin/'+n,0o755)
env={'HOME':'/tmp/c/h','PATH':'/tmp/c/bin:/usr/bin:/bin','LANG':'C.UTF-8','DISPLAY':':99','TERMINAL':'/tmp/c/bin/fake-term','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1'}
def run(label,uri,extra=()):
    if os.path.exists('/tmp/c/argv'): os.remove('/tmp/c/argv')
    r=subprocess.run([exe,'--handle-uri',uri,*extra],env=env,capture_output=True,text=True,timeout=30,stdin=subprocess.DEVNULL); time.sleep(0.7)
    a=open('/tmp/c/argv').read().strip()[:900] if os.path.exists('/tmp/c/argv') else None
    print(f'## {label}: {uri[:120]!r} rc={r.returncode} err={(r.stderr or r.stdout).strip()[:250]!r}\n   terminal={a}',flush=True)
B='claude-cli://open?'
run('基本',B+'q=hello%20world&cwd=/tmp/c/w')
run('加號',B+'q=a+b%2Bc&cwd=/tmp/c/w')
run('未知參數',B+'q=x&zzz=1&cwd=/tmp/c/w')
run('重複 q',B+'q=first&q=second&cwd=/tmp/c/w')
run('重複 cwd',B+'q=x&cwd=/tmp/c/w&cwd=/tmp')
run('cwd 不存在',B+'q=x&cwd=/tmp/c/nope')
run('cwd 相對',B+'q=x&cwd=rel')
run('cwd 是檔案',B+'q=x&cwd=/etc/hostname')
run('超長',B+'q='+'A'*5001+'&cwd=/tmp/c/w')
run('5000',B+'q='+'A'*5000+'&cwd=/tmp/c/w')
run('斜線',B+'q=%2Fclear&cwd=/tmp/c/w')
run('驚嘆號',B+'q=%21echo%20x&cwd=/tmp/c/w')
run('控制字元',B+'q=a%1b%5B31mb&cwd=/tmp/c/w')
run('零寬',B+'q=a%E2%80%8Bb&cwd=/tmp/c/w')
