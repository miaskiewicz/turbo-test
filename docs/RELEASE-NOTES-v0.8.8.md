# v0.8.8 release notes — draft

## Experimental legacy native-addon compatibility

The release branch is developing an optional bridge for legacy NAN addons. A separate Node
process supplies the Node/V8 addon environment, avoiding unsafe V8 C++ symbol shims. Calls
across that process boundary add overhead and can slow tests that use the bridge heavily.
The bridge is off by default, and most backend tests and Node-API addons do not need it.

This is a draft, not a release announcement. On Unix, opt in with
`TURBO_LEGACY_ADDON_BRIDGE=1 TURBO_LEGACY_ADDON_PACKAGES=libxmljs2` (or a comma-separated list
of exact CommonJS package specifiers). The selected package runs in Node, so it needs a compatible
Node executable and addon binary. Some object behaviors and callbacks are unsupported.

An unchanged CFDI certifier suite passed 19/19 against an isolated local consumer checkout with
the bridge enabled; without it, 6 passed and 13 failed on the legacy addon boundary. See
[the project checklist](LEGACY-ADDON-BRIDGE.md) for the verified scope and remaining work.
