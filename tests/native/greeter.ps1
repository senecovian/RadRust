param($exe,$shot)
. "$PSScriptRoot\driver.ps1"
$name=-join [char[]](0x39D,0x3AF,0x3BA,0x3BF,0x3C2)
$appPid=[Hd]::Start("`"$exe`"")
try{
$w=Wait-For 'app window' 20 { [Hd]::Top($appPid) | Where-Object { [Hd]::Text($_) -eq 'Greeter' } | Select-Object -First 1 }
$k=Get-Kids $w
$edit=($k|Where-Object C -eq 'Edit').H; $btn=($k|Where-Object {$_.C -eq 'Button' -and $_.T -eq 'Greet'}).H; $lab=($k|Where-Object C -eq 'Static').H
[Hd]::SetText($edit,$name); [void][Hd]::Send($btn,0xF5,0,0); Start-Sleep -Milliseconds 300
Assert ([Hd]::Text($lab) -eq "Hello, $name!") "running app greets: $([Hd]::Text($lab))"
if($shot){[Hd]::Shot($w,$shot)}
}finally{ Stop-Process -Id $appPid -Force -ErrorAction SilentlyContinue }
