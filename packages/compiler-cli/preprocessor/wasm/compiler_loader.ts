/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

import * as fsSync from 'node:fs';
import {createRequire} from 'node:module';
import * as path from 'node:path';
import {fileURLToPath} from 'node:url';
import type {
  CompilerHost,
  PartialCompilerHost,
  WasmCompiler,
  WasmCompilerInner,
} from './compiler_wasm.js';
import type * as nga from '../src/types.js';
import type {WasmHostFs} from '../src/wasm_host_fs.js';

export interface LoadCompilerOptions {
  /**
   * Asynchronous bundler host (`resolve`, `resolveResource`, `load`, and optional
   * `transformStyle`).
   *
   * - Without `tsconfigPath` or `hostFs`, `host` must supply `resolve` and `load` (pure
   *   `BatchingHost` mode over an empty filesystem).
   * - Combined with `tsconfigPath` or `hostFs`, any subset of callbacks may be provided (e.g.
   *   `{ transformStyle }`): omitted callbacks stay in Rust's `DefaultFsHost` (`oxc_resolver` +
   *   `hostFs`) with zero JS round-trips.
   */
  host?: CompilerHost | PartialCompilerHost;

  /**
   * Filesystem bridge for `tsconfigPath` or hybrid mode. Defaults to a Node-backed disk host;
   * pass `null` for purely in-memory `virtualFiles`.
   */
  hostFs?: WasmHostFs | null;

  /** Path to `tsconfig.json` (may be combined with a partial or full `host`). */
  tsconfigPath?: string;

  /** Entry points for the compilation graph (paths or `{ id, idKind: 'virtual' }`). */
  entryPoints?: readonly nga.ModuleRef[];

  /** Optional initial in-memory file overrides. */
  virtualFiles?: Record<string, string>;

  /** Run cross-file semantic/optimized compilation (default: `true`). */
  optimize?: boolean;

  /** Compilation mode (`'full'`, `'partial'`, `'local'`, or `'experimental-local'`). */
  compilationMode?: 'full' | 'partial' | 'local' | 'experimental-local';

  /** Project root directory used to compute relative debug/template paths. */
  rootDir?: string;

  /** Additional root directories (`compilerOptions.rootDirs`). */
  rootDirs?: readonly string[];

  /** Emit fine-grained JSON source maps for transformed files. */
  sourceMaps?: boolean;

  /** Emit declaration-only metadata. */
  emitDeclarationOnly?: boolean;

  /** Include per-class resource metadata (`classes`) in compiled file records. */
  includeClassMetadata?: boolean;

  /** Emit `ɵɵExternalStylesFeature` URLs instead of inlining external `styleUrls` / `<link>`s. */
  externalRuntimeStyles?: boolean;

  /** Emit Angular HMR initializers and enable `emitHmrUpdateModule`. */
  enableHmr?: boolean;

  /** Attach template source locations (`ɵɵattachSourceLocations`). */
  enableTemplateSourceLocations?: boolean;

  /** Preserve insignificant whitespace in templates. */
  preserveWhitespaces?: boolean;

  /** Emit `ɵsetClassMetadata` for TestBed support. */
  supportTestBed?: boolean;

  /** Emit JIT mode metadata. */
  supportJitMode?: boolean;

  /** Require explicit `deferredImports` for `@defer` dependencies. */
  onlyExplicitDeferDependencyImports?: boolean;

  /** Preserve legacy optional chaining behavior in templates. */
  legacyOptionalChaining?: boolean;

  /** Enable legacy i18n message ID format. */
  enableI18nLegacyMessageIdFormat?: boolean;

  /** Use external i18n message IDs. */
  i18nUseExternalIds?: boolean;

  /** Normalize line endings in ICU expressions. */
  i18nNormalizeLineEndingsInICUs?: boolean;

  /** Forward additional raw `angularCompilerOptions` (e.g. `strictTemplates`, `extendedDiagnostics`). */
  rawOptions?: Record<string, unknown>;

  /** Additional low-level analyzer options forwarded to `ng-analyze`. */
  analyzerOptions?: Omit<nga.AnalyzerOptions, 'entryPoints' | 'virtualFiles' | 'optimize'>;

  /** Explicit path or bare specifier of the `ng_transform_wasm.js` CJS binding. */
  wasmBinding?: string;
}

interface WasmCompilerModule {
  WasmCompiler?: new (
    requestJson: string,
    hostFs?: WasmHostFs | null,
    useBatchingHost?: boolean,
  ) => WasmCompilerInner;
}

const MODULE_DIR = path.dirname(fileURLToPath(import.meta.url));
const localRequire = createRequire(import.meta.url);

function candidateWasmPaths(options: LoadCompilerOptions): string[] {
  const out: string[] = [];
  if (options.wasmBinding) {
    out.push(options.wasmBinding);
    return out;
  }
  if (process.env['NG_TRANSFORM_WASM_BINDING']) {
    out.push(process.env['NG_TRANSFORM_WASM_BINDING']);
  }

  const runfilesDir = process.env['JS_BINARY__RUNFILES'] || process.env['RUNFILES_DIR'];
  if (runfilesDir) {
    out.push(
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
    );
  }

  out.push(
    path.resolve(MODULE_DIR, '../crates/ng-transform/ng_transform_wasm/ng_transform_wasm.js'),
    path.resolve(MODULE_DIR, '../ng_transform_wasm/ng_transform_wasm.js'),
    path.resolve(
      process.cwd(),
      'dist/bin/packages/compiler-cli/preprocessor/crates/ng-transform/ng_transform_wasm/ng_transform_wasm.js',
    ),
  );
  return out;
}

function loadWasmModule(options: LoadCompilerOptions): WasmCompilerModule {
  const candidates = candidateWasmPaths(options);
  const errors: string[] = [];
  for (const candidate of candidates) {
    if (path.isAbsolute(candidate) && !fsSync.existsSync(candidate)) {
      continue;
    }
    try {
      return localRequire(candidate) as WasmCompilerModule;
    } catch (err) {
      errors.push(`${candidate}: ${err instanceof Error ? err.message : String(err)}`);
    }
  }
  throw new Error(
    `Could not load the ng-transform WebAssembly compiler binding.\n` +
      `Checked:\n  ${candidates.join('\n  ')}` +
      (errors.length > 0 ? `\nErrors:\n  ${errors.join('\n  ')}` : ''),
  );
}

function buildRequestPayload(options: LoadCompilerOptions): Record<string, unknown> {
  const optimize = options.optimize ?? true;
  const analyzerOptions: Record<string, unknown> = {
    ...(options.analyzerOptions ?? {}),
    optimize,
  };
  if (options.virtualFiles !== undefined) {
    analyzerOptions['virtualFiles'] = options.virtualFiles;
  }
  if (options.enableHmr !== undefined) {
    analyzerOptions['enableHmr'] = options.enableHmr;
  }
  if (options.tsconfigPath !== undefined) {
    analyzerOptions['tsconfigPath'] = options.tsconfigPath;
  }

  const transformOptions: Record<string, unknown> = {};
  if (options.externalRuntimeStyles !== undefined) {
    transformOptions['externalRuntimeStyles'] = options.externalRuntimeStyles;
  }
  if (options.enableHmr !== undefined) {
    transformOptions['enableHmr'] = options.enableHmr;
  }
  if (options.enableTemplateSourceLocations !== undefined) {
    transformOptions['enableTemplateSourceLocations'] = options.enableTemplateSourceLocations;
  }
  if (options.preserveWhitespaces !== undefined) {
    transformOptions['preserveWhitespaces'] = options.preserveWhitespaces;
  }
  if (options.supportTestBed !== undefined) {
    transformOptions['supportTestBed'] = options.supportTestBed;
  }
  if (options.supportJitMode !== undefined) {
    transformOptions['supportJitMode'] = options.supportJitMode;
  }
  if (options.onlyExplicitDeferDependencyImports !== undefined) {
    transformOptions['onlyExplicitDeferDependencyImports'] =
      options.onlyExplicitDeferDependencyImports;
  }
  if (options.legacyOptionalChaining !== undefined) {
    transformOptions['legacyOptionalChaining'] = options.legacyOptionalChaining;
  }
  if (options.enableI18nLegacyMessageIdFormat !== undefined) {
    transformOptions['enableI18nLegacyMessageIdFormat'] = options.enableI18nLegacyMessageIdFormat;
  }
  if (options.i18nUseExternalIds !== undefined) {
    transformOptions['i18nUseExternalIds'] = options.i18nUseExternalIds;
  }
  if (options.i18nNormalizeLineEndingsInICUs !== undefined) {
    transformOptions['i18nNormalizeLineEndingsInICUs'] = options.i18nNormalizeLineEndingsInICUs;
  }

  const hostCapabilities = options.host
    ? {
        resolve: typeof options.host.resolve === 'function',
        resolveResource: typeof options.host.resolveResource === 'function',
        load: typeof options.host.load === 'function',
        transformStyle: typeof options.host.transformStyle === 'function',
      }
    : undefined;

  const payload: Record<string, unknown> = {
    analyzerOptions,
    optimize,
    wantsSourceMaps: options.sourceMaps ?? false,
    emitDeclarationOnly: options.emitDeclarationOnly ?? false,
    includeClassMetadata: options.includeClassMetadata ?? false,
    enableStyleTransform: Boolean(options.host?.transformStyle),
    ...(hostCapabilities ? {hostCapabilities} : {}),
    rawOptions: options.rawOptions ?? {},
    transformOptions,
  };
  if (options.tsconfigPath !== undefined) {
    payload['tsconfigPath'] = options.tsconfigPath;
  }
  if (options.entryPoints !== undefined) {
    payload['entryPoints'] = options.entryPoints;
  }
  if (options.compilationMode !== undefined) {
    payload['compilationMode'] = options.compilationMode;
  }
  if (options.rootDir !== undefined) {
    payload['rootDir'] = options.rootDir;
  }
  if (options.rootDirs !== undefined) {
    payload['rootDirs'] = options.rootDirs;
  }
  return payload;
}

/**
 * Loads the WebAssembly-backed Rust Angular compiler (`ng-transform` + `ng-analyze` +
 * `ng-shadow-css`) and wraps it in a {@link WasmCompiler}.
 *
 * When `options.host` is provided, configures `BatchingHost` mode so Vite plugins, Angular CLI,
 * or other bundlers answer `resolve`, `resolveResource`, `load`, and optional `transformStyle`
 * requests across asynchronous pump waves.
 */
export async function loadCompiler(options: LoadCompilerOptions): Promise<WasmCompiler> {
  const hasFsMode = options.tsconfigPath !== undefined || options.hostFs !== undefined;
  const hasHost = options.host !== undefined;
  const hasAnyAsyncHost =
    hasHost &&
    (typeof options.host!.resolve === 'function' ||
      typeof options.host!.resolveResource === 'function' ||
      typeof options.host!.load === 'function' ||
      typeof options.host!.transformStyle === 'function');

  if (hasHost && !hasFsMode) {
    if (typeof options.host!.resolve !== 'function' || typeof options.host!.load !== 'function') {
      throw new Error(
        "WasmCompiler: 'host' must implement 'resolve' and 'load' unless 'tsconfigPath' or 'hostFs' is provided",
      );
    }
  }

  const mod = loadWasmModule(options);
  const Inner = mod.WasmCompiler;
  if (typeof Inner !== 'function') {
    throw new Error("Loaded ng-transform WASM module does not export 'WasmCompiler'");
  }

  const {WasmCompiler: WasmCompilerClass} = await import('./compiler_wasm.js');
  const requestJson = JSON.stringify(buildRequestPayload(options));

  if (hasHost && !hasFsMode) {
    const inner = new Inner(requestJson, undefined, true);
    try {
      return new WasmCompilerClass(inner, {host: options.host});
    } catch (err) {
      inner.free();
      throw err;
    }
  }

  let hostFs = options.hostFs;
  if (hostFs === undefined) {
    const {createNodeHostFs} = await import('../src/wasm_host_fs.js');
    hostFs = createNodeHostFs();
  }
  const inner = new Inner(requestJson, hostFs, hasAnyAsyncHost);
  try {
    return new WasmCompilerClass(inner, hasAnyAsyncHost ? {host: options.host} : undefined);
  } catch (err) {
    inner.free();
    throw err;
  }
}
