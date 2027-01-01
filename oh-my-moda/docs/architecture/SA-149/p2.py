"""SA-149：兩個 CC 會話同一沙盒。stub 以 base URL 路徑分辨會話。"""
import json,os,shutil,subprocess,sys,threading,time,shlex,glob,stat
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q={}; R={}; T={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); tag=self.path.split('/')[2]; call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.setdefault(tag,[]).append(b['messages']); T[tag]=b
            if Q.get(tag): call=Q[tag].pop(0)
        blk={'type':'tool_use','id':f'toolu_{tag}{len(R.get(tag,[]))}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER-'+tag}
        ev=[('message_start',{'message':{'id':f'm{tag}{time.time()}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
H='/tmp/c/h'
def fresh(user=None):
    tm('kill-server'); time.sleep(1)
    shutil.rmtree('/tmp/c',True); [shutil.rmtree(p,True) for p in glob.glob('/tmp/cc-*')]
    os.makedirs(H+'/.claude'); os.makedirs('/tmp/c/wa'); os.makedirs('/tmp/c/wb'); open('/tmp/c/wb/a.txt','w').write('FILEBODY')
    json.dump({'skipDangerousModePermissionPrompt':True,**(user or {})},open(H+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True} for w in ('/tmp/c/wa','/tmp/c/wb')}},open(H+'/.claude.json','w'))
    Q.clear(); R.clear(); T.clear()
def env(tag): return {'HOME':H,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def start(tag,name,mode='default',args=()):
    a=['env','-i']+[f'{k}={v}' for k,v in env(tag).items()]+[exe,'--name',name,'--permission-mode',mode,'--debug-file',f'/tmp/c/dbg-{tag}',*args]
    tm('new-session','-d','-s',tag,'-x','150','-y','45','-c',f'/tmp/c/w{tag.lower()[0]}',shlex.join(a)+'; sleep 90')
def screen(tag,n=14): return [l.strip()[:200] for l in tm('capture-pane','-p','-t',tag).splitlines() if l.strip() and set(l.strip())!={'─'}][-n:]
def say(tag,text): tm('send-keys','-t',tag,'-l',text); time.sleep(1); tm('send-keys','-t',tag,'Enter')
def key(tag,*k): tm('send-keys','-t',tag,*k); time.sleep(3)
def results(tag):
    out=[]
    for m in R.get(tag,[])[-1:]:
        for x in m:
            for c in (x['content'] if isinstance(x['content'],list) else []):
                if c.get('type')=='tool_result': out.append(c['content'] if isinstance(c['content'],str) else json.dumps(c['content'],ensure_ascii=False))
    return out
def peer(tag):
    out=[]
    for i,m in enumerate(R.get(tag,[])):
        for x in m:
            for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
                t=c.get('text','') if c.get('type')=='text' else ''
                if ('MSG' in t or 'cross-session' in t.lower() or 'peer' in t.lower()) and '# Environment' not in t and (x['role'],t) not in out: out.append((x['role'],t))
    return out
def send(to,msg,**k): return ('SendMessage',{'to':to,'message':msg,'summary':'s',**k})
def pair(a_mode='default',b_mode='default',user=None,b_args=(),a_args=()):
    fresh(user); start('A','alpha',a_mode,a_args); start('B','beta',b_mode,b_args); time.sleep(8)
def go(calls,wait=7): Q['A']=list(calls); say('A','go'); time.sleep(wait)
def got(tag,m): return any(m in t for _,t in peer(tag))
def mode_of(tag,m):
    import re
    for _,t in peer(tag):
        g=re.search(r'<cross-session-message[^>]*>',t)
        if g and m in t: return g.group(0)
def notices(tag): return [t[:600] for _,t in peer(tag) if 'delivery notice' in t.lower()]
def rep(title,m):
    print(f'### {title}: B 收到={got("B",m)} {mode_of("B",m) or ""}'); print('  B 畫面',screen('B',11)); print('  A 通知',notices('A')[-1:], [l for l in screen('A',14) if 'deliver' in l.lower() or 'held' in l.lower() or 'expire' in l.lower()])
for a,b in [('default','bypassPermissions'),('bypassPermissions','bypassPermissions'),('bypassPermissions','default'),('acceptEdits','default'),('dontAsk','bypassPermissions'),('plan','bypassPermissions'),('auto','bypassPermissions')]:
    pair(a,b); go([send('beta','MSG1 mx')],8); rep(f'A={a} B={b}','MSG1')
print('=== 對話框操作（A default → B bypass）')
pair('default','bypassPermissions'); go([send('beta','MSG1 approve-me\nL2')]); rep('held','MSG1'); key('B','1'); key('B','Enter') if not got('B','MSG1') else None; rep('按 1','MSG1')
go([send('beta','MSG2 deny-me')]); rep('第二則','MSG2'); key('B','Down'); print('  游標下移',screen('B',8)); key('B','Escape'); time.sleep(4); rep('Esc','MSG2')
go([send('beta','MSG3 third')]); key('B','Down'); key('B','Down'); print('  下移兩次',screen('B',9)); key('B','Enter'); print('  Enter 後',screen('B',9)); key('B','Enter'); rep('選第三項','MSG3')
go([send('beta','MSG4 after-always')]); rep('之後一則','MSG4')
print('=== 逾時（CLAUDE_CODE_USER_DIALOG_TIMEOUT_MS=8000）')
_e=env
env=lambda t:{**_e(t),**({'CLAUDE_CODE_USER_DIALOG_TIMEOUT_MS':'8000'} if t=='B' else {})}
pair('default','bypassPermissions'); go([send('beta','MSG1 expire')],5); rep('held','MSG1'); time.sleep(14); rep('逾時後','MSG1'); print('  A 畫面',screen('A',10)); env=_e
tm('kill-server'); os._exit(0)
