$ErrorActionPreference = 'Stop'
$artifact = '15368089622'
$expectedZip = '3b5039983937b58325fc587db64efdd7712ed7c8f59e82c8d28f5932adc73b76'
$expectedLibrary = 'd886d46a97b38dec2c43f916b5f6695850b2809ca11f3d4328931bfcd58a2f6a'
$expectedBinding = '029c85783ef46cd793de3511fab718c8d533fd62049988f1f17b384345f686c0'
$sdkRoot = Join-Path $env:RUNNER_TEMP 'turbo-test-windows-sdk'
New-Item -ItemType Directory -Force $sdkRoot | Out-Null
$zip = Join-Path $sdkRoot 'sdk.zip'
$headers = @{ Authorization = "Bearer $env:GH_TOKEN"; Accept = 'application/vnd.github+json' }
Invoke-WebRequest -Headers $headers -Uri "https://api.github.com/repos/miaskiewicz/turbo-dom/actions/artifacts/$artifact/zip" -OutFile $zip
if ((Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expectedZip) { throw 'SDK artifact ZIP checksum mismatch' }
$raw = Join-Path $sdkRoot 'raw'
Expand-Archive -Path $zip -DestinationPath $raw -Force
$library = Join-Path $raw 'rusty_v8.lib'
$binding = Join-Path $raw 'src_binding.rs'
if ((Get-FileHash $library -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expectedLibrary) { throw 'SDK library checksum mismatch' }
if ((Get-FileHash $binding -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expectedBinding) { throw 'SDK binding checksum mismatch' }
$producer = Join-Path $env:GITHUB_WORKSPACE '.sdk-source'
python "$producer/crates/turbo-dom-v8/scripts/generate_158.py" --download --write
if ($LASTEXITCODE -ne 0) { throw 'Generated fork preparation failed' }
$bundle = Join-Path $sdkRoot 'verified'
python "$producer/crates/turbo-dom-v8/scripts/sdk_bundle_158.py" create --out $bundle --archive $library --binding $binding --target x86_64-pc-windows-msvc --variant default
if ($LASTEXITCODE -ne 0) { throw 'SDK bundle creation failed' }
$verified = python "$producer/crates/turbo-dom-v8/scripts/sdk_bundle_158.py" verify --bundle $bundle --target x86_64-pc-windows-msvc --variant default | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'SDK verification failed' }
$verified.psobject.Properties | ForEach-Object { "$($_.Name)=$($_.Value)" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV }
$fork = (Resolve-Path "$producer/crates/turbo-dom-v8/crate").Path.Replace('\', '/')
"TURBO_WINDOWS_V8_FORK=$fork" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV
[ordered]@{
  consumer = $env:GITHUB_SHA
  producer = '07e739b967bcb4b9f5fdb728a0136c5df47befa7'
  originalProducer = '5de280838572cbd5d67fd4d1e5c83d910377da67'
  producerRun = '46375446888'
  artifact = $artifact
  target = 'x86_64-pc-windows-msvc'
  variant = 'default'
  zipSha256 = $expectedZip
  librarySha256 = $expectedLibrary
  bindingSha256 = $expectedBinding
  node = (node --version)
  rust = (rustc --version)
} | ConvertTo-Json | Out-File -Encoding utf8 (Join-Path $env:GITHUB_WORKSPACE 'windows-addon-receipt.json')
