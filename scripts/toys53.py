from pathlib import Path
import time, subprocess as sp, ctypes as c, ctypes.wintypes as w, json,sys
u=c.windll.user32
u.SetThreadDpiAwarenessContext(c.c_void_p(-4))
def info(pid=None):
 a=[]
 @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
 def enum(h,_):
  n=w.DWORD()
  u.GetWindowThreadProcessId(h,c.byref(n))
  if (not pid or n.value==pid) and u.IsWindowVisible(h):
   t=c.create_unicode_buffer(128)
   u.GetClassNameW(h,t,128)
   if t.value not in ('PetCursor.Character','PetCursor.Yarn'):return True
   r=w.RECT()
   u.GetWindowRect(h,c.byref(r))
   a.append((t.value,n.value,h,r.left,r.top,r.right-r.left,r.bottom-r.top))
  return True
 u.EnumWindows(enum,0)
 return a


p=sp.Popen([str((Path(sys.argv[1] if len(sys.argv)>1 else 'dist')/'PetCursor.exe').resolve()),'--smooth-bench'],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.DEVNULL,text=True,encoding='utf8',errors='replace')
def send(line):p.stdin.write(line+'\n');p.stdin.flush()

try:
 for toy in range(9):
  cfg=dict(display=dict(language='en',show_cat=True,fps_limit=60),skin=dict(preset='rabbit',ball=[min(4,toy),3,1],groom_seconds=20),cat=dict(scale=.35),room_size=80,volume=0,world=True,adaptive=True,pet_variant=9,toy_variant=toy)
  send(json.dumps(cfg));time.sleep(.48)
  layers=info(p.pid)
  assert sorted(a[0] for a in layers)==['PetCursor.Character','PetCursor.Yarn'],layers
  assert all(min(a[5:])>12 for a in layers)
  print('toy',toy,'layer sizes',[a[5:] for a in layers])
 send('scene 0 400 300 900 960 300 940 1100 940 1600 940')
 send('visit');time.sleep(5.5)
finally:
 p.stdin.close();p.wait(8)
report=p.stdout.read()
print('visit responses',report.count('play island'))
assert p.returncode==0 and report.count('play island')==1
