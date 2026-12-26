if(-not ('Hd' -as [type])){ Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;using System.Collections.Generic;using System.Runtime.InteropServices;using System.Text;using System.Threading;using System.Drawing;using System.Drawing.Imaging;
public static class Hd{
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct SI{public int cb;public string r;public string desktop;public string title;public int x,y,xs,ys,xc,yc,fill,flags;public short show,cb2;public IntPtr r2,i,o,e;}
 [StructLayout(LayoutKind.Sequential)]struct PI{public IntPtr hp,ht;public int pid,tid;}
 [StructLayout(LayoutKind.Sequential)]public struct RECT{public int l,t,r,b;}
 [DllImport("user32",CharSet=CharSet.Unicode)]static extern IntPtr CreateDesktop(string n,IntPtr d,IntPtr dm,int f,uint a,IntPtr s);
 [DllImport("user32")]static extern bool SetThreadDesktop(IntPtr h);
 [DllImport("user32")]static extern bool EnumDesktopWindows(IntPtr d,EnumP p,IntPtr l);
 [DllImport("user32")]static extern bool EnumChildWindows(IntPtr d,EnumP p,IntPtr l);
 delegate bool EnumP(IntPtr h,IntPtr l);
 [DllImport("kernel32",CharSet=CharSet.Unicode)]static extern bool CreateProcess(string a,StringBuilder c,IntPtr pa,IntPtr ta,bool inh,int fl,IntPtr env,string cwd,ref SI si,out PI pi);
 [DllImport("user32")]static extern int GetWindowThreadProcessId(IntPtr h,out int pid);
 [DllImport("user32",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
 [DllImport("user32",CharSet=CharSet.Unicode,EntryPoint="SendMessageTimeoutW")]static extern IntPtr SMT(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr r);
 [DllImport("user32",CharSet=CharSet.Unicode,EntryPoint="SendMessageTimeoutW")]static extern IntPtr SMTs(IntPtr h,uint m,IntPtr w,StringBuilder l,uint f,uint t,out IntPtr r);
 [DllImport("user32",CharSet=CharSet.Unicode,EntryPoint="SendMessageTimeoutW")]static extern IntPtr SMTin(IntPtr h,uint m,IntPtr w,string l,uint f,uint t,out IntPtr r);
 [DllImport("user32",EntryPoint="PostMessageW")]static extern bool Post(IntPtr h,uint m,IntPtr w,IntPtr l);
 [DllImport("user32")]public static extern IntPtr GetParent(IntPtr h);
 [DllImport("user32")]public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32")]public static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("user32")]public static extern int GetDpiForWindow(IntPtr h);
 [DllImport("user32")]static extern bool PrintWindow(IntPtr h,IntPtr dc,uint f);
 [DllImport("user32")]static extern bool SetProcessDpiAwarenessContext(IntPtr v);
 static IntPtr desk;
 public static void Init(){SetProcessDpiAwarenessContext((IntPtr)(-4));desk=CreateDesktop("radtest",IntPtr.Zero,IntPtr.Zero,0,0x10000000,IntPtr.Zero);if(desk==IntPtr.Zero)throw new Exception("desktop");}
 static T On<T>(Func<T> f){T r=default(T);Exception err=null;var t=new Thread(()=>{try{if(!SetThreadDesktop(desk))throw new Exception("attach");r=f();}catch(Exception e){err=e;}});t.Start();t.Join();if(err!=null)throw err;return r;}
 public static int Start(string cmd){var si=new SI();si.cb=Marshal.SizeOf(typeof(SI));si.desktop="radtest";PI pi;if(!CreateProcess(null,new StringBuilder(cmd),IntPtr.Zero,IntPtr.Zero,false,0,IntPtr.Zero,null,ref si,out pi))throw new Exception("start "+Marshal.GetLastWin32Error());return pi.pid;}
 public static IntPtr[] Top(int pid){return On(()=>{var l=new List<IntPtr>();EnumDesktopWindows(desk,(h,_)=>{int p;GetWindowThreadProcessId(h,out p);if(p==pid&&IsWindowVisible(h))l.Add(h);return true;},IntPtr.Zero);return l.ToArray();});}
 public static IntPtr[] Kids(IntPtr w){return On(()=>{var l=new List<IntPtr>();EnumChildWindows(w,(h,_)=>{l.Add(h);return true;},IntPtr.Zero);return l.ToArray();});}
 public static string Class(IntPtr h){var s=new StringBuilder(256);GetClassName(h,s,256);return s.ToString();}
 public static long Send(IntPtr h,uint m,long w,long l){return On(()=>{IntPtr r;SMT(h,m,(IntPtr)w,(IntPtr)l,2,8000,out r);return r.ToInt64();});}
 public static void PostM(IntPtr h,uint m,long w,long l){On(()=>Post(h,m,(IntPtr)w,(IntPtr)l));}
 public static string Text(IntPtr h){return On(()=>{var s=new StringBuilder(65536);IntPtr r;SMTs(h,0x0D,(IntPtr)65535,s,2,8000,out r);return s.ToString();});}
 public static void SetText(IntPtr h,string v){On(()=>{IntPtr r;SMTin(h,0x0C,IntPtr.Zero,v,2,8000,out r);return 0;});}
 public static void Shot(IntPtr h,string path){On(()=>{RECT r;GetWindowRect(h,out r);using(var b=new Bitmap(r.r-r.l,r.b-r.t,PixelFormat.Format32bppArgb))using(var g=Graphics.FromImage(b)){var dc=g.GetHdc();PrintWindow(h,dc,2);g.ReleaseHdc(dc);b.Save(path,ImageFormat.Png);}return 0;});}
}
'@ }
[Hd]::Init()
function Wait-For($what,$sec,$test){ $end=(Get-Date).AddSeconds($sec); do{ $r=& $test; if($r){return $r}; Start-Sleep -Milliseconds 200 }while((Get-Date) -lt $end); throw "timeout: $what" }
function Assert($cond,$msg){ if(-not $cond){throw "FAIL: $msg"}; "ok   $msg" }
function Pack-Point($x,$y){ (([long]$y -band 0xffff) -shl 16) -bor ([long]$x -band 0xffff) }
function Rect($h){ $r=New-Object Hd+RECT; [void][Hd]::GetWindowRect($h,[ref]$r); $r }
function Get-Kids($w){ [Hd]::Kids($w) | ForEach-Object { [pscustomobject]@{H=$_;C=[Hd]::Class($_);T=[Hd]::Text($_);V=[Hd]::IsWindowVisible($_)} } }
