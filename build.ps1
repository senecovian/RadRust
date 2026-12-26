param([Parameter(ValueFromRemainingArguments)]$a)
$root=$PSScriptRoot
$vs=& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if(-not $vs){throw 'Visual Studio C++ x64 tools not found'}
if(-not $env:VSCMD_VER){$env:PATH+=";${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer"; $keep=Get-ChildItem env: | Where-Object {$_.Value -match '[^\x00-\x7F]'}; & "$vs\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null; foreach($k in $keep){if($k.Name -ne 'PATH'){Set-Item "env:$($k.Name)" $k.Value}}}
$dll=Get-ChildItem "$root\.tools\libclang" -Recurse -Filter libclang.dll -ErrorAction SilentlyContinue | Select-Object -First 1
if($dll){$env:LIBCLANG_PATH=$dll.DirectoryName}
if(-not $a){$a='build','--workspace','--release'}
Set-Location $root
cargo @a
exit $LASTEXITCODE
