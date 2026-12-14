/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

import * as fsSync from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import {
  createCompiler,
  FileUpdateType,
  type CompilerHost,
  type LoadRequest,
  type ModuleFormat,
  type ResolveRequest,
  type ResourceRequest,
  type StyleTransformRequest,
} from '../api.js';
import {createNodeHostFs} from '../src/wasm_host_fs.js';
import {resolveFixtureNodeModules} from './utils.js';

function resolveTransformWasmBinding(): string {
  if (process.env['NG_TRANSFORM_WASM_BINDING']) {
    return process.env['NG_TRANSFORM_WASM_BINDING'];
  }
  const runfilesDir = process.env['JS_BINARY__RUNFILES'] || process.env['RUNFILES_DIR'];
  if (runfilesDir) {
    const candidates = [
      path.join(
        runfilesDir,
        '_main/packages/compiler-cli/preprocessor/crates/ng-transform/ng_transform_wasm/ng_transform_wasm.js',
      ),
      path.join(
        runfilesDir,
        'angular/packages/compiler-cli/preprocessor/crates/ng-transform/ng_transform_wasm/ng_transform_wasm.js',
      ),
      path.join(
        runfilesDir,
        'packages/compiler-cli/preprocessor/crates/ng-transform/ng_transform_wasm/ng_transform_wasm.js',
      ),
    ];
    for (const c of candidates) {
      if (fsSync.existsSync(c)) {
        return c;
      }
    }
  }
  const fallback = path.resolve(
    process.cwd(),
    'dist/bin/packages/compiler-cli/preprocessor/crates/ng-transform/ng_transform_wasm/ng_transform_wasm.js',
  );
  if (fsSync.existsSync(fallback)) {
    return fallback;
  }
  throw new Error(`Could not find ng_transform_wasm.js (runfilesDir=${runfilesDir})`);
}

function inferFormat(filePath: string): ModuleFormat | undefined {
  if (filePath.endsWith('.d.ts') || filePath.endsWith('.d.mts') || filePath.endsWith('.d.cts')) {
    return 'dts';
  }
  switch (path.posix.extname(filePath)) {
    case '.ts':
    case '.mts':
    case '.cts':
      return 'ts';
    case '.tsx':
      return 'tsx';
    case '.js':
    case '.mjs':
    case '.cjs':
      return 'js';
    case '.jsx':
      return 'jsx';
    default:
      return undefined;
  }
}

interface RecordedHostActivity {
  resolveBatches: Array<readonly ResolveRequest[]>;
  resourceBatches: Array<readonly ResourceRequest[]>;
  loadBatches: Array<readonly LoadRequest[]>;
  styleTransformBatches: Array<readonly StyleTransformRequest[]>;
}

/**
 * Simulates a Vite / Angular CLI bundler host backed by an in-memory map plus `@angular/core`
 * typings from Bazel runfiles.
 */
function createBundlerTestHost(
  files: Map<string, string>,
  nodeModulesRoot: string,
  options?: {
    transformStyle?: CompilerHost['transformStyle'];
    preprocessExternalStyle?: (id: string, rawCss: string) => string;
    omitResolveResource?: boolean;
  },
): {host: CompilerHost; activity: RecordedHostActivity} {
  const activity: RecordedHostActivity = {
    resolveBatches: [],
    resourceBatches: [],
    loadBatches: [],
    styleTransformBatches: [],
  };

  const resolvePackageDts = (specifier: string): string | null => {
    const candidate = path.join(nodeModulesRoot, specifier, 'index.d.ts');
    if (fsSync.existsSync(candidate)) {
      return candidate.replace(/\\/g, '/');
    }
    const typesCandidate = path.join(nodeModulesRoot, specifier, 'types', 'index.d.ts');
    if (fsSync.existsSync(typesCandidate)) {
      return typesCandidate.replace(/\\/g, '/');
    }
    return null;
  };

  const resolveRelative = (importer: string, specifier: string): string | null => {
    const baseDir = importer.startsWith('\0')
      ? '/app'
      : path.posix.dirname(importer.replace(/\\/g, '/'));
    const raw = specifier.startsWith('/') ? specifier : path.posix.join(baseDir, specifier);
    for (const candidate of [raw, `${raw}.ts`, `${raw}.d.ts`, `${raw}/index.ts`]) {
      if (files.has(candidate)) {
        return candidate;
      }
    }
    return null;
  };

  const host: CompilerHost = {
    async resolve(requests) {
      activity.resolveBatches.push(requests);
      return requests.map((req) => {
        if (files.has(req.specifier)) {
          const isVirtual = req.specifier.startsWith('\0');
          return {
            id: req.specifier,
            idKind: isVirtual ? 'virtual' : 'path',
            format: isVirtual ? 'ts' : inferFormat(req.specifier),
            external: false,
          };
        }
        if (req.specifier.startsWith('.') || req.specifier.startsWith('/')) {
          const found = resolveRelative(req.importer, req.specifier);
          if (!found) {
            return null;
          }
          return {
            id: found,
            idKind: 'path',
            format: inferFormat(found),
            external: false,
          };
        }
        const pkg = resolvePackageDts(req.specifier);
        if (pkg) {
          return {
            id: pkg,
            idKind: 'path',
            format: 'dts',
            external: true,
          };
        }
        return null;
      });
    },

    async load(requests) {
      activity.loadBatches.push(requests);
      return requests.map((req) => {
        const mem = files.get(req.id);
        if (mem !== undefined) {
          const code =
            req.kind === 'style' && options?.preprocessExternalStyle
              ? options.preprocessExternalStyle(req.id, mem)
              : mem;
          const format =
            req.kind === 'module'
              ? req.id.startsWith('\0')
                ? 'ts'
                : inferFormat(req.id)
              : undefined;
          return format ? {code, format} : {code};
        }
        if (fsSync.existsSync(req.id)) {
          const code = fsSync.readFileSync(req.id, 'utf8');
          const format = req.kind === 'module' ? inferFormat(req.id) : undefined;
          return format ? {code, format} : {code};
        }
        return null;
      });
    },
  };

  if (!options?.omitResolveResource) {
    host.resolveResource = async (requests) => {
      activity.resourceBatches.push(requests);
      return requests.map((req) => {
        const found = resolveRelative(req.containingFile, req.url);
        if (!found) {
          return null;
        }
        return {id: found, idKind: 'path'};
      });
    };
  }

  if (options?.transformStyle) {
    const fn = options.transformStyle;
    host.transformStyle = async (requests) => {
      activity.styleTransformBatches.push(requests);
      return fn(requests);
    };
  }

  return {host, activity};
}

/** Tiny Sass-like preprocessor used to verify host CSS transforms run before ShadowCss. */
function fakeCssPreprocessor(raw: string): string {
  const vars = new Map<string, string>();
  const remaining: string[] = [];
  for (const part of raw.split(';')) {
    const trimmed = part.trim();
    const match = trimmed.match(/^(\$[a-zA-Z0-9_-]+)\s*:\s*(.+)$/);
    if (match) {
      vars.set(match[1], match[2].trim());
    } else if (trimmed.length > 0) {
      remaining.push(part);
    }
  }
  let out = remaining.join(';');
  if (out.trim().length > 0 && raw.trimEnd().endsWith('}') === false && out.includes('{')) {
    out += ';';
  }
  for (const [name, value] of vars) {
    out = out.split(name).join(value);
  }
  return out;
}

describe('WasmCompiler (BatchingHost + inline style transforms)', () => {
  const nodeModulesRoot = resolveFixtureNodeModules();
  const wasmBinding = resolveTransformWasmBinding();

  it('extracts inline styles and template <style>, lets host process CSS before ShadowCss, and loads external resources', async () => {
    const files = new Map<string, string>([
      [
        '/app/tokens.ts',
        `export const SHARED_STYLE = '$accent: crimson; .shared { color: $accent; }';\n`,
      ],
      [
        '/app/app.html',
        `<link rel="stylesheet" href="./linked.scss">\n` +
          `<style>$gap: 12px; .inline-tpl { gap: $gap; }</style>\n` +
          `<button class="btn">Click</button>\n`,
      ],
      ['/app/ext.scss', `$ext: navy; .ext { color: $ext; }`],
      ['/app/linked.scss', `$lnk: teal; .linked { color: $lnk; }`],
      [
        '/app/app.ts',
        `import {Component} from '@angular/core';
import {SHARED_STYLE} from './tokens';

@Component({
  selector: 'app-root',
  templateUrl: './app.html',
  styleUrls: ['./ext.scss'],
  styles: [SHARED_STYLE, '$bg: ivory; :host { background: $bg; }'],
})
export class AppComponent {}
`,
      ],
    ]);

    const {host, activity} = createBundlerTestHost(files, nodeModulesRoot, {
      transformStyle: async (reqs) => reqs.map((req) => ({code: fakeCssPreprocessor(req.data)})),
    });

    const compiler = await createCompiler({
      host,
      entryPoints: ['/app/app.ts'],
      rootDir: '/app',
      supportTestBed: true,
      wasmBinding,
    });

    try {
      const result = await compiler.compile();
      expect(result.optionDiagnostics).toEqual([]);
      expect(Object.keys(result.diagnosticsMap)).toEqual([]);

      const appFile = result.files.find((f) => f.filePath === '/app/app.ts');
      expect(appFile).toBeDefined();
      const code = appFile!.code;

      // Host preprocessed external styleUrls & template <link> before ShadowCss.
      expect(code).toContain('.ext[_ngcontent-%COMP%] { color: navy; }');
      expect(code).toContain('.linked[_ngcontent-%COMP%] { color: teal; }');
      // Host preprocessed inline @Component({ styles }) (including cross-file const) & template <style> before ShadowCss.
      expect(code).toContain('.shared[_ngcontent-%COMP%] { color: crimson; }');
      expect(code).toContain('[_nghost-%COMP%] { background: ivory; }');
      expect(code).toContain('.inline-tpl[_ngcontent-%COMP%] { gap: 12px; }');

      // Verify exact metadata passed to transformStyle (external + inline in Angular precedence order).
      const allStyleReqs = activity.styleTransformBatches.flat();
      expect(allStyleReqs).toEqual([
        {
          containingFile: '/app/app.ts',
          className: 'AppComponent',
          index: 0,
          origin: 'external',
          resourcePath: '/app/ext.scss',
          data: '$ext: navy; .ext { color: $ext; }',
        },
        {
          containingFile: '/app/app.html',
          className: 'AppComponent',
          index: 0,
          origin: 'external',
          resourcePath: '/app/linked.scss',
          data: '$lnk: teal; .linked { color: $lnk; }',
        },
        {
          containingFile: '/app/app.ts',
          className: 'AppComponent',
          index: 0,
          origin: 'component',
          data: '$accent: crimson; .shared { color: $accent; }',
        },
        {
          containingFile: '/app/app.ts',
          className: 'AppComponent',
          index: 1,
          origin: 'component',
          data: '$bg: ivory; :host { background: $bg; }',
        },
        {
          containingFile: '/app/app.html',
          className: 'AppComponent',
          index: 0,
          origin: 'template',
          data: '$gap: 12px; .inline-tpl { gap: $gap; }',
        },
      ]);
    } finally {
      compiler.close();
    }
  });

  it('batches inline styles from multiple components in a chunk into a single transformStyle wave', async () => {
    const files = new Map<string, string>([
      [
        '/app/a.ts',
        `import {Component} from '@angular/core';
@Component({selector: 'cmp-a', template: '<p>a</p>', styles: ['$a: red; p { color: $a; }']})
export class CmpA {}
`,
      ],
      [
        '/app/b.ts',
        `import {Component} from '@angular/core';
import {CmpA} from './a';
@Component({selector: 'cmp-b', imports: [CmpA], template: '<cmp-a />', styles: ['$b: blue; :host { color: $b; }']})
export class CmpB {}
`,
      ],
    ]);

    const {host, activity} = createBundlerTestHost(files, nodeModulesRoot, {
      transformStyle: async (reqs) => reqs.map((req) => ({code: fakeCssPreprocessor(req.data)})),
    });

    const compiler = await createCompiler({
      host,
      entryPoints: ['/app/b.ts'],
      rootDir: '/app',
      wasmBinding,
    });

    try {
      const result = await compiler.compile();
      expect(Object.keys(result.diagnosticsMap)).toEqual([]);
      // Both components' inline styles should coalesce into a single batched callback wave.
      expect(activity.styleTransformBatches.length).toBe(1);
      expect(activity.styleTransformBatches[0].length).toBe(2);
    } finally {
      compiler.close();
    }
  });

  it('handles null passthrough, empty-style Emulated->None downgrade, and transformStyle errors', async () => {
    const files = new Map<string, string>([
      [
        '/app/app.ts',
        `import {Component} from '@angular/core';

@Component({
  selector: 'pass-cmp',
  template: '<div>pass</div>',
  styles: ['.raw { display: flex; }'],
})
export class PassCmp {}

@Component({
  selector: 'empty-cmp',
  template: '<div>empty</div>',
  styles: ['$only-var: 42px;'],
})
export class EmptyCmp {}

@Component({
  selector: 'err-cmp',
  template: '<div>err</div>',
  styles: ['@broken {'],
})
export class ErrCmp {}
`,
      ],
    ]);

    const {host} = createBundlerTestHost(files, nodeModulesRoot, {
      transformStyle: async (reqs) =>
        reqs.map((req) => {
          if (req.className === 'PassCmp') {
            return null;
          }
          if (req.className === 'EmptyCmp') {
            return {code: '   '};
          }
          return {error: 'Unexpected token in inline SCSS'};
        }),
    });

    const compiler = await createCompiler({
      host,
      entryPoints: ['/app/app.ts'],
      rootDir: '/app',
      wasmBinding,
    });

    try {
      const result = await compiler.compile();
      const appFile = result.files.find((f) => f.filePath === '/app/app.ts');
      expect(appFile).toBeDefined();
      // PassCmp keeps its raw CSS and still receives ShadowCss scoping.
      expect(appFile!.code).toContain('.raw[_ngcontent-%COMP%] { display: flex; }');
      // EmptyCmp downgrades Emulated (0) -> None (2) once transformed CSS is blank.
      const emptyBlock = appFile!.code.slice(appFile!.code.indexOf('class EmptyCmp'));
      expect(emptyBlock).toContain('encapsulation: 2');

      // ErrCmp surfaces a clean diagnostic with the host error message.
      const diags = result.diagnosticsMap['/app/app.ts'] ?? [];
      expect(diags.some((d) => d.messageText.includes('Unexpected token in inline SCSS'))).toBe(
        true,
      );
    } finally {
      compiler.close();
    }
  });

  it('supports externalRuntimeStyles while still transforming inline styles via transformStyle', async () => {
    const files = new Map<string, string>([
      [
        '/app/app.html',
        `<link rel="stylesheet" href="./linked.css"><style>.t { color: green; }</style>`,
      ],
      ['/app/ext.css', `.ext { color: blue; }`],
      ['/app/linked.css', `.linked { color: gray; }`],
      [
        '/app/app.ts',
        `import {Component} from '@angular/core';
@Component({
  selector: 'app-root',
  templateUrl: './app.html',
  styleUrls: ['./ext.css'],
  styles: ['$c: purple; .inline { color: $c; }'],
})
export class AppComponent {}
`,
      ],
    ]);

    const {host, activity} = createBundlerTestHost(files, nodeModulesRoot, {
      transformStyle: async (reqs) => reqs.map((req) => ({code: fakeCssPreprocessor(req.data)})),
    });

    const compiler = await createCompiler({
      host,
      entryPoints: ['/app/app.ts'],
      rootDir: '/app',
      externalRuntimeStyles: true,
      wasmBinding,
    });

    try {
      const result = await compiler.compile();
      expect(Object.keys(result.diagnosticsMap)).toEqual([]);
      const appFile = result.files.find((f) => f.filePath === '/app/app.ts')!;
      expect(appFile.code).toContain('ɵɵExternalStylesFeature');
      expect(appFile.code).toContain('/app/ext.css');
      expect(appFile.code).toContain('/app/linked.css');
      expect(appFile.code).toContain('.inline[_ngcontent-%COMP%] { color: purple; }');
      expect(appFile.code).toContain('.t[_ngcontent-%COMP%] { color: green; }');
      // External styles must not be passed to transformStyle when externalRuntimeStyles is true.
      const origins = activity.styleTransformBatches.flat().map((r) => r.origin);
      expect(origins).toEqual(['component', 'template']);
    } finally {
      compiler.close();
    }
  });

  it('supports incremental rebuilds, resource owner lookup, HMR updates, and virtual entry points', async () => {
    let themeColor = 'orange';
    const virtualEntry = '\0virtual:app.ts';
    const files = new Map<string, string>([
      ['/app/app.html', `<h1>Hello</h1>`],
      [
        virtualEntry,
        `import {Component} from '@angular/core';
@Component({
  selector: 'app-root',
  templateUrl: '/app/app.html',
  styles: ['h1 { color: var(--theme); }'],
})
export class AppComponent {}
`,
      ],
    ]);

    const {host} = createBundlerTestHost(files, nodeModulesRoot, {
      // Omit resolveResource to also verify fallback to host.resolve.
      omitResolveResource: true,
      transformStyle: async (reqs) =>
        reqs.map((req) => ({code: req.data.replace('var(--theme)', themeColor)})),
    });

    const compiler = await createCompiler({
      host,
      entryPoints: [{id: virtualEntry, idKind: 'virtual'}],
      rootDir: '/app',
      enableHmr: true,
      sourceMaps: true,
      wasmBinding,
    });

    try {
      const initial = await compiler.compile();
      expect(Object.keys(initial.diagnosticsMap)).toEqual([]);
      const file1 = initial.files.find((f) => f.filePath === virtualEntry)!;
      expect(file1.code).toContain('h1[_ngcontent-%COMP%] { color: orange; }');
      expect(file1.sourceMapJson).toBeDefined();
      compiler.recordSuccessfulEmit(initial.files.map((f) => f.filePath));

      // Template-to-component reverse lookup for bundler watch/HMR invalidation.
      const owners = compiler.getTsFileForTemplate('/app/app.html');
      expect(owners?.some((o) => o.tsFilePath === virtualEntry)).toBe(true);

      // Update style preprocessing dependency (e.g. a Sass partial changed) & invalidate component.
      themeColor = 'seagreen';
      compiler.invalidateFiles([
        {filePath: virtualEntry, updateType: FileUpdateType.Changed, idKind: 'virtual'},
      ]);
      const rebuilt = await compiler.compile();
      expect(rebuilt.emitFilter?.needsEmit).toContain(virtualEntry);
      const file2 = rebuilt.files.find((f) => f.filePath === virtualEntry)!;
      expect(file2.code).toContain('h1[_ngcontent-%COMP%] { color: seagreen; }');

      // HMR update module also invokes transformStyle fresh.
      themeColor = 'gold';
      const hmrCode = await compiler.emitHmrUpdateModule(virtualEntry, 'AppComponent');
      expect(hmrCode).not.toBeNull();
      expect(hmrCode!).toContain('h1[_ngcontent-%COMP%] { color: gold; }');
    } finally {
      compiler.close();
    }
  });

  it('supports hybrid tsconfigPath + hostFs mode with selective async transformStyle (no JS resolve/load)', async () => {
    const tmpDir = fsSync.mkdtempSync(path.join(os.tmpdir(), 'ng-compiler-hybrid-'));
    try {
      const normDir = tmpDir.replace(/\\/g, '/');
      fsSync.symlinkSync(nodeModulesRoot, path.join(tmpDir, 'node_modules'));
      fsSync.writeFileSync(
        path.join(tmpDir, 'tsconfig.json'),
        JSON.stringify({
          compilerOptions: {
            target: 'ES2022',
            module: 'ES2022',
            moduleResolution: 'bundler',
            experimentalDecorators: true,
          },
          include: ['src/**/*.ts'],
        }),
      );
      fsSync.mkdirSync(path.join(tmpDir, 'src'), {recursive: true});
      fsSync.writeFileSync(
        path.join(tmpDir, 'src/app.scss'),
        `$brand: var(--brand-color); .banner { color: $brand; }`,
      );
      fsSync.writeFileSync(
        path.join(tmpDir, 'src/app.ts'),
        `import {Component} from '@angular/core';
@Component({
  selector: 'app-root',
  template: '<div class="banner">Hi</div>',
  styleUrl: './app.scss',
  styles: ['$pad: 16px; :host { padding: $pad; }'],
})
export class AppComponent {}
`,
      );

      let brandColor = 'rebeccapurple';
      const seenBatches: Array<readonly StyleTransformRequest[]> = [];
      const compiler = await createCompiler({
        tsconfigPath: `${normDir}/tsconfig.json`,
        hostFs: createNodeHostFs(),
        rootDir: normDir,
        enableHmr: true,
        sourceMaps: true,
        includeClassMetadata: true,
        wasmBinding,
        host: {
          async transformStyle(requests) {
            seenBatches.push(requests);
            return requests.map((req) => ({
              code: fakeCssPreprocessor(req.data).replace('var(--brand-color)', brandColor),
            }));
          },
        },
      });

      try {
        const res = await compiler.compile();
        expect(res.optionDiagnostics).toEqual([]);
        expect(Object.keys(res.diagnosticsMap)).toEqual([]);
        const appPath = `${normDir}/src/app.ts`;
        const appFile = res.files.find((f) => f.filePath.endsWith('/src/app.ts'));
        expect(appFile).toBeDefined();
        expect(appFile!.code).toContain('.banner[_ngcontent-%COMP%] { color: rebeccapurple; }');
        expect(appFile!.code).toContain('[_nghost-%COMP%] { padding: 16px; }');
        expect(seenBatches.length).toBe(1);
        expect(seenBatches[0].map((r) => r.origin)).toEqual(['external', 'component']);
        expect(seenBatches[0][0].resourcePath).toContain('/src/app.scss');

        // Simulate a Sass partial changing: invalidate the component and recompile incrementally.
        brandColor = 'mediumseagreen';
        compiler.invalidateFiles([
          {filePath: appFile!.filePath, updateType: FileUpdateType.Changed},
        ]);
        const res2 = await compiler.compile();
        const appFile2 = res2.files.find((f) => f.filePath === appFile!.filePath);
        expect(appFile2!.code).toContain('.banner[_ngcontent-%COMP%] { color: mediumseagreen; }');

        // Also verify HMR picks up the latest transformStyle output.
        brandColor = 'coral';
        const hmrCode = await compiler.emitHmrUpdateModule(appPath, 'AppComponent');
        expect(hmrCode).not.toBeNull();
        expect(hmrCode!).toContain('.banner[_ngcontent-%COMP%] { color: coral; }');
      } finally {
        compiler.close();
      }
    } finally {
      fsSync.rmSync(tmpDir, {recursive: true, force: true});
    }
  });
});
