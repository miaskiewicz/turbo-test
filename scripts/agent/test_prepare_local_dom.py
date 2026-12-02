"""Offline controls for revision-checked local dependency preparation."""
import importlib.util
from pathlib import Path
import tempfile
import tomllib
import unittest

SPEC = importlib.util.spec_from_file_location('prepare_dom', Path(__file__).with_name('prepare-local-dom.py'))
DOM = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(DOM)


class PreparationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name) / 'consumer'
        self.producer = Path(self.temp.name) / 'producer with spaces-😀'
        self.root.mkdir()
        for name in (*DOM.CRATES, 'turbo-dom-v8/crate'):
            path = self.producer / 'crates' / name
            path.mkdir(parents=True)
            (path / 'Cargo.toml').write_text('[package]\nname="fixture"\nversion="0.0.0"\n')

    def test_coherent_paths_and_repeat_preparation(self):
        output = DOM.write_overrides(self.root, self.producer)
        patches = tomllib.loads(output.read_text())['patch']['crates-io']
        self.assertEqual(set(patches), set(DOM.CRATES) | {'turbo-dom-v8'})
        for name in DOM.CRATES:
            self.assertEqual(Path(patches[name]['path']), self.producer / 'crates' / name)
        self.assertEqual(DOM.write_overrides(self.root, self.producer), output)

    def test_preserves_existing_configuration(self):
        directory = self.root / '.cargo'
        directory.mkdir()
        config = directory / 'config.toml'
        config.write_text('[build]\njobs=1\n')
        with self.assertRaisesRegex(ValueError, 'existing Cargo'):
            DOM.write_overrides(self.root, self.producer)
        self.assertEqual(config.read_text(), '[build]\njobs=1\n')

    def test_rejects_symlinked_configuration(self):
        (self.root / '.cargo').symlink_to(self.producer, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, 'symlinked'):
            DOM.write_overrides(self.root, self.producer)

    def test_missing_crate_does_not_write_configuration(self):
        (self.producer / 'crates/turbo-dom-raster/Cargo.toml').unlink()
        with self.assertRaisesRegex(ValueError, 'missing prepared crate'):
            DOM.write_overrides(self.root, self.producer)
        self.assertFalse((self.root / '.cargo/config.toml').exists())

    def test_requires_coherent_full_revision(self):
        def manifest(revisions):
            (self.root / 'Cargo.toml').write_text('[patch.crates-io]\n' + '\n'.join(
                f'{name} = {{ rev = "{rev}" }}' for name, rev in zip(DOM.CRATES, revisions)))
        manifest(['a' * 40] * 4)
        self.assertEqual(DOM.expected_revision(self.root), 'a' * 40)
        manifest(['a' * 40] * 3 + ['b' * 40])
        with self.assertRaisesRegex(ValueError, 'must agree'):
            DOM.expected_revision(self.root)
        manifest(['short'] * 4)
        with self.assertRaisesRegex(ValueError, 'full reviewed'):
            DOM.expected_revision(self.root)

    def test_registry_mode_is_read_only_without_local_overrides(self):
        manifest = self.root / 'Cargo.toml'
        manifest.write_text('[package]\nname="consumer"\nversion="0.8.8"\n')
        before = manifest.read_bytes()
        self.assertEqual(DOM.dependency_mode(self.root), 'registry')
        self.assertEqual(manifest.read_bytes(), before)
        self.assertFalse((self.root / '.cargo').exists())

    def test_registry_mode_preserves_user_settings_but_rejects_stale_dom_overrides(self):
        (self.root / 'Cargo.toml').write_text('[package]\nname="consumer"\n')
        directory = self.root / '.cargo'
        directory.mkdir()
        for name in ('config', 'config.toml'):
            config = directory / name
            config.write_text('[build]\njobs=1\n')
            self.assertEqual(DOM.dependency_mode(self.root), 'registry')
            self.assertEqual(config.read_text(), '[build]\njobs=1\n')
            config.write_text('[patch.crates-io]\nturbo-dom = { path = "old" }\n')
            with self.assertRaisesRegex(ValueError, 'local DOM'):
                DOM.dependency_mode(self.root)
            self.assertIn('path = "old"', config.read_text())
            config.unlink()

    def test_reviewed_mode_requires_all_coherent_pins(self):
        manifest = self.root / 'Cargo.toml'
        manifest.write_text('[patch.crates-io]\n' + '\n'.join(
            f'{name} = {{ rev = "' + 'a' * 40 + '" }' for name in DOM.CRATES))
        self.assertEqual(DOM.dependency_mode(self.root), 'reviewed')
        manifest.write_text('[patch.crates-io]\nturbo-dom = { rev = "' + 'a'*40 + '" }\n')
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            DOM.dependency_mode(self.root)

    def test_wrong_checkout_revision_fails_before_preparation(self):
        with self.assertRaisesRegex(ValueError, 'differs from'):
            DOM.verify_checkout(DOM.ROOT, '0' * 40)


if __name__ == '__main__':
    unittest.main()
