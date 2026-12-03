import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('identity', Path(__file__).with_name('verify-v8-source-identity.py'))
identity = importlib.util.module_from_spec(spec)
spec.loader.exec_module(identity)


class SourceIdentity(unittest.TestCase):
    def test_exact_identity_and_no_production_override(self):
        pins = {key: {'value': key} for key in identity.FIELDS}
        expected = hashlib.sha256(json.dumps(pins, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'crates/turbo-dom-v8/pins-158.json'
            path.parent.mkdir(parents=True)
            path.write_text(json.dumps(pins))
            self.assertEqual(identity.verify(temp, expected), expected)
            with self.assertRaisesRegex(ValueError, 'differs'):
                identity.verify(temp)
            pins['v8']['value'] = 'changed source'
            path.write_text(json.dumps(pins))
            with self.assertRaisesRegex(ValueError, 'differs'):
                identity.verify(temp, expected)
            del pins['source']
            path.write_text(json.dumps(pins))
            with self.assertRaisesRegex(ValueError, 'incomplete'):
                identity.verify(temp, expected)

    def test_missing_and_invalid_metadata_fail_closed(self):
        with tempfile.TemporaryDirectory() as temp:
            with self.assertRaises(FileNotFoundError):
                identity.verify(temp)
            path = Path(temp) / 'crates/turbo-dom-v8/pins-158.json'
            path.parent.mkdir(parents=True)
            path.write_text('broken JSON')
            with self.assertRaises(json.JSONDecodeError):
                identity.verify(temp)


if __name__ == '__main__':
    unittest.main()
