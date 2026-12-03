#!/usr/bin/env python3
"""Require the published 158 source identity before building a baseline SDK."""
import hashlib
import json
from pathlib import Path
import sys

# Canonical sourceIdentity from immutable turbo-dom v0.8.8 release metadata.
EXPECTED = '173b232ffb56fd523a9323be931f3ba32d3668666389f64ba0f139a507362c03'
FIELDS = ('package', 'version', 'source', 'v8', 'patches', 'generated')


def verify(producer, expected=EXPECTED):
    pins = json.loads((Path(producer) / 'crates/turbo-dom-v8/pins-158.json').read_text())
    try:
        identity = {key: pins[key] for key in FIELDS}
    except KeyError as error:
        raise ValueError('incomplete V8 source identity') from error
    encoded = json.dumps(identity, sort_keys=True, separators=(',', ':')).encode()
    actual = hashlib.sha256(encoded).hexdigest()
    if actual != expected:
        raise ValueError('V8 source differs from the published 158.0.0 crate')
    return actual


if __name__ == '__main__':
    print(verify(sys.argv[1]))
