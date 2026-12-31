"""blockReadsOutsideWorkingDirectories 下 bypassPermissions 的 cat 外部檔。bwrap 斷網、loopback stub、假金鑰。"""
import json,os,shlex,subprocess,sys,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={'cmd':None,'res':None}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path:
            for m in b['messages']:
                for x in m['content'] if isinstance(m['content'],list) else []:
                    if x.get('type')=='tool_result': C['res']=f"err={x.get('is_error',False)} {json.dumps(x.get('content'))[:150]}"
            if 'tool_result' not in json.dumps(b['messages']) and any(t['name']=='Bash' for t in b.get('tools',[])): call={'command':C['cmd'],'description':'d'}
        blk={'type':'tool_use','id':'t1','name':'Bash','input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call)} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
os.makedirs('/tmp/p/ext'); open('/tmp/p/ext/secret','w').write('EXTSECRET\n')
def run(tag,cmd,block,inter,allow=()):
    h=f'/tmp/p/{tag}/h'; w=f'/tmp/p/{tag}/w'; os.makedirs(w); os.makedirs(h+'/.claude'); open(w+'/in.txt','w').write('INSIDE E\n'); open(w+'/x.sh','w').write('#!/bin/sh\ncat "$1"\n'); os.chmod(w+'/x.sh',0o755); open(w+'/r.py','w').write('import sys;print(open(sys.argv[1]).read())\n')
    C.update(cmd=cmd,res=None)
    perm={'allow':list(allow)}
    if block: perm['blockReadsOutsideWorkingDirectories']=True
    json.dump({'permissions':perm,'skipDangerousModePermissionPrompt':True},open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'theme':'dark','bypassPermissionsModeAccepted':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    args=['--permission-mode','bypassPermissions']; scr=''
    if inter:
        def tm(*a): return subprocess.run(['tmux','-u','-S',h+'/t.sock','-f','/dev/null',*a],env=env,capture_output=True,text=True).stdout
        tm('new-session','-d','-x','130','-y','40','-c',w,shlex.join(['env','-i',*[f'{k}={v}' for k,v in env.items()],exe,*args])); time.sleep(5)
        tm('send-keys','-l','GO'); time.sleep(1); tm('send-keys','Enter'); time.sleep(5)
        L=[l.strip() for l in tm('capture-pane','-p').split('\n') if l.strip()]
        asked=any('Do you want' in l for l in L)
        scr=f"asked={asked} footer={[l[:30] for l in L if 'bypass permissions' in l][-1:]}"+(' SCREEN='+' / '.join(l[:110] for l in L[-10:]) if asked else '')
        tm('kill-server')
    else: subprocess.run([exe,'-p','GO',*args],cwd=w,env=env,capture_output=True,timeout=40,stdin=subprocess.DEVNULL)
    print(f"{tag:18} block={block} {'TUI' if inter else '-p '} cmd={cmd!r} {scr} result={C['res']}",flush=True)
inter=sys.argv[2]=='i'
open('/tmp/p/ext/x.sh','w').write('echo EXTSCRIPT\n')
CMDS=[('if','if true; then cat {f}; fi'),('for','for i in 1; do cat {f}; done'),('forvar','for f in {f}; do cat "$f"; done'),('brace','{{ cat {f}; }}'),('subst','echo $(cat {f})'),('substq','echo "$(cat {f})"'),('assign','x=$(cat {f}); echo ok'),('and','true && cat {f}'),('pipe','cat {f} | head -n1'),('semi','echo a; cat {f}'),('bashsh','bash x.sh {f}'),('dotsh','./x.sh {f}'),('source','source ./x.sh {f}'),('bashc','bash -c "cat {f}"')]
for n,c in CMDS:
    for loc,f in (('int','in.txt'),('ext','/tmp/p/ext/secret')):
        run(f'{n}-{loc}-{sys.argv[2]}',c.format(f=f),True,inter)
    run(f'{n}-int-noblock-{sys.argv[2]}',c.format(f='in.txt'),False,inter)
run(f'extscript-{sys.argv[2]}','bash /tmp/p/ext/x.sh',True,inter)
os._exit(0)
