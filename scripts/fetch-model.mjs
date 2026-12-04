#!/usr/bin/env node
// Fetches the embedding model once, at build time, into src-tauri/resources/models/ (git-ignored).
// Every file is pinned to a commit of its repository and checked against a SHA-256, so a changed
// or damaged download is refused and removed (adr-019). The application never downloads anything
// at run time. Usage: node scripts/fetch-model.mjs
/* global fetch, console, process, setTimeout */
import { createHash } from 'node:crypto';
import { createReadStream, createWriteStream } from 'node:fs';
import { mkdir, readFile, rename, rm } from 'node:fs/promises';
import path from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';

/** The SHA-256 of a file as lowercase hex. */
export async function sha256File(file) {
  const hash = createHash('sha256');
  await pipeline(createReadStream(file), hash);
  return hash.digest('hex');
}

async function isValid(file, expected) {
  try {
    return (await sha256File(file)) === expected;
  } catch {
    return false;
  }
}

/** A failure worth trying again: the network dropped or the server had a problem. */
class Transient extends Error {}

/** One attempt to download `file` to `target`, keeping nothing unless its SHA-256 matches. */
async function attempt(file, target, fetchImpl) {
  let response;
  try {
    response = await fetchImpl(file.url);
  } catch (error) {
    throw new Transient(`Could not reach the server for ${file.name}: ${error.message}`);
  }
  if (response.status >= 500) {
    throw new Transient(`Could not download ${file.name}: the server answered ${response.status}.`);
  }
  if (!response.ok || !response.body) {
    throw new Error(`Could not download ${file.name}: the server answered ${response.status}.`);
  }
  const partial = `${target}.part`;
  const hash = createHash('sha256');
  try {
    const body = Readable.fromWeb(response.body);
    body.on('data', (chunk) => hash.update(chunk));
    try {
      await pipeline(body, createWriteStream(partial));
    } catch (error) {
      throw new Transient(`The download of ${file.name} was interrupted: ${error.message}`);
    }
    const actual = hash.digest('hex');
    if (actual !== file.sha256) {
      // Not transient: the file at that address is not the one that was approved.
      throw new Error(
        `${file.name} does not match its SHA-256 (expected ${file.sha256}, got ${actual}); it was not kept.`,
      );
    }
    await rename(partial, target);
  } catch (error) {
    await rm(partial, { force: true });
    throw error;
  }
}

/** Downloads one file, trying again after a network error or a server error, up to `attempts`. */
async function download(file, target, { fetchImpl, attempts, pauseMs, log }) {
  for (let number = 1; ; number += 1) {
    try {
      return await attempt(file, target, fetchImpl);
    } catch (error) {
      if (!(error instanceof Transient) || number >= attempts) {
        throw error instanceof Transient ? new Error(error.message) : error;
      }
      log(`${error.message} Trying again (${number + 1} of ${attempts}).`);
      await new Promise((resolve) => setTimeout(resolve, pauseMs));
    }
  }
}

/**
 * Makes sure every file of the manifest is in `destination` and valid. A valid file is left
 * alone, a missing or damaged one is downloaded again.
 */
export async function fetchModel({
  manifest,
  destination,
  fetchImpl = fetch,
  log = console.log,
  attempts = 3,
  pauseMs = 2000,
}) {
  await mkdir(destination, { recursive: true });
  for (const file of manifest.files) {
    const target = path.join(destination, file.name);
    if (await isValid(target, file.sha256)) {
      log(`${file.name}: already present and valid`);
      continue;
    }
    log(`${file.name}: downloading`);
    await rm(target, { force: true });
    await download(file, target, { fetchImpl, attempts, pauseMs, log });
    log(`${file.name}: verified`);
  }
}

const here = path.dirname(fileURLToPath(import.meta.url));
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const manifest = JSON.parse(await readFile(path.join(here, 'model-manifest.json'), 'utf-8'));
  const destination = path.join(here, '..', 'src-tauri', 'resources', 'models', manifest.folder);
  fetchModel({ manifest, destination }).catch((error) => {
    console.error(error.message);
    process.exit(1);
  });
}
