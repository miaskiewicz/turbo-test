# Tinybench 6.2.3 runtime asset

`index.js` is the unmodified distributed ESM bundle from the locked Tinybench 6.2.3 npm
package. SHA-256: `4b870d6d20ea10110e7a86564db074a35c9f4dcd6445e47d76fe7ce4e5a0ae8a`. It is embedded in the Rust binary, so crate builds do not
require `node_modules`. The build fingerprint includes these bytes.

The [MIT notice](../../THIRD_PARTY_NOTICES.md) also covers the matching bundled types.
Update this asset, its checksum test, package lock, types and notice together when changing
Tinybench. Run the benchmark parity tests and normalized crate-package verification.
