// Build step for offline use (task 1a-12). No dependencies: Node's own
// fs, crypto, and zlib.
//
// After Vite writes dist/, this:
// 1. lists every file in dist/ (app, fonts, songs, Bible, backgrounds),
// 2. writes dist/sw.js from sw/sw.js with that list and a version made
//    from the files' contents (a new build gets a new version only when
//    something changed),
// 3. writes a Brotli copy (.br) next to each text file over 1 KB, for
//    servers that send precompressed files (Caddy `precompressed br`).
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { brotliCompressSync, constants } from 'node:zlib';
import type { Plugin } from 'vite';

const COMPRESS = /\.(?:js|css|html|json|svg|webmanifest|txt|wasm)$/;
const MIN_COMPRESS_BYTES = 1024;
/**
 * Not stored for offline use: the import readers (task 1b-07, about 125 KB
 * compressed) are only for the editor's import screen. Every operator
 * would otherwise download them in the background on the first visit.
 * They still load from the server when the import screen is opened.
 */
const ONLINE_ONLY = /^assets\/formats_wasm_bg-[\w-]+\.wasm$/;

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? walk(path) : [path];
  });
}

export function offlinePlugin(swSource: string): Plugin {
  let outDir = 'dist';
  return {
    name: 'webpresent-offline',
    apply: 'build',
    configResolved(config) {
      outDir = config.build.outDir;
    },
    closeBundle() {
      const files = walk(outDir)
        .map((path) => relative(outDir, path).split('\\').join('/'))
        .filter((file) => file !== 'sw.js' && !file.endsWith('.br'))
        .sort();
      const stored = files.filter((file) => !ONLINE_ONLY.test(file));

      const template = readFileSync(swSource, 'utf8');
      // The version covers the service worker's own code too, so changing
      // only sw/sw.js still gives a new version and a fresh cache.
      const hash = createHash('sha256').update(template);
      for (const file of stored) {
        hash.update(file);
        hash.update(readFileSync(join(outDir, file)));
      }
      const version = hash.digest('hex').slice(0, 12);

      const sw = template
        .replace("'__VERSION__'", JSON.stringify(version))
        .replace('__FILES__', JSON.stringify(stored.map((file) => `./${file}`)));
      writeFileSync(join(outDir, 'sw.js'), sw);

      let compressed = 0;
      for (const file of [...files, 'sw.js']) {
        if (!COMPRESS.test(file)) continue;
        const data = readFileSync(join(outDir, file));
        if (data.length < MIN_COMPRESS_BYTES) continue;
        const br = brotliCompressSync(data, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } });
        writeFileSync(join(outDir, `${file}.br`), br);
        compressed += 1;
      }
      console.log(`offline: sw.js version ${version}, ${stored.length} files stored, ${compressed} .br files`);
    },
  };
}
