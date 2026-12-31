"""Offscreen smoke test of the Windows release. Run python scripts/marine541.py dist."""
import json
from pathlib import Path
import statistics
import subprocess
import sys
import time
import threading

def replay(exe, skin, scale, cap, seconds, *, eco=False, idle=False):
    settings = dict(display=dict(show_cat=True, fps_limit=cap, language="en"),
                    skin=dict(preset="dog",ball=[5,1,1],groom_seconds=20, low_power=eco),
                    cat=dict(scale=scale),room_size=80,volume=0,world=False,
                    adaptive=True,pet_variant=skin,toy_variant=0)
    with subprocess.Popen([str(exe),"--smooth-bench"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, text=True, encoding="utf8",errors="replace") as child:
        log=[]
        reader=threading.Thread(target=lambda: log.extend(child.stderr))
        reader.start()
        try:
            def send(line):
                child.stdin.write(line+"\n")
                child.stdin.flush()
            send(json.dumps(settings))
            if idle:
                time.sleep(seconds)
            else:
                time.sleep(0.25)
                send("reef-feed")
                time.sleep(0.18)
                send("reef-swirl")
                time.sleep(seconds)
            child.stdin.close()
            child.wait(timeout=8)
            out=child.stdout.read()
            reader.join()
            err="".join(log)
        except BaseException:
            child.kill()
            child.wait()
            raise
    pixels = next((list(map(int,line.split()[1:])) for line in err.splitlines() if line.startswith("pixels ")),[])
    assert child.returncode==0 and "applied" in out and pixels and min(pixels[1:])>=12,(skin,out,err[-300:])
    stamps=[int(line.split()[1]) for line in err.splitlines() if line.startswith("present ") and int(line.split()[2])==skin]
    if idle:
        stamps=[t for t in stamps if t>10_300_000]
    else:
        stamps=stamps[2:]
    assert len(stamps)>3,(skin,stamps,out)
    fps=(len(stamps)-1)*1e6/(stamps[-1]-stamps[0])
    gaps=sorted((b-a)/1000 for a,b in zip(stamps,stamps[1:]))
    print(f"{skin:2d}  {scale:.2f}x  {fps:5.2f} Hz  p50 {statistics.median(gaps):5.2f} ms  p95 {gaps[int(.95*len(gaps))]:5.2f} ms  {pixels[0]} opaque pixels",flush=True)
    assert fps<=(15 if eco or idle else cap)*1.15, (fps,cap)
if __name__=="__main__":
    app=(Path(sys.argv[1] if len(sys.argv)>1 else 'dist')/'PetCursor.exe').resolve()
    handshake=json.loads(subprocess.check_output([app,"--smooth-info"]))
    assert handshake["capabilities"]["characters"]>=26
    for skin in [14,*range(17,26)]:
        replay(app,skin,0.35,60,0.45)
    replay(app,14,1.,60,2.7)
    replay(app,25,3.,60,2.7)
    replay(app,19,1.,30,1.5)
    replay(app,18,1.,60,1.5,eco=True)
    replay(app,14,1.,60,12.5,idle=True)

