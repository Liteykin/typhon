# Installs Typhon on Windows, or brings it up to date:
#
#     irm https://raw.githubusercontent.com/Liteykin/typhon/main/scripts/install.ps1 | iex
#
# It puts one file, `typhon.exe`, into `~\.local\bin`, and changes nothing else. Two variables in
# the environment change that: `$env:TYPHON_VERSION` selects a version, and
# `$env:TYPHON_INSTALL_DIR` a folder. Windows is there from the first version after 0.1.1 on.
# `install.sh` is the same for other systems.
#
# `typhon update` has this file inside of it and runs it too. It sets `TYPHON_INSTALLED` to its own
# version, so that nothing happens if that is the newest one.
#
# Everything is in a function, and the last lines call it. So nothing happens if the download of
# this file is cut off.

function Install-Typhon {
    $ErrorActionPreference = 'Stop'
    $project = 'https://github.com/Liteykin/typhon'
    # The tests set this to a folder of their own.
    $releases = if ($env:TYPHON_RELEASES) { $env:TYPHON_RELEASES } else { "$project/releases" }
    $folder = if ($env:TYPHON_INSTALL_DIR) { $env:TYPHON_INSTALL_DIR } else { "$env:USERPROFILE\.local\bin" }
    $wanted = "$env:TYPHON_VERSION" -replace '^v', ''
    $installed = "$env:TYPHON_INSTALLED"
    if ($wanted -match '[^0-9A-Za-z.+-]') { throw "``$wanted`` is no version. All versions are at $project/releases" }
    # Other programs with these names, such as those of Git, take other options.
    $curl = "$env:SystemRoot\System32\curl.exe"
    $tar = "$env:SystemRoot\System32\tar.exe"
    $temporary = Join-Path ([IO.Path]::GetTempPath()) "typhon-install-$PID"

    # Downloads a file. Returns whether there is one at this address.
    function Get-Download($address, $file) {
        # Only the tests download without encryption, and from this computer.
        $allowed = if ($address -like 'http://127.0.0.1:*') { '=http' } else { '=https' }
        # A file with settings for curl may set a proxy, but not switch off the check of who answers.
        $status = & $curl --no-insecure --no-include --proto $allowed --connect-timeout 20 --speed-limit 1 `
            --speed-time 30 --retry 3 --retry-max-time 60 -fsSL -w '%{http_code}' --stderr "$temporary\problem" -o $file $address
        if ($LASTEXITCODE -eq 0 -and $status -eq '200') { return $true }
        if ($status -eq '404') { return $false }
        throw "can't download $address`n$(Get-Content -Raw "$temporary\problem")"
    }

    # The environment of a program names the processor that Windows imitates for it, if it does.
    $system = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
    $processor = (Get-ItemProperty $system).PROCESSOR_ARCHITECTURE
    $target = switch ($processor) {
        'AMD64' { 'x86_64-pc-windows-msvc' }
        'ARM64' { 'aarch64-pc-windows-msvc' }
        default { throw "Typhon doesn't run on Windows with a processor of the kind $processor. It runs on x86-64 and ARM64." }
    }

    $null = New-Item -ItemType Directory -Force $temporary
    try {
        # The list of checksums also says which version is the latest.
        $from = if ($wanted) { "$releases/download/v$wanted" } else { "$releases/latest/download" }
        if (-not (Get-Download "$from/SHA256SUMS" "$temporary\sums")) {
            if ($wanted) { throw "there is no Typhon $wanted. All versions are at $project/releases" }
            throw "there is no release of Typhon yet. $project says how to build it yourself."
        }
        $sums = Get-Content -Raw "$temporary\sums"
        $entry = [regex]::Match($sums, "(?m)^(\w+) [ *](typhon-(\d.*)-$target\.tar\.gz)\r?$")
        if (-not $entry.Success) { throw "this release has nothing for $target." }
        $expected = $entry.Groups[1].Value
        $archive = $entry.Groups[2].Value
        $version = $entry.Groups[3].Value

        if ($version -eq $installed) {
            if ($wanted) { return "Typhon $version is installed already" }
            return "Typhon $version is the newest version"
        }
        if ($installed -and -not $wanted -and [version]($version -replace '-.*') -lt [version]($installed -replace '-.*')) {
            return "Typhon $installed stays, because the newest release is $version"
        }

        "Downloading Typhon $version for $target"
        if (-not (Get-Download "$releases/download/v$version/$archive" "$temporary\$archive")) {
            throw "$archive is missing in the release."
        }
        $found = (Get-FileHash -Algorithm SHA256 "$temporary\$archive").Hash.ToLower()
        if ($found -ne $expected) {
            throw "the download is damaged, so nothing was installed. Its SHA-256 is`n    $found`nand should be`n    $expected"
        }
        & $tar -xzf "$temporary\$archive" -C $temporary
        if ($LASTEXITCODE -ne 0) { throw "can't unpack $archive" }

        # The new program is put next to the old one, and has to start there.
        $folder = (New-Item -ItemType Directory -Force $folder).FullName.TrimEnd('\')
        $new = "$folder\.typhon-$PID.exe"
        Copy-Item -LiteralPath "$temporary\typhon-$version-$target\typhon.exe" $new
        try {
            $null = & $new --version
            if ($LASTEXITCODE -ne 0) { throw "It ends with the code $LASTEXITCODE." }
        } catch {
            Remove-Item -Force -LiteralPath $new
            throw "Typhon doesn't start on this system, so nothing was installed. It needs Windows 11, Windows Server 2025, or a newer one.`n$_"
        }

        # Windows doesn't delete a program that is running, but gives it another name.
        $old = "$folder\.typhon-old-$PID.exe"
        try {
            if (Test-Path -LiteralPath "$folder\typhon.exe") { Move-Item -LiteralPath "$folder\typhon.exe" $old }
            Move-Item -LiteralPath $new "$folder\typhon.exe"
        } catch {
            $problem = $_
            if (Test-Path -LiteralPath $old) { Move-Item -LiteralPath $old "$folder\typhon.exe" }
            Remove-Item -Force -ErrorAction SilentlyContinue -LiteralPath $new
            throw "can't write $folder\typhon.exe, so nothing was installed.`n$problem"
        }
        Get-ChildItem -LiteralPath $folder -Filter '.typhon-old-*.exe' | Remove-Item -Force -ErrorAction SilentlyContinue
    } finally {
        # Something else can still look at a file in there.
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $temporary
    }

    if ($installed) { return "Updated Typhon $installed to $version" }
    "Installed $folder\typhon.exe"
    ''
    if (($env:Path -split ';').TrimEnd('\') -contains $folder) {
        $first = (Get-Command typhon.exe -CommandType Application | Select-Object -First 1).Source
        if ($first -ne "$folder\typhon.exe") {
            "There is another one at $first, which comes first. Remove it to use the new one."
            ''
        }
    } else {
        # The first line keeps the names of variables in the list, and the second one tells other programs.
        $key = 'HKCU:\Environment'
        $list = "(Get-Item $key).GetValue('Path', '', 'DoNotExpandEnvironmentNames')"
        "Windows doesn't look into this folder yet. Run these two lines once, and open a new terminal:"
        ''
        "    Set-ItemProperty $key Path ('$($folder -replace "'", "''");' + $list) -Type ExpandString"
        "    [Environment]::SetEnvironmentVariable('TYPHON_INSTALLED', `$null, 'User')"
        ''
    }
    'Try it:'
    ''
    # In Windows PowerShell, `>` writes UTF-16, which Python doesn't read.
    "    Set-Content hello.py 'print(""Hello from Typhon"")'"
    '    typhon run hello.py'
}

try { Install-Typhon } catch {
    [Console]::Error.WriteLine("error: $_")
    # `exit` would also close the window of somebody who runs this in their terminal.
    if ($PSCommandPath -or $env:TYPHON_INSTALLED) { exit 1 }
    $global:LASTEXITCODE = 1
}
