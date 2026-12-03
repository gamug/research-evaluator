import { readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, test } from 'vitest';

const root = path.resolve(import.meta.dirname, '../../..');
const read = (file: string) => readFileSync(path.join(root, file), 'utf-8');

/** The `version` of the `[package]` table of a Cargo manifest. */
function cargoVersion(manifest: string): string | undefined {
  const section = manifest.split(/^\[/m).find((part) => part.startsWith('package]'));
  return section?.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
}

const versions = () => ({
  'package.json': (JSON.parse(read('package.json')) as { version: string }).version,
  'src-tauri/Cargo.toml': cargoVersion(read('src-tauri/Cargo.toml')),
  'src-tauri/tauri.conf.json': (
    JSON.parse(read('src-tauri/tauri.conf.json')) as { version: string }
  ).version,
});

test('versions_agree_across_manifests', () => {
  const found = versions();
  const distinct = new Set(Object.values(found));
  expect(distinct.size, `the versions differ: ${JSON.stringify(found)}`).toBe(1);
});

test('the_version_is_a_release_number', () => {
  for (const [file, version] of Object.entries(versions())) {
    expect(version, file).toMatch(/^\d+\.\d+\.\d+$/);
  }
});

test('cargo_version_reads_the_package_table_only', () => {
  const manifest =
    '[dependencies]\nfoo = { version = "9.9.9" }\n\n[package]\nname = "x"\nversion = "1.2.3"\n';
  expect(cargoVersion(manifest)).toBe('1.2.3');
  expect(cargoVersion('[dependencies]\nversion = "9"\n')).toBeUndefined();
});
