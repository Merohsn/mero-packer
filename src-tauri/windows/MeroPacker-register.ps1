# Registers the Mero Packer identity package, which is what gives the app the
# Windows 11 right-click menu.
#
# Two callers run this script, and neither one builds a command line with the
# PowerShell body inside it any more: the MSI runs it from its install
# sequence, and the app's Settings page runs it elevated when the user presses
# Register now. Both use -File, so no installer service ever gets to re-quote
# the code.
#
# It writes the log before it does anything else, so a run that dies still
# leaves a file that says where it got to. The log is the point.

param(
    # Defaulted, never passed by a caller: the MSI hands us a path with spaces
    # and the installer service re-quotes it, which broke the run.
    [string]$InstallDir = $PSScriptRoot,
    [string]$LogPath = (Join-Path $env:ProgramData 'Mero Packer\identity.log')
)

$ErrorActionPreference = 'Stop'

$lines = New-Object System.Collections.Generic.List[string]

function Write-Log {
    try {
        $folder = Split-Path -Parent $LogPath
        if ($folder -and -not (Test-Path -LiteralPath $folder)) {
            New-Item -ItemType Directory -Force -Path $folder | Out-Null
        }
        $lines | Set-Content -LiteralPath $LogPath -Encoding UTF8
    } catch {
        # A log that cannot be written must not stop the registration.
    }
}

function Add-Line([string]$text) {
    $lines.Add($text)
    Write-Log
}

# First thing written, before any work at all.
Add-Line 'Mero Packer identity registration'
Add-Line ("started: " + (Get-Date -Format o))
Add-Line ("script: " + $PSCommandPath)
Add-Line ("folder: " + $InstallDir)

try {
    $principal = New-Object Security.Principal.WindowsPrincipal(
        [Security.Principal.WindowsIdentity]::GetCurrent())
    $elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    Add-Line ("elevated: " + $elevated)
    Add-Line ("windows: " + [System.Environment]::OSVersion.Version)

    $cert = Join-Path $InstallDir 'MeroPacker-Certificate.cer'
    $msix = Join-Path $InstallDir 'MeroPacker.msix'
    Add-Line ("certificate present: " + (Test-Path -LiteralPath $cert))
    Add-Line ("package present: " + (Test-Path -LiteralPath $msix))

    if (-not (Test-Path -LiteralPath $msix)) {
        throw "the identity package is missing next to the app: $msix"
    }

    if (Test-Path -LiteralPath $cert) {
        $thumbprint = (Get-PfxCertificate -FilePath $cert).Thumbprint
        Add-Line ("certificate thumbprint: " + $thumbprint)

        # Both stores, and the root store is the one that matters: with only
        # TrustedPeople, Add-AppxPackage fails with 0x800B0109 ("a certificate
        # chain processed, but terminated in a root certificate which is not
        # trusted"). The app's certificate is self-signed, so it has to be the
        # root it chains to. Uninstall removes both.
        foreach ($store in @('TrustedPeople', 'Root')) {
            $location = "Cert:\LocalMachine\$store"
            $present = Get-ChildItem $location | Where-Object { $_.Thumbprint -eq $thumbprint }
            if ($present) {
                Add-Line ("certificate: already in LocalMachine\" + $store)
            } else {
                Import-Certificate -FilePath $cert -CertStoreLocation $location | Out-Null
                Add-Line ("certificate: imported into LocalMachine\" + $store)
            }
            $present = Get-ChildItem $location | Where-Object { $_.Thumbprint -eq $thumbprint }
            Add-Line ("certificate: in LocalMachine\" + $store + " afterwards: " + [bool]$present)
            if (-not $present) {
                throw "the certificate did not land in LocalMachine\$store"
            }
        }
    }

    # Older builds shipped a different certificate under the same name. Remove
    # any other Mero Packer certificate, so a machine does not keep trusting a
    # key that nothing is signed with any more.
    foreach ($store in @('TrustedPeople', 'Root')) {
        Get-ChildItem "Cert:\LocalMachine\$store" |
            Where-Object { $_.Subject -eq 'CN=Mero Packer' -and $_.Thumbprint -ne $thumbprint } |
            ForEach-Object {
                $stale = $_.Thumbprint
                try {
                    Remove-Item -LiteralPath $_.PSPath -Force
                    Add-Line ("certificate: removed stale " + $stale + " from LocalMachine\" + $store)
                } catch {
                    Add-Line ("certificate: could not remove stale " + $stale + " from LocalMachine\" + $store)
                }
            }
    }

    $already = Get-AppxPackage -Name 'MeroPacker' -ErrorAction SilentlyContinue
    if ($already) {
        Add-Line ("package: already registered " + $already.PackageFullName)
    }

    Add-Line 'package: registering'
    try {
        Add-AppxPackage -Path $msix -ExternalLocation $InstallDir
    } catch {
        # Reinstalling the same version is refused as "already installed". If
        # the package is there afterwards, that is a success, not a failure.
        $present = Get-AppxPackage -Name 'MeroPacker' -ErrorAction SilentlyContinue
        if (-not $present) { throw }
        Add-Line ("package: Add-AppxPackage said: " + $_.Exception.Message)
        Add-Line ("package: but it is registered: " + $present.PackageFullName)
    }

    $package = Get-AppxPackage -Name 'MeroPacker'
    if (-not $package) {
        throw 'Add-AppxPackage finished without an error but the package is not registered'
    }
    Add-Line ("package: " + $package.PackageFullName)
    Add-Line 'OK'
    Write-Log
    exit 0
} catch {
    Add-Line 'FAILED'
    Add-Line ("error: " + $_.Exception.Message)
    Add-Line ("type: " + $_.Exception.GetType().FullName)
    Add-Line ("hresult: 0x{0:X8}" -f $_.Exception.HResult)
    if ($_.ScriptStackTrace) {
        Add-Line ("at: " + $_.ScriptStackTrace)
    }
    Write-Log
    exit 1
}
