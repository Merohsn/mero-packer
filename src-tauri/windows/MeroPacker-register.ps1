# Registers the Mero Packer identity package, which is what gives the app the
# Windows 11 right-click menu.
#
# Two callers run this script, and neither one builds a command line with the
# PowerShell body inside it: the MSI runs it from its install sequence, and the
# app's Settings page runs it elevated when the user presses Register now. Both
# use -File, so no installer service ever gets to re-quote the code, and no
# caller passes a path argument either - the folder comes from the script's own
# location, because a quoted path with spaces in it did not survive the trip.
#
# The certificate this trusts has to be an end-entity certificate (basic
# constraints CA:FALSE). A CA:TRUE certificate fails package signature
# validation with 0x80096019 TRUST_E_BASIC_CONSTRAINTS, which is what three
# builds died on.
#
# The log is the point: it is written before any work happens and after every
# step, and it records the resolved paths and the package size, so a missing or
# renamed package is caught here in plain words instead of coming back as a
# deployment HRESULT.

param(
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

    if (-not (Test-Path -LiteralPath $InstallDir)) {
        throw "the app folder is not there: $InstallDir"
    }
    $folder = (Resolve-Path -LiteralPath $InstallDir).Path
    Add-Line ("resolved folder: " + $folder)

    $cert = Join-Path $folder 'MeroPacker-Certificate.cer'
    $msix = Join-Path $folder 'MeroPacker.msix'

    if (Test-Path -LiteralPath $cert) {
        $pfx = Get-PfxCertificate -FilePath $cert
        $thumbprint = $pfx.Thumbprint
        Add-Line ("certificate: subject " + $pfx.Subject)
        Add-Line ("certificate: expires " + $pfx.NotAfter)
        Add-Line ("certificate: thumbprint " + $thumbprint)

        # Both stores. TrustedPeople is where a sideloaded package's publisher
        # is looked for; Root is what lets the chain terminate, and it is also
        # what produces 0x800B0109 when it is missing.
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

        # Older builds shipped different certificates under the same name.
        # Remove them, so a machine does not keep trusting keys nothing uses.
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
    } else {
        Add-Line 'certificate: not present, no trust to add'
    }

    # The package: resolved once, written down, and the same string is used for
    # the call. If it is missing or has another name, say so here.
    if (-not (Test-Path -LiteralPath $msix)) {
        $found = @(Get-ChildItem -LiteralPath $folder -Filter '*.msix' -ErrorAction SilentlyContinue |
            ForEach-Object { $_.Name })
        $detail = if ($found.Count -gt 0) {
            'files in that folder: ' + ($found -join ', ')
        } else {
            'there is no .msix in that folder at all'
        }
        throw "the identity package is not where the app expects it. Looked for: $msix. $detail"
    }

    $package = (Resolve-Path -LiteralPath $msix).Path
    $packageSize = (Get-Item -LiteralPath $package).Length
    Add-Line ("package: " + $package)
    Add-Line ("package size: " + $packageSize + " bytes")
    Add-Line ("external location: " + $folder)

    $already = Get-AppxPackage -Name 'MeroPacker' -ErrorAction SilentlyContinue
    if ($already) {
        Add-Line ("package: already registered " + $already.PackageFullName)
    }

    Add-Line 'package: registering'
    try {
        Add-AppxPackage -Path $package -ExternalLocation $folder
    } catch {
        # Reinstalling the same version is refused as "already installed". If
        # the package is there afterwards, that is a success, not a failure.
        $present = Get-AppxPackage -Name 'MeroPacker' -ErrorAction SilentlyContinue
        if (-not $present) {
            Add-Line ("package: Add-AppxPackage said: " + $_.Exception.Message)
            throw
        }
        Add-Line ("package: Add-AppxPackage said: " + $_.Exception.Message)
        Add-Line ("package: but it is registered: " + $present.PackageFullName)
    }

    $packageNow = Get-AppxPackage -Name 'MeroPacker'
    if (-not $packageNow) {
        throw 'Add-AppxPackage finished without an error but the package is not registered'
    }
    Add-Line ("package: " + $packageNow.PackageFullName)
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
