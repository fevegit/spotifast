import ctypes as c
from ctypes import wintypes as w
import subprocess, sys, time, json, os
from pathlib import Path

k = c.WinDLL("kernel32", use_last_error=True)
u = c.WinDLL("user32", use_last_error=True)
p = c.WinDLL("psapi", use_last_error=True)
class Startup(c.Structure):
    _fields_ = [("cb", w.DWORD), ("reserved", w.LPWSTR), ("desktop", w.LPWSTR), ("title", w.LPWSTR),
                ("x", w.DWORD), ("y", w.DWORD), ("xs", w.DWORD), ("ys", w.DWORD),
                ("xc", w.DWORD), ("yc", w.DWORD), ("fill", w.DWORD), ("flags", w.DWORD),
                ("show", w.WORD), ("reserved2size", w.WORD), ("reserved2", c.c_void_p),
                ("stdin", w.HANDLE), ("stdout", w.HANDLE), ("stderr", w.HANDLE)]
class Process(c.Structure):
    _fields_ = [("handle", w.HANDLE), ("thread", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD)]
class Memory(c.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [(n, c.c_size_t) for n in
        ("peak", "working", "quota_peak_paged", "quota_paged", "quota_peak_nonpaged", "quota_nonpaged", "pagefile", "peak_pagefile", "private")]
u.CreateDesktopW.argtypes = [w.LPCWSTR,w.LPCWSTR,c.c_void_p,w.DWORD,w.DWORD,c.c_void_p]
u.CreateDesktopW.restype = w.HANDLE
u.CloseDesktop.argtypes = [w.HANDLE]
k.CreateProcessW.argtypes = [w.LPCWSTR,w.LPWSTR,c.c_void_p,c.c_void_p,w.BOOL,w.DWORD,c.c_void_p,w.LPCWSTR,c.POINTER(Startup),c.POINTER(Process)]
k.WaitForSingleObject.argtypes = [w.HANDLE,w.DWORD]
k.TerminateProcess.argtypes = [w.HANDLE,w.UINT]
k.CloseHandle.argtypes = [w.HANDLE]
k.GetExitCodeProcess.argtypes = [w.HANDLE,c.POINTER(w.DWORD)]
k.GetProcessTimes.argtypes = [w.HANDLE]+[c.POINTER(w.FILETIME)]*4
p.GetProcessMemoryInfo.argtypes = [w.HANDLE,c.POINTER(Memory),w.DWORD]
def check(ok):
    if not ok: raise c.WinError(c.get_last_error())
def sample(handle):
    a,b,kernel,user = (w.FILETIME() for _ in range(4))
    check(k.GetProcessTimes(handle,c.byref(a),c.byref(b),c.byref(kernel),c.byref(user)))
    mem=Memory(); mem.cb=c.sizeof(mem)
    check(p.GetProcessMemoryInfo(handle,c.byref(mem),mem.cb))
    ticks=lambda t: (t.dwHighDateTime << 32) + t.dwLowDateTime
    return (ticks(kernel)+ticks(user))/1e7, mem.working/1048576, mem.private/1048576
callback_type = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
u.EnumDesktopWindows.argtypes = [w.HANDLE, callback_type, w.LPARAM]
u.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
u.IsWindowVisible.argtypes = [w.HWND]
u.GetClientRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
u.ShowWindowAsync.argtypes = [w.HWND, c.c_int]
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.ClientToScreen.argtypes = [w.HWND, c.POINTER(w.POINT)]

def mouse(hwnd, x, y):
    packed = (y << 16) | x
    u.PostMessageW(hwnd, 0x0200, 0, packed)
    u.PostMessageW(hwnd, 0x0201, 1, packed)
    u.PostMessageW(hwnd, 0x0202, 0, packed)

def page_key(hwnd, down):
    """Press Page Down or Page Up, which scroll the page without a pointer.

    The desktop under test has no cursor, so Windows takes the pointer out of
    the window right after each posted move and a wheel has nothing to scroll.
    """
    key, scan = (0x22, 0x51) if down else (0x21, 0x49)
    lparam = 1 | (scan << 16) | (1 << 24)
    u.PostMessageW(hwnd, 0x0100, key, lparam)
    u.PostMessageW(hwnd, 0x0101, key, lparam | (3 << 30))

def find_window(desktop, pid):
    found = []
    @callback_type
    def visit(hwnd, _):
        owner = w.DWORD()
        u.GetWindowThreadProcessId(hwnd, c.byref(owner))
        # winit also keeps a visible window of no size for its own messages;
        # input posted there never reaches the app.
        area = w.RECT()
        u.GetClientRect(hwnd, c.byref(area))
        if owner.value == pid and u.IsWindowVisible(hwnd) and area.right > 1 and area.bottom > 1:
            found.append(hwnd)
        return True
    u.EnumDesktopWindows(desktop, visit, 0)
    return found[0] if found else None

def run(exe, args):
    name=f"SpotifastCheck_{__import__('os').getpid()}"
    desktop=u.CreateDesktopW(name,None,None,0,0x000F01FF,None)
    check(desktop)
    proc=Process()
    gpu_job=None
    try:
        si=Startup(); si.cb=c.sizeof(si); si.desktop="WinSta0\\"+name
        cmd=c.create_unicode_buffer(subprocess.list2cmdline([str(exe),*args]))
        start=time.perf_counter()
        check(k.CreateProcessW(str(exe),cmd,None,None,False,0,None,str(exe.parent),c.byref(si),c.byref(proc)))
        samples=[]
        ready=None
        hwnd=None
        minimized=False
        restored=False
        gpu_job=None
        timed_exit=False
        next_input=3.0
        input_count=0
        input_schedule=[]
        wait_ms=50 if os.getenv("SPOTIFAST_BENCH_INPUT") else 250
        while k.WaitForSingleObject(proc.handle,wait_ms)==258:
            if time.perf_counter()-start > 45:
                k.TerminateProcess(proc.handle,1); k.WaitForSingleObject(proc.handle,5000)
                raise TimeoutError("Demo exceeded 45 seconds")
            elapsed=time.perf_counter()-start
            if hwnd is None:
                hwnd=find_window(desktop,proc.pid)
                if hwnd: ready=elapsed
            if hwnd and os.getenv("SPOTIFAST_BENCH_MINIMIZE"):
                if elapsed >= 3 and not minimized:
                    u.ShowWindowAsync(hwnd, 6)
                    minimized=True
                if elapsed >= 6 and not restored:
                    u.ShowWindowAsync(hwnd, 9)
                    restored=True
            mode=os.getenv("SPOTIFAST_BENCH_INPUT")
            if hwnd and mode and elapsed < 7.0 and elapsed >= next_input:
                if mode == "scroll":
                    # Five pages down and five back. Absolute timestamps keep a
                    # late message from stretching the path being measured.
                    page_key(hwnd, down=input_count < 5)
                    input_count += 1
                elif mode == "navigation":
                    # Two library rows that open a playlist in the original
                    # layout and in this one alike.
                    mouse(hwnd, 110, 350 if input_count % 2 == 0 else 470)
                    input_count += 1
                input_schedule.append(round(elapsed, 3))
                next_input=3.0 + input_count * 0.4
            if os.getenv("SPOTIFAST_BENCH_GPU") and elapsed >= 4 and gpu_job is None:
                query = (f"$rows=@(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine "
                         f"-Filter \"Name LIKE 'pid_{proc.pid}_%'\" -ErrorAction Stop); "
                         "$values=@(); $seen=0; for($i=0;$i -lt 6;$i++){ "
                         f"$rows=@(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Filter \"Name LIKE 'pid_{proc.pid}_%'\" -ErrorAction Stop); "
                         "if($rows.Count){$seen=$rows.Count;$values+=($rows | Measure-Object UtilizationPercentage -Sum).Sum}; "
                         "Start-Sleep -Milliseconds 500 }; "
                         "if($values.Count){ @{count=$seen;sum=($values | Measure-Object -Average).Average} | ConvertTo-Json -Compress }")
                gpu_job=subprocess.Popen(["powershell","-NoProfile","-NonInteractive","-Command",query],
                    stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,creationflags=subprocess.CREATE_NO_WINDOW)
            samples.append((elapsed,*sample(proc.handle)))
            if os.getenv("SPOTIFAST_BENCH_TIMED") and elapsed >= 9:
                k.TerminateProcess(proc.handle,0)
                k.WaitForSingleObject(proc.handle,5000)
                timed_exit=True
                break
        code=w.DWORD(); check(k.GetExitCodeProcess(proc.handle,c.byref(code)))
        if code.value: raise RuntimeError(f"Demo exit {code.value}")
        gpu=None
        gpu_count=None
        if gpu_job:
            try:
                output,_=gpu_job.communicate(timeout=5)
                if output.strip():
                    counters=json.loads(output)
                    gpu=float(counters["sum"])
                    gpu_count=int(counters["count"])
            except (subprocess.TimeoutExpired, ValueError, KeyError):
                gpu_job.kill()
                gpu_job.wait()
        return {"ready_seconds":ready,"gpu_engine_sum_percent":gpu,"gpu_counter_instances":gpu_count,"posted_input_count":input_count,"input_schedule_seconds":input_schedule,"samples":samples}
    finally:
        if gpu_job and gpu_job.poll() is None:
            gpu_job.kill()
            gpu_job.wait()
        if proc.handle and k.WaitForSingleObject(proc.handle,0)==258:
            k.TerminateProcess(proc.handle,1)
            k.WaitForSingleObject(proc.handle,5000)
        if proc.thread: k.CloseHandle(proc.thread)
        if proc.handle: k.CloseHandle(proc.handle)
        u.CloseDesktop(desktop)
if __name__=="__main__":
    exe=Path(sys.argv[1]).resolve()
    print(json.dumps(run(exe,sys.argv[2:])))
