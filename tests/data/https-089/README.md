# Local TLS oracle

The server creates a fresh test CA, certificate and private keys with OpenSSL.
They live in a private temporary directory and are removed after the oracle exits.
No private key is checked in. Node and OpenSSL are required for these Unix tests.

`ca.pem` is only a public, artificial certificate for the trust-store parsing unit
control. It is not the server oracle's trust anchor and has no checked-in signing key.
Never install this test CA in a system trust store.
