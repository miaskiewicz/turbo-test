param(
  [ValidateSet('x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu')]
  [string]$Target = 'x86_64-pc-windows-msvc'
)
$ErrorActionPreference = 'Stop'
$mode = python "$env:GITHUB_WORKSPACE/scripts/agent/prepare-local-dom.py" --dependency-mode
if ($LASTEXITCODE -ne 0) { throw 'Dependency mode verification failed' }
if ($mode -eq 'registry') {
  foreach ($key in @('RUSTY_V8_ARCHIVE', 'RUSTY_V8_ARCHIVE_SHA256', 'RUSTY_V8_SRC_BINDING_PATH', 'RUSTY_V8_SRC_BINDING_SHA256')) {
    if (-not [Environment]::GetEnvironmentVariable($key)) { throw "Missing verified release SDK input: $key" }
  }
  [ordered]@{
    archiveSha256 = $env:RUSTY_V8_ARCHIVE_SHA256
    bindingSha256 = $env:RUSTY_V8_SRC_BINDING_SHA256
    consumer = $env:GITHUB_SHA
    dependencyMode = 'registry'
    note = 'Uses the permanent checksum-verified release SDK; no local crate/source override was installed.'
  } | ConvertTo-Json | Set-Content -Encoding utf8 "$env:GITHUB_WORKSPACE/legacy-addon-sdk-receipt.json"
  return
}
if ($mode -ne 'reviewed') { throw 'Unknown dependency mode' }
$platforms = @{
  'x86_64-pc-windows-msvc' = @{
    artifact = '15368089622'
    zip = '3b5039983937b58325fc587db64efdd7712ed7c8f59e82c8d28f5932adc73b76'
    library = 'd886d46a97b38dec2c43f916b5f6695850b2809ca11f3d4328931bfcd58a2f6a'
    binding = '029c85783ef46cd793de3511fab718c8d533fd62049988f1f17b384345f686c0'
    archive = 'rusty_v8.lib'
    source = '5de280838572cbd5d67fd4d1e5c83d910377da67'
    run = '46375446888'
  }
  'x86_64-unknown-linux-gnu' = @{
    artifact = '15352635657'
    zip = '2c3dbc7f49823564d6098d3febb882a88fd933106daedd33524541c398189700'
    library = '851254a89431abc4e53cf1a31616f6a54ff65f179f7df3df81bcb56d12e77698'
    binding = 'b8155c3f25a1d6ff3dc8f4625db5872f21240bd38552143db0072615d7a5a149'
    archive = 'librusty_v8.a'
    source = '977bf533914eb75ec3d5560fee7d66705af62cf8'
    run = '46354648489'
  }
}
$platform = $platforms[$Target]
$artifact = $platform.artifact
$expectedZip = $platform.zip
$expectedLibrary = $platform.library
$expectedBinding = $platform.binding
$sdkRoot = Join-Path $env:RUNNER_TEMP 'turbo-test-reviewed-sdk'
New-Item -ItemType Directory -Force $sdkRoot | Out-Null
$zip = Join-Path $sdkRoot 'sdk.zip'
$headers = @{ Authorization = "Bearer $env:GH_TOKEN"; Accept = 'application/vnd.github+json' }
Invoke-WebRequest -Headers $headers -Uri "https://api.github.com/repos/miaskiewicz/turbo-dom/actions/artifacts/$artifact/zip" -OutFile $zip
if ((Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expectedZip) { throw 'SDK artifact ZIP checksum mismatch' }
$raw = Join-Path $sdkRoot 'raw'
Expand-Archive -Path $zip -DestinationPath $raw -Force
$library = Join-Path $raw $platform.archive
$binding = Join-Path $raw 'src_binding.rs'
if ((Get-FileHash $library -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expectedLibrary) { throw 'SDK library checksum mismatch' }
if ((Get-FileHash $binding -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expectedBinding) { throw 'SDK binding checksum mismatch' }
$producer = Join-Path $env:GITHUB_WORKSPACE '.sdk-source'
$producerRef = 'dfce660f99b15de6c327c14154d2c872c46e1eba'
if ((git -C $producer rev-parse HEAD).Trim() -ne $producerRef) { throw 'SDK generator revision differs' }
python "$producer/scripts/prepare-generated.py" --download
if ($LASTEXITCODE -ne 0) { throw 'Generated fork preparation failed' }
$bundle = Join-Path $sdkRoot 'verified'
python "$producer/crates/turbo-dom-v8/scripts/sdk_bundle_158.py" create --out $bundle --archive $library --binding $binding --target $Target --variant default
if ($LASTEXITCODE -ne 0) { throw 'SDK bundle creation failed' }
$verified = python "$producer/crates/turbo-dom-v8/scripts/sdk_bundle_158.py" verify --bundle $bundle --target $Target --variant default | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'SDK verification failed' }
$verified.psobject.Properties | ForEach-Object { "$($_.Name)=$($_.Value)" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV }
python "$env:GITHUB_WORKSPACE/scripts/agent/prepare-local-dom.py" --producer $producer
if ($LASTEXITCODE -ne 0) { throw 'Coherent DOM preparation failed' }
$fork = (Resolve-Path "$producer/crates/turbo-dom-v8/crate").Path.Replace('\', '/')
"TURBO_REVIEW_V8_FORK=$fork" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV
[ordered]@{
  consumer = $env:GITHUB_SHA
  producer = $producerRef
  originalProducer = $platform.source
  producerRun = $platform.run
  artifact = $artifact
  target = $Target
  variant = 'default'
  zipSha256 = $expectedZip
  librarySha256 = $expectedLibrary
  bindingSha256 = $expectedBinding
  node = (node --version)
  rust = (rustc --version)
} | ConvertTo-Json | Out-File -Encoding utf8 (Join-Path $env:GITHUB_WORKSPACE 'legacy-addon-sdk-receipt.json')
