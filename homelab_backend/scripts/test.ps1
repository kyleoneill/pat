# Example call with params
#  ./test.ps1 -Name user_crud -NoCapture true
param (
    [string]$Name,
    [switch]$NoCapture = $false
)

$command = "cargo test -- --test-threads 1"

if ($NoCapture) {
    $command += " --nocapture"
}

if ($Name) {
    $command += " $Name"
}

Invoke-Expression $command
