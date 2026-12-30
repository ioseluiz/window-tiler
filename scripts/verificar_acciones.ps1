# Comprobacion de extremo a extremo de las acciones de colocacion.
#
#     powershell -ExecutionPolicy Bypass -File scripts\verificar_acciones.ps1
#
# Requiere WindowTiler ya en marcha. Abre el Bloc de notas, le manda cada atajo
# y mide el marco VISIBLE con DWMWA_EXTENDED_FRAME_BOUNDS, que es lo unico que
# delata el hueco de los bordes invisibles.
#
# Lo esperado se calcula a partir del area util real del monitor donde caiga la
# ventana, replicando la division entera de geometria.rs: asi la prueba vale
# igual en la pantalla horizontal que en la vertical, y comprueba de paso que
# los tercios se reparten sobre el eje largo.
#
# No esta en el CI a proposito: necesita escritorio interactivo y dos monitores
# de orientacion distinta para cubrir lo que de verdad importa.
#
# Aviso: SendKeys pierde alguna pulsacion de vez en cuando. Un unico FALLA
# aislado en el que la ventana no se movio suele ser eso; repite antes de
# darlo por bueno.
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class R {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
  [DllImport("user32.dll")] public static extern IntPtr MonitorFromWindow(IntPtr h, int f);
  [DllImport("user32.dll")] public static extern bool GetMonitorInfo(IntPtr m, ref MONITORINFO mi);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int left, top, right, bottom; }
  [StructLayout(LayoutKind.Sequential)] public struct MONITORINFO {
    public int cbSize; public RECT rcMonitor; public RECT rcWork; public int dwFlags;
  }
}
'@
function Caja($h) {
  $v = New-Object R+RECT; [void][R]::DwmGetWindowAttribute($h,9,[ref]$v,16)
  @{ x = $v.left; y = $v.top; w = $v.right - $v.left; h = $v.bottom - $v.top }
}
function Txt($c) { "{0},{1} {2}x{3}" -f $c.x, $c.y, $c.w, $c.h }

$fallos = 0
function Probar($nombre, $teclas, $h, $esp) {
  [void][R]::SetForegroundWindow($h); Start-Sleep -Milliseconds 500
  [System.Windows.Forms.SendKeys]::SendWait($teclas); Start-Sleep -Milliseconds 1100
  $real = Txt (Caja $h)
  if ($real -eq $esp) { Write-Output ("  OK    {0,-26} {1}" -f $nombre, $real) }
  else { Write-Output ("  FALLA {0,-26} esperado [{1}] real [{2}]" -f $nombre, $esp, $real); $script:fallos++ }
}

$np = Start-Process notepad -PassThru
Start-Sleep -Seconds 3
$h = [R]::GetForegroundWindow()
$mi = New-Object R+MONITORINFO; $mi.cbSize = 40
[void][R]::GetMonitorInfo([R]::MonitorFromWindow($h,2), [ref]$mi)
$a = @{ x = $mi.rcWork.left; y = $mi.rcWork.top; w = $mi.rcWork.right - $mi.rcWork.left; h = $mi.rcWork.bottom - $mi.rcWork.top }
$horizontal = $a.w -ge $a.h
Write-Output ("Area util = {0}   eje principal = {1}" -f (Txt $a), $(if ($horizontal) {"horizontal"} else {"VERTICAL"}))
Write-Output ""

# Mitades y cuartos, con la misma division entera que usa Rust.
$mw = [math]::Floor($a.w / 2); $mh = [math]::Floor($a.h / 2)
Write-Output "--- Esquinas ---"
Probar "Ctrl+Alt+U sup-izq" "^%u" $h ("{0},{1} {2}x{3}" -f $a.x, $a.y, $mw, $mh)
Probar "Ctrl+Alt+I sup-der" "^%i" $h ("{0},{1} {2}x{3}" -f ($a.x+$mw), $a.y, ($a.w-$mw), $mh)
Probar "Ctrl+Alt+J inf-izq" "^%j" $h ("{0},{1} {2}x{3}" -f $a.x, ($a.y+$mh), $mw, ($a.h-$mh))
Probar "Ctrl+Alt+K inf-der" "^%k" $h ("{0},{1} {2}x{3}" -f ($a.x+$mw), ($a.y+$mh), ($a.w-$mw), ($a.h-$mh))

# Tercios sobre el eje largo.
$L = if ($horizontal) { $a.w } else { $a.h }
$t1 = [math]::Floor($L/3); $t2 = [math]::Floor($L*2/3)
function Franja($ini, $fin) {
  if ($horizontal) { "{0},{1} {2}x{3}" -f ($a.x+$ini), $a.y, ($fin-$ini), $a.h }
  else { "{0},{1} {2}x{3}" -f $a.x, ($a.y+$ini), $a.w, ($fin-$ini) }
}
Write-Output "--- Tercios (sobre el eje largo) ---"
Probar "Ctrl+Alt+D primero" "^%d" $h (Franja 0 $t1)
Probar "Ctrl+Alt+F central" "^%f" $h (Franja $t1 $t2)
Probar "Ctrl+Alt+G ultimo"  "^%g" $h (Franja $t2 $L)
Probar "Ctrl+Alt+E dos pri" "^%e" $h (Franja 0 $t2)
Probar "Ctrl+Alt+T dos ult" "^%t" $h (Franja $t1 $L)

Write-Output "--- Pantalla completa ---"
Probar "Ctrl+Alt+Enter max" "^%{ENTER}" $h (Txt $a)
$cw = [math]::Floor($a.w*9/10); $ch = [math]::Floor($a.h*9/10)
$cx = $a.x + [math]::Floor(($a.w-$cw)/2); $cy = $a.y + [math]::Floor(($a.h-$ch)/2)
Probar "Ctrl+Alt+May+Enter" "^%+{ENTER}" $h ("{0},{1} {2}x{3}" -f $cx, $cy, $cw, $ch)
Probar "Ctrl+Alt+C centrar" "^%c" $h ("{0},{1} {2}x{3}" -f $cx, $cy, $cw, $ch)
Probar "Ctrl+Alt+May+Arriba" "^%+{UP}" $h ("{0},{1} {2}x{3}" -f $cx, $a.y, $cw, $a.h)

Write-Output "--- Deshacer (tras encadenar dos acciones distintas) ---"
# Se mueve la ventana por fuera para romper la secuencia: a partir de aqui, el
# siguiente atajo empieza una nueva y este es el punto al que hay que volver.
Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public class SW{[DllImport("user32.dll")]public static extern bool SetWindowPos(IntPtr h,IntPtr a,int x,int y,int cx,int cy,uint f);}' -ErrorAction SilentlyContinue
[void][SW]::SetWindowPos($h, [IntPtr]::Zero, ($a.x + 120), ($a.y + 90), 780, 520, 0x4000)
Start-Sleep -Milliseconds 900
$partida = Txt (Caja $h)
Write-Output ("  punto de partida: {0}" -f $partida)
[void][R]::SetForegroundWindow($h); Start-Sleep -Milliseconds 300
[System.Windows.Forms.SendKeys]::SendWait("^%{LEFT}"); Start-Sleep -Milliseconds 850
[void][R]::SetForegroundWindow($h); Start-Sleep -Milliseconds 300
[System.Windows.Forms.SendKeys]::SendWait("^%k"); Start-Sleep -Milliseconds 850
$intermedio = Txt (Caja $h)
if ($intermedio -eq $partida) { Write-Output "  AVISO: la ventana no se movio, la prueba de deshacer no vale"; $fallos++ }
Probar "Ctrl+Alt+Retroceso" "^%{BACKSPACE}" $h $partida

Write-Output ""
if ($fallos -eq 0) { Write-Output "TODO CORRECTO" } else { Write-Output ("FALLOS: {0}" -f $fallos) }
Get-Process -Name notepad -ErrorAction SilentlyContinue | Stop-Process -Force
