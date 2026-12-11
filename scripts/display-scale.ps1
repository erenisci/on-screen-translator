# Get or set the display scale of one monitor — what Settings > Display > Scale
# does — so the mixed-DPI check can be run on any two-monitor machine and undone.
#
#   ./scripts/display-scale.ps1 -Device '\\.\DISPLAY2'               # print the current scale
#   ./scripts/display-scale.ps1 -Device '\\.\DISPLAY2' -Percent 150  # set it
#
# Device names: [System.Windows.Forms.Screen]::AllScreens. Uses the DisplayConfig
# DPI-scale device-info calls (types -3/-4), which are undocumented but are what
# Settings itself uses; the scale is stored relative to the monitor's recommended
# step. Always set it back when done.
param([string]$Device, [int]$Percent = 0)
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Dc {
  [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint f, out uint p, out uint m);
  [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint f, ref uint np, byte[] p, ref uint nm, byte[] m, IntPtr t);
  [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(byte[] p);
  [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(byte[] p);
  static readonly int[] Steps = {100,125,150,175,200,225,250,300,350,400,450,500};
  static byte[] Header(int type, int size, byte[] adapter, uint id) {
    var b = new byte[size];
    BitConverter.GetBytes(type).CopyTo(b, 0); BitConverter.GetBytes(size).CopyTo(b, 4);
    Array.Copy(adapter, 0, b, 8, 8); BitConverter.GetBytes(id).CopyTo(b, 16);
    return b;
  }
  static bool Find(string dev, out byte[] adapter, out uint id) {
    uint np, nm; GetDisplayConfigBufferSizes(2, out np, out nm);
    var p = new byte[np * 72]; var m = new byte[nm * 64];
    if (QueryDisplayConfig(2, ref np, p, ref nm, m, IntPtr.Zero) != 0) throw new Exception("QueryDisplayConfig");
    for (int i = 0; i < np; i++) {
      var a = new byte[8]; Array.Copy(p, i * 72, a, 0, 8); uint sid = BitConverter.ToUInt32(p, i * 72 + 8);
      var q = Header(1, 84, a, sid);
      if (DisplayConfigGetDeviceInfo(q) != 0) continue;
      var name = System.Text.Encoding.Unicode.GetString(q, 20, 64).TrimEnd('\0');
      if (string.Equals(name, dev, StringComparison.OrdinalIgnoreCase)) { adapter = a; id = sid; return true; }
    }
    adapter = null; id = 0; return false;
  }
  public static int Get(string dev) {
    byte[] a; uint id; if (!Find(dev, out a, out id)) throw new Exception("no " + dev);
    var q = Header(-3, 32, a, id);
    if (DisplayConfigGetDeviceInfo(q) != 0) throw new Exception("get scale");
    int min = BitConverter.ToInt32(q, 20), cur = BitConverter.ToInt32(q, 24);
    return Steps[Math.Abs(min) + cur];
  }
  public static void Set(string dev, int percent) {
    byte[] a; uint id; if (!Find(dev, out a, out id)) throw new Exception("no " + dev);
    var q = Header(-3, 32, a, id);
    if (DisplayConfigGetDeviceInfo(q) != 0) throw new Exception("get scale");
    int rec = Math.Abs(BitConverter.ToInt32(q, 20));
    int target = Array.IndexOf(Steps, percent); if (target < 0) throw new Exception("bad percent");
    var s = Header(-4, 24, a, id); BitConverter.GetBytes(target - rec).CopyTo(s, 20);
    int r = DisplayConfigSetDeviceInfo(s); if (r != 0) throw new Exception("set scale " + r);
  }
}
'@
if ($Percent -gt 0) { [Dc]::Set($Device, $Percent); Start-Sleep 2 }
"$Device scale=" + [Dc]::Get($Device) + "%"
