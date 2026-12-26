param($root=(Resolve-Path "$PSScriptRoot\..\..").Path)
$ErrorActionPreference='Stop'
. "$PSScriptRoot\driver.ps1"
$ide="$root\target\release\radrust.exe"; $tools="$root\.tools"; $work="$tools\work"
$gr=-join [char[]](0x394,0x3BF,0x3BA,0x3B9,0x3BC,0x3AE); $nikos=-join [char[]](0x39D,0x3AF,0x3BA,0x3BF,0x3C2)
$dir="$work\$gr IDE\Greeter"; Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
$env:RADRUST_CONFIG_DIR="$work\config"; $env:RADRUST_TARGET_DIR="$tools\gen-target"
$cmd=@{Undo=7;Redo=8;SaveAll=5;Toggle=33;Run=57;Stop=58}
function Start-Ide($a){ $script:idePid=[Hd]::Start("`"$ide`" $a"); $script:win=Wait-For 'ide window' 60 { [Hd]::Top($script:idePid) | Where-Object { [Hd]::Text($_) -like '*RadRust' } | Select-Object -First 1 }; Start-Sleep 3 }
function Menu($n){ [Hd]::PostM($script:win,0x111,6000+$cmd[$n],0); Start-Sleep -Milliseconds 700 }
function Kids { Get-Kids $script:win }
function Page { $k=Kids; $code=($k|Where-Object {$_.T -eq 'Code' -and $_.C -eq 'Button' -and $_.V}|Select-Object -First 1); $page=[Hd]::GetParent($code.H); $k|Where-Object {$_.V -and $_.C -ne 'Button' -and [Hd]::GetParent($_.H) -eq $page} | Select-Object -First 1 }
function Mouse($h,$msg,$x,$y){ [void][Hd]::Send($h,$msg,1,(Pack-Point $x $y)) }
function S($v){ [int][Math]::Round($v*$script:scale) }
function CX($fx){ S (20+$fx) }
function CY($fy){ S (48+$fy) }
function Type-Text($h,$text){ foreach($c in $text.ToCharArray()){ [void][Hd]::Send($h,0x102,[int]$c,0) } }
function Key($h,$vk){ [void][Hd]::Send($h,0x100,$vk,0); [void][Hd]::Send($h,0x101,$vk,0) }
function Place($index,$fx,$fy){
  $b=(@(Kids|Where-Object {$_.C -eq 'Button' -and $_.V -and $_.T -eq ''}|Sort-Object {(Rect $_.H).l}))[$index].H
  $canvas=(Page).H; $c=Rect $canvas; $o=Rect $b
  [void][Hd]::Send($b,0x201,1,(Pack-Point 8 8))
  [void][Hd]::Send($b,0x200,1,(Pack-Point ($c.l+(CX $fx)-$o.l) ($c.t+(CY $fy)-$o.t)))
  [void][Hd]::Send($b,0x202,0,(Pack-Point ($c.l+(CX $fx)-$o.l) ($c.t+(CY $fy)-$o.t)))
  Start-Sleep -Milliseconds 600
}
function Set-Row($row,$value){
  $grid=(Kids|Where-Object {$_.T -eq 'wxPropertyGrid' -and $_.V}|Select-Object -First 1).H
  $rows=S 20; $y=$rows*$row+[int]($rows/2); $x=S 170
  $edit=Wait-For 'property editor' 8 { [void][Hd]::Send($grid,0x200,0,(Pack-Point $x $y)); Mouse $grid 0x201 $x $y; [void][Hd]::Send($grid,0x202,0,(Pack-Point $x $y)); Start-Sleep -Milliseconds 500; [Hd]::Kids($grid) | Where-Object { [Hd]::Class($_) -eq 'Edit' -and [Hd]::IsWindowVisible($_) } | Select-Object -First 1 }
  [void][Hd]::Send($edit,0xB1,0,-1); Type-Text $edit $value; [Hd]::PostM($edit,0x100,13,0x001C0001); Start-Sleep -Milliseconds 700
}
function Form { Get-Content "$dir\forms\main_form.rad.json" -Raw -Encoding utf8 | ConvertFrom-Json }
function Node($n){ (Form).nodes | Where-Object name -eq $n }
function Code { [IO.File]::ReadAllText("$dir\src\forms\main_form.rs") }
function Greeter { Get-Process greeter -ErrorAction SilentlyContinue | Where-Object Path -like "$tools\gen-target\*" | Select-Object -First 1 }
function Greet($expect){
  $g=Wait-For 'greeter process' 900 { Greeter }
  $w=Wait-For 'greeter window' 30 { [Hd]::Top($g.Id) | Where-Object { [Hd]::Text($_) -eq 'Greeter' } | Select-Object -First 1 }
  $k=Get-Kids $w; $edit=($k|Where-Object C -eq 'Edit').H; $btn=($k|Where-Object {$_.C -eq 'Button'}).H; $lab=($k|Where-Object C -eq 'Static').H
  [Hd]::SetText($edit,$nikos); [void][Hd]::Send($btn,0xF5,0,0); Start-Sleep -Milliseconds 400
  Assert ([Hd]::Text($lab) -eq $expect) "running app shows $([Hd]::Text($lab))"
  [Hd]::Shot($w,"$tools\journey-app.png")
  Stop-Process -Id $g.Id -Force; Start-Sleep 2
}
try{
Start-Ide "--new `"$dir`""
$script:scale=[Hd]::GetDpiForWindow($win)/96.0
Place 1 24 24; Set-Row 0 'greeting'
Place 3 24 56; Set-Row 0 'name_input'
Place 2 24 96; Set-Row 0 'greet_button'; Set-Row 1 'Greet'
Menu Undo; Menu SaveAll
Assert ((Node 'greet_button').props.label -ne 'Greet') 'undo reverts label'
Menu Redo; Menu SaveAll
Assert ((Node 'greet_button').props.label -eq 'Greet' -and (Node 'name_input') -and (Node 'greeting')) 'drag three controls, rename, redo'
$canvas=(Page).H
Mouse $canvas 0x203 (CX 60) (CY 110); Mouse $canvas 0x202 (CX 60) (CY 110); Start-Sleep 1
$stc=(Page).H
Type-Text $stc "let name = ui.name_input.value(); ui.greeting.set_label(&format!(`"Hello, {}!`", name.trim()));"
Menu Toggle
$canvas=(Page).H
Mouse $canvas 0x203 (CX 60) (CY 110); Mouse $canvas 0x202 (CX 60) (CY 110); Start-Sleep 1
$stc=(Page).H; Type-Text $stc " "
Menu Toggle
$canvas=(Page).H
Mouse $canvas 0x201 (CX 60) (CY 110); Mouse $canvas 0x200 (CX 100) (CY 126); Mouse $canvas 0x200 (CX 220) (CY 142); Mouse $canvas 0x202 (CX 220) (CY 142)
Start-Sleep 1; [Hd]::Shot($win,"$tools\journey-ide.png")
Menu SaveAll
$b=(Node 'greet_button').placement.boundsDip
Assert ($b[0] -gt 100 -and $b[1] -gt 120) "button moved to $($b -join ',')"
$code=Code
Assert (([regex]::Matches($code,'fn greet_button_click')).Count -eq 1 -and $code.Contains('set_label')) 'one handler, typed code saved'
Assert ((Node 'greet_button').events.click) 'click event bound'
Menu Run
Greet "Hello, $nikos!"
[Hd]::PostM($win,0x10,0,0); Wait-For 'ide exit' 20 { -not (Get-Process -Id $idePid -ErrorAction SilentlyContinue) } | Out-Null
$handlerHash=(Get-FileHash "$dir\src\forms\main_form.rs").Hash
Start-Ide "`"$dir`""
$canvas=(Page).H; Mouse $canvas 0x201 (CX 220) (CY 142); Mouse $canvas 0x202 (CX 220) (CY 142); Start-Sleep 1
Set-Row 1 'Say hello'; Menu SaveAll
Assert ((Node 'greet_button').props.label -eq 'Say hello') 'caption changed after reopen'
Assert ((Get-FileHash "$dir\src\forms\main_form.rs").Hash -eq $handlerHash) 'handler bytes survive'
$stamp=Get-ChildItem "$dir\src","$dir\forms" -Recurse -File | ForEach-Object { "$($_.Name) $($_.LastWriteTimeUtc.Ticks)" }
& "$root\target\release\rad-cli.exe" generate $dir; & "$root\target\release\rad-cli.exe" generate $dir --check
Assert ($LASTEXITCODE -eq 0 -and -not (Compare-Object $stamp (Get-ChildItem "$dir\src","$dir\forms" -Recurse -File | ForEach-Object { "$($_.Name) $($_.LastWriteTimeUtc.Ticks)" }))) 'second generation changes nothing'
Menu Run; Greet "Hello, $nikos!"
$canvas=(Page).H; Mouse $canvas 0x203 (CX 220) (CY 142); Mouse $canvas 0x202 (CX 220) (CY 142); Start-Sleep 1
$stc=(Page).H; Type-Text $stc "nope(); "
Menu Run
$problems=Wait-For 'compiler diagnostic' 600 { Kids | Where-Object {$_.C -eq 'ListBox' -and $_.V -and [Hd]::Send($_.H,0x18B,0,0) -ge 1 -and [Hd]::Send($_.H,0x18A,0,0) -gt 40} | Select-Object -First 1 }
Assert (-not (Greeter)) 'failed build does not run'
[Hd]::Shot($win,"$tools\journey-error.png")
Menu Toggle
$list=$problems.H; foreach($m in 0x201,0x202,0x203,0x202){ [Hd]::PostM($list,$m,1,(Pack-Point 30 8)) }; Start-Sleep 2
$stc=(Page).H; Type-Text $stc 'Q'; Menu SaveAll
Assert ((Code) -match 'Qnope') 'diagnostic double-click jumps to the error'
Key $stc 8
for($i=0;$i -lt 8;$i++){ Key $stc 46 }
Menu Run; Greet "Hello, $nikos!"
[Hd]::PostM($win,0x10,0,0); Wait-For 'ide exit' 20 { -not (Get-Process -Id $idePid -ErrorAction SilentlyContinue) } | Out-Null
$bad="{`n  oops"; [IO.File]::WriteAllText("$dir\forms\main_form.rad.json",$bad)
Start-Ide "`"$dir`""
Assert ([IO.File]::ReadAllText("$dir\forms\main_form.rad.json") -eq $bad) 'malformed form preserved'
[Hd]::Shot($win,"$tools\journey-bad.png")
$ErrorActionPreference='Continue'; $msg="$(& "$root\target\release\rad-cli.exe" validate $dir 2>&1)"; $ErrorActionPreference='Stop'
Assert ($LASTEXITCODE -ne 0 -and $msg -like '*line 2 column*') 'malformed form reported with location'
"JOURNEY PASSED"
}catch{ "FAILED: $_"; $_.ScriptStackTrace; try{[Hd]::Shot($win,"$tools\journey-fail.png")}catch{}; exit 1 }
finally{ if($idePid){Stop-Process -Id $idePid -Force -ErrorAction SilentlyContinue}; Greeter | Stop-Process -Force -ErrorAction SilentlyContinue }
