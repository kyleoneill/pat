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
