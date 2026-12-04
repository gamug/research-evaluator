// @vitest-environment node
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { expect, test, vi } from 'vitest';
import { fetchModel, sha256File } from '../../../scripts/fetch-model.mjs';

const root = path.resolve(import.meta.dirname, '../../..');
const read = (file: string) => readFileSync(path.join(root, file), 'utf-8');
const sha = (text: string) => createHash('sha256').update(text).digest('hex');

const manifestFor = (content: string) => ({
  folder: 'demo',
  files: [
    {
      name: 'model.bin',
      url: 'https://huggingface.co/x/y/resolve/0123456789abcdef0123456789abcdef01234567/model.bin',
      sha256: sha(content),
    },
  ],
});

const respond = (body: string, status = 200) =>
  vi.fn(async () => new Response(body, { status }) as Response);

const folder = () => mkdtempSync(path.join(tmpdir(), 'fetch-model-'));

test('the_script_rejects_a_wrong_checksum', async () => {
  const destination = folder();
  await expect(
    fetchModel({
      manifest: manifestFor('the real model'),
      destination,
      fetchImpl: respond('something else'),
      log: () => {},
    }),
  ).rejects.toThrow(/SHA-256/);
  // Nothing is left behind: not the file, not the partial download.
  expect(readdirSync(destination)).toEqual([]);
});

test('a_correct_download_is_written_and_verified', async () => {
  const destination = folder();
  await fetchModel({
    manifest: manifestFor('the real model'),
    destination,
    fetchImpl: respond('the real model'),
    log: () => {},
  });
  expect(readFileSync(path.join(destination, 'model.bin'), 'utf-8')).toBe('the real model');
  expect(readdirSync(destination)).toEqual(['model.bin']);
});

test('a_file_that_is_already_valid_is_not_downloaded_again', async () => {
  const destination = folder();
  writeFileSync(path.join(destination, 'model.bin'), 'the real model');
  const fetchImpl = respond('the real model');
  await fetchModel({
    manifest: manifestFor('the real model'),
    destination,
    fetchImpl,
    log: () => {},
  });
  expect(fetchImpl).not.toHaveBeenCalled();
});

test('a_damaged_existing_file_is_replaced', async () => {
  const destination = folder();
  writeFileSync(path.join(destination, 'model.bin'), 'damaged');
  await fetchModel({
    manifest: manifestFor('the real model'),
    destination,
    fetchImpl: respond('the real model'),
    log: () => {},
  });
  expect(readFileSync(path.join(destination, 'model.bin'), 'utf-8')).toBe('the real model');
});

test('a_server_error_is_reported_and_leaves_nothing', async () => {
  const destination = folder();
  await expect(
    fetchModel({
      manifest: manifestFor('x'),
      destination,
      fetchImpl: respond('nope', 503),
      log: () => {},
    }),
  ).rejects.toThrow(/503/);
  expect(readdirSync(destination)).toEqual([]);
});

test('a_dropped_connection_is_retried_and_then_succeeds', async () => {
  const destination = folder();
  const fetchImpl = vi
    .fn()
    .mockRejectedValueOnce(new Error('socket hang up'))
    .mockResolvedValueOnce(new Response('busy', { status: 502 }))
    .mockResolvedValueOnce(new Response('the real model'));
  const messages: string[] = [];
  await fetchModel({
    manifest: manifestFor('the real model'),
    destination,
    fetchImpl,
    log: (message: string) => messages.push(message),
    pauseMs: 0,
  });
  expect(fetchImpl).toHaveBeenCalledTimes(3);
  expect(readFileSync(path.join(destination, 'model.bin'), 'utf-8')).toBe('the real model');
  expect(messages.filter((m) => m.includes('Trying again'))).toHaveLength(2);
});

test('it_gives_up_after_three_attempts', async () => {
  const destination = folder();
  const fetchImpl = vi.fn(async () => new Response('down', { status: 503 }) as Response);
  await expect(
    fetchModel({
      manifest: manifestFor('x'),
      destination,
      fetchImpl,
      log: () => {},
      pauseMs: 0,
    }),
  ).rejects.toThrow(/503/);
  expect(fetchImpl).toHaveBeenCalledTimes(3);
  expect(readdirSync(destination)).toEqual([]);
});

test('a_checksum_mismatch_and_a_client_error_are_not_retried', async () => {
  for (const [body, status, pattern] of [
    ['something else', 200, /SHA-256/],
    ['missing', 404, /404/],
  ] as const) {
    const fetchImpl = respond(body, status);
    await expect(
      fetchModel({
        manifest: manifestFor('the real model'),
        destination: folder(),
        fetchImpl,
        log: () => {},
        pauseMs: 0,
      }),
    ).rejects.toThrow(pattern);
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  }
});

test('sha256_of_a_file_is_its_hex_digest', async () => {
  const destination = folder();
  const file = path.join(destination, 'a.txt');
  writeFileSync(file, 'abc');
  expect(await sha256File(file)).toBe(sha('abc'));
  expect(existsSync(file)).toBe(true);
});

// The embedder checks the same files when it loads them, so the two lists must agree.
test('the_manifest_matches_the_checksums_in_the_embedder', () => {
  const manifest = JSON.parse(read('scripts/model-manifest.json')) as {
    folder: string;
    files: { name: string; sha256: string }[];
  };
  const rust = read('src-tauri/src/embed/onnx.rs');
  const constant = (name: string) =>
    rust.match(new RegExp(String.raw`pub const ${name}: &str =\s*"([^"]+)"`))?.[1];
  const byName = Object.fromEntries(manifest.files.map((f) => [f.name, f.sha256]));
  // The constants must be found, or the comparison below would be undefined against undefined.
  for (const name of ['MODEL_FILE', 'TOKENIZER_FILE', 'MODEL_SHA256', 'TOKENIZER_SHA256']) {
    expect(constant(name), name).toBeTruthy();
  }
  expect(byName[constant('MODEL_FILE') ?? '']).toBe(constant('MODEL_SHA256'));
  expect(byName[constant('TOKENIZER_FILE') ?? '']).toBe(constant('TOKENIZER_SHA256'));
  expect(manifest.folder).toBe('multilingual-e5-small');
});

test('the_manifest_is_pinned_to_a_commit_over_https', () => {
  const manifest = JSON.parse(read('scripts/model-manifest.json')) as {
    files: { url: string; sha256: string }[];
  };
  for (const file of manifest.files) {
    expect(file.url).toMatch(/^https:\/\/huggingface\.co\/[^/]+\/[^/]+\/resolve\/[0-9a-f]{40}\//);
    expect(file.sha256).toMatch(/^[0-9a-f]{64}$/);
  }
});

test('the_resource_list_includes_the_model', () => {
  const bundle = JSON.parse(read('src-tauri/tauri.bundle.conf.json')) as {
    bundle: { resources: Record<string, string> };
  };
  expect(bundle.bundle.resources).toEqual({
    'resources/models/multilingual-e5-small/*': 'models/multilingual-e5-small/',
  });
});

// A plain `cargo build` or `cargo test` must not need the 118 MB model, so only the bundle
// configuration lists it.
test('the_default_configuration_does_not_need_the_model', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json')) as {
    bundle: { resources?: unknown };
  };
  expect(config.bundle.resources).toBeUndefined();
});

test('the_installer_build_fetches_the_model_and_uses_the_bundle_configuration', () => {
  const script = read('scripts/build-installer.sh');
  const fetchAt = script.indexOf('fetch-model');
  const buildAt = script.indexOf('tauri build');
  expect(fetchAt).toBeGreaterThan(-1);
  expect(fetchAt).toBeLessThan(buildAt);
  expect(script).toContain('--config src-tauri/tauri.bundle.conf.json');
});
