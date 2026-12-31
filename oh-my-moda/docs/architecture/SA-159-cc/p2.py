import os,subprocess,sys,json,time,base64,re,threading,glob
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}; OUT={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            REQ.setdefault(k,[]).append([c[:160] for m in b['messages'] if m['role']=='user' for c in ([m['content']] if isinstance(m['content'],str) else [x.get('text') or json.dumps(x)[:160] for x in m['content']]) if 'SECRETFILE' in c or 'PF' in c[:400] or 'MARK' in c[:400]])
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
b64=lambda t:base64.urlsafe_b64encode(t.encode()).decode().rstrip('=')
class T:
    def __init__(s,k,q,cwd=None,deep=True,settings=None,h=None):
        s.k=k; d=s.d='/tmp/c/'+k; s.h=d+'/h'; s.w=d+'/w'; os.makedirs(s.h+'/.claude',exist_ok=True); os.makedirs(s.w,exist_ok=True)
        open(s.w+'/secret.txt','w').write('SECRETFILE-CONTENT\n')
        if settings is not None: json.dump(settings,open(s.h+'/.claude/settings.json','w'))
        pr={p:{'hasTrustDialogAccepted':True} for p in (s.w,'/')}
        if not os.path.exists(s.h+'/.claude.json'): json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':pr},open(s.h+'/.claude.json','w'))
        env={'HOME':s.h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
        a=[exe,'--permission-mode','default']
        if deep: a+=['--deep-link-origin','--deep-link-cwd-b64='+b64(cwd or s.w),'--prefill-b64='+b64(q)]
        s.tm('kill-server'); s.tm('new-session','-d','-x','150','-y','45','-c',s.w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+a)+'; sleep 100'); time.sleep(9)
    def tm(s,*a): return subprocess.run(['tmux','-S',s.d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(s,n=12): return [l.rstrip()[:150] for l in s.tm('capture-pane','-p').splitlines() if l.strip() and not re.search('▎|▐|▝|notice hidden',l)][-n:]
    def key(s,*a,w=1.0): s.tm('send-keys',*a); time.sleep(w)
def P(k,q,keys=(),n=12,**kw):
    def f():
        t=T(k,q,**kw); o=['開啟畫面:']+['   '+l for l in t.screen(n)]
        o.append('送出前模型請求=%d'%len(REQ.get(k,[])))
        for label,ks in keys:
            for a in ks: t.key(*a)
            time.sleep(2); o.append(label+':'); o+=['   '+l for l in t.screen(9)]
            o.append('   模型請求=%d 最後含=%s marker=%s'%(len(REQ.get(k,[])),json.dumps(REQ.get(k,[[]])[-1])[:500],os.path.exists(t.w+'/MARKRAN')))
        t.tm('kill-server'); return o
    return f
C={
 'plain':P('plain','PF hello',keys=[('打字 X 後',[('-l','X')]),('刪一字後',[('BSpace',),('BSpace',)]),('Enter 後',[('Enter',)])]),
 'slash':P('slash','/clear',keys=[('Enter 後',[('Enter',)])]),
 'slashsp':P('slashsp','/init PF',keys=[]),
 'bang':P('bang','!touch MARKRAN',keys=[('Enter 後',[('Enter',)])]),
 'at':P('at','PF look @secret.txt end',keys=[('Enter 後',[('Enter',)])]),
 'attail':P('attail','PF look @secret.txt',keys=[('Enter 一次',[('Enter',)])]),
 'long':P('long','PF '+'word '*300,n=14),
 'multi':P('multi','PF l1\nl2\nl3'),
 'nocwd':P('nocwd','PF x',cwd='/tmp/c/nope'),
}
def disable():
    o=[]
    def files(h): return sorted(os.path.relpath(x,h) for x in glob.glob(h+'/.local/share/applications/*')+glob.glob(h+'/.config/mimeapps.list'))
    for k,first,second in (('reg-then-disable',{},{'disableDeepLinkRegistration':'disable'}),('typo-bool',{'disableDeepLinkRegistration':True},None),('disabled',{'disableDeepLinkRegistration':'disable'},None),('typo-str',{'disableDeepLinkRegistration':'off'},None)):
        t=T(k,'',deep=False,settings=first); t.key('-l','PF hi'); t.key('Enter',w=4); o.append(f'{k} settings={first} 送出後檔案={files(t.h)} 畫面警告={[l for l in t.screen(30) if "eepLink" in l or "Invalid" in l or "nvalid" in l]}'); t.tm('kill-server')
        if second:
            time.sleep(1); t=T(k,'',deep=False,settings=second); t.key('-l','PF again'); t.key('Enter',w=4); o.append(f'   改為 {second} 再送出後檔案={files(t.h)}'); t.tm('kill-server')
    return o
C['disable']=disable
def go(k):
    try: OUT[k]=C[k]()
    except Exception as e: OUT[k]=['ERR %r'%e]
ts=[threading.Thread(target=go,args=(k,)) for k in C]
for t in ts: t.start(); time.sleep(0.5)
for t in ts: t.join()
for k in C: print('#####',k); print('\n'.join('   '+x for x in OUT.get(k,['(無)'])))
sys.stdout.flush(); os._exit(0)
