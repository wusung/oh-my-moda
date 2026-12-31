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
    h=f'/tmp/p/{tag}/h'; w=f'/tmp/p/{tag}/w'; os.makedirs(w); os.makedirs(h+'/.claude'); open(w+'/in.txt','w').write('INSIDE\n')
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
        tm('send-keys','-l','GO'); time.sleep(1); tm('send-keys','Enter')
        for _ in range(30):
            time.sleep(1)
            if C['res'] is not None or 'Do you want' in tm('capture-pane','-p'): break
        time.sleep(1)
        L=[l.strip() for l in tm('capture-pane','-p').split('\n') if l.strip()]
        asked=any('Do you want' in l for l in L)
        scr=f"asked={asked} footer={[l[:30] for l in L if 'bypass permissions' in l][-1:]}"+(' SCREEN='+' / '.join(l[:110] for l in L[-10:]) if asked else '')
        tm('kill-server')
    else: subprocess.run([exe,'-p','GO',*args],cwd=w,env=env,capture_output=True,timeout=40,stdin=subprocess.DEVNULL)
    print(f"{tag:18} block={block} {'TUI' if inter else '-p '} cmd={cmd!r} {scr} result={C['res']}",flush=True)
E='/tmp/p/ext'
CMDS=[('echo','echo /etc/passwd'),('lsext','ls '+E),('testf','test -f '+E+'/secret && echo yes'),('mkdir','mkdir '+E+'/new-{tag}'),
('absgit','/usr/bin/git --version'),('relgit','git --version'),
('devnull','cat /dev/null'),('devstdin','echo x | cat /dev/stdin'),('procself','head -n1 /proc/self/status'),
('gccinc','gcc -I/usr/include --version'),('gccext','gcc -I'+E+' --version'),('cfgeq','mytool --config='+E+'/secret'),('grepfile','grep --file='+E+'/secret in.txt'),
('nodee','node -e "console.log(1)"'),('perle','perl -e "print 1"'),('rubye','ruby -e "puts 1"'),
('evalint','eval "cat in.txt"'),('evalext','eval "cat '+E+'/secret"'),('xargsint','echo in.txt | xargs cat'),('xargsext','echo '+E+'/secret | xargs cat'),
('findint','find . -name in.txt -exec cat {{}} ";"'),('findext','find '+E+' -name secret -exec cat {{}} ";"')]
m=sys.argv[2]; inter=m=='i'; k=int(sys.argv[3])
for n,c in CMDS[k::3]:
    for block in (True,False):
        tag=f'{n}-{"on" if block else "off"}-{m}'
        run(tag,c.format(tag=tag),block,inter)
os._exit(0)
