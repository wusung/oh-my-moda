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
    time.sleep(5); ENV.clear(); ENV.update(env)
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
ENV={}
def show(label): print('  ',label,[l for l in screen()][-16:],flush=True)
def title(): print('   終端標題',json.dumps(tm('display-message','-p','#{pane_title}').strip(),ensure_ascii=False))
for label,pre in (('看 ','see '),('只有貼上','')):
    start(); 
    if pre: typ(pre)
    paste(TEN); key('Enter',6); print('##',label); title()
    typ('second'); key('Enter',5)
    key('Escape',0.5); key('Escape',2); show('rewind 選單')
    key('Up'); key('Enter',2); show('rewind 選舊訊息'); key('Enter',3); show('還原後輸入列')
    key('Enter',5)
    if R: print('   還原後送出',json.dumps([c.get('text','')[:200] for x in R[-1] if x['role']=='user' for c in (x['content'] if isinstance(x['content'],list) else [{'text':x['content']}]) if not c.get('text','').startswith('<system-reminder>')],ensure_ascii=False)[:500])
    tm('kill-server')
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in ENV.items()]+[exe,'--resume'])+'; sleep 60'); time.sleep(6); show('--resume 清單'); title()
    import glob
    for f in glob.glob('/tmp/c/h/.claude/projects/*/*.jsonl'):
        for l in open(f):
            j=json.loads(l)
            if j.get('type') in ('summary','last-prompt','custom-title','ai-title','queue-operation'): print('   存檔',l.strip()[:300])
tm('kill-server'); os._exit(0)
