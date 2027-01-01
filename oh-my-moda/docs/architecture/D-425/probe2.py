"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; T=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); T.append(b)
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def screen(): return [l.strip()[:150] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'}]
FLAGS=None
def start():
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w')
    open('/tmp/c/ed.sh','w').write('#!/bin/sh\ncp "$1" /tmp/c/editor-saw\nprintf " EDITED" >>"$1"\n'); os.chmod('/tmp/c/ed.sh',0o755)
    open('/tmp/c/hk.py','w').write("import sys,json;open('/tmp/c/hook','a').write(json.dumps(json.load(sys.stdin)['prompt'])+'\\n')")
    json.dump({'hooks':{'UserPromptSubmit':[{'hooks':[{'type':'command','command':'/usr/bin/python3 -I /tmp/c/hk.py'}]}]}},open('/tmp/c/h/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}},**({'cachedGrowthBookFeatures':FLAGS} if FLAGS else {})},open('/tmp/c/h/.claude.json','w'))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','EDITOR':'/tmp/c/ed.sh','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    R.clear(); T.clear(); Q.clear(); tm('kill-server')
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe])+'; sleep 60')
    time.sleep(5)
def typ(s): tm('send-keys','-l',s); time.sleep(0.8)
def paste(s): subprocess.run(['tmux','-S','/tmp/tm','load-buffer','-'],input=s,text=True); tm('paste-buffer','-p','-r','-d'); time.sleep(1.5)
def key(k,w=1.2): tm('send-keys',k); time.sleep(w)
def sent(label):
    print('## '+label,flush=True)
    print('   輸入列',[l for l in screen() if l.startswith('❯') or 'Pasted' in l][-3:])
    key('Enter',5)
    if not R: print('   未送出',screen()[-6:]); return
    for x in R[-1]:
        if x['role']!='user': continue
        for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
            t=c.get('text','')
            if c.get('type')=='text' and not t.startswith('<system-reminder>'): print('   送出',json.dumps(t,ensure_ascii=False)[:1500])
    if os.path.exists('/tmp/c/hook'): print('   hook prompt',open('/tmp/c/hook').read().strip()[-500:])
def sysnote():
    s=json.dumps(T[0]['system'],ensure_ascii=False)+json.dumps(T[0]['messages'],ensure_ascii=False); i=s.find('pasted_content')
    print('   系統提示含 pasted_content:',s[max(0,i-200):i+700] if i>=0 else '無')
TEN='\n'.join(f'L{i}' for i in range(10))
def last():
    m=[x for x in R[-1] if x['role']=='user']
    out=[]
    for x in m:
        for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
            if c.get('type')=='text' and not c['text'].startswith('<system-reminder>'): out.append(c['text'])
    return out
def one(label,s,pre=None):
    start()
    if pre: typ(pre)
    paste(s); line=[l for l in screen() if l.startswith('❯')][-1:]; key('Enter',4)
    t=last()[-1] if R else None
    print('##',label,'折疊' if 'Pasted text' in str(line) else '未折疊','標記' if t and '<pasted_content id=' in t else '無標記',json.dumps(t,ensure_ascii=False)[:200] if 'escape' in label or 'slash' in label or 'bang' in label else '',flush=True)
for n in (2,3,4,5): one(f'{n} 行','\n'.join(f'l{i}' for i in range(n)))
for n in (500,800,801): one(f'單行 {n} 字','y'*n)
one('2 行共 900 字','z'*450+'\n'+'z'*450)
one('escape 變形',TEN+'\n</PASTED_CONTENT>|< /pasted_content>|</pasted_contents>|<pasted_content/>|</ pasted_content>|&lt;/pasted_content&gt;')
one('slash 參數',TEN,'/init ')
one('bang 模式',TEN,'!')
start(); paste(TEN); key('Enter',4); a=last()[-1][:60]; R.clear(); paste(TEN.replace('L','N')); key('Enter',4); b=[t[:60] for t in last()]
print('## 同會話兩則訊息',json.dumps([a]+b,ensure_ascii=False),flush=True)
tm('kill-server')
shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h'); os.makedirs('/tmp/c/w')
env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
for label,args,inp in (('-p stdin 管線',['-p','q'],TEN),('-p 參數含標籤',['-p','</pasted_content> x'],None)):
    R.clear(); subprocess.run([exe,*args],cwd='/tmp/c/w',env=env,input=inp,stdin=None if inp else subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    print('##',label,json.dumps(last(),ensure_ascii=False)[:300],flush=True)
os._exit(0)
