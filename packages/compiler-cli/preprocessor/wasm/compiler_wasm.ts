/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

import {
  normalizeLoadResult,
  normalizeResolveResult,
  normalizeResourceResolveResult,
  resolveResourcesViaResolveFallback,
  settleHostSubBatch,
  type AnalyzerHost,
  type HostItemError,
  type LoadRequest,
  type LoadResult,
  type ResolveRequest,
  type ResolveResult,
  type ResourceRequest,
  type ResourceResolveResult,
} from '../src/analyzer_wasm.js';
import type * as nga from '../src/types.js';

/** Where a component stylesheet passed to {@link CompilerHost.transformStyle} originated. */
export type StyleOrigin = 'component' | 'template' | 'external';

/** Backwards-compatible alias for {@link StyleOrigin}. */
export type InlineStyleOrigin = StyleOrigin;

/** Parameters for a single {@link CompilerHost.transformStyle} request. */
export interface StyleTransformRequest {
  /**
   * File owning the stylesheet: the component source file for `@Component({ styles })`,
   * `styleUrl(s)`, and inline templates; or the resolved external template file for `<style>` /
   * `<link rel="stylesheet">` inside `templateUrl`.
   */
  containingFile: string;
  /** Name of the `@Component` class owning this stylesheet. */
  className: string;
  /** Zero-based index within its origin list (`styleUrls`, `<link>`, `styles`, or `<style>`). */
  index: number;
  /** Whether the stylesheet came from `@Component({ styles })`, a template `<style>`, or an external stylesheet. */
  origin: StyleOrigin;
  /** Resolved stylesheet path for `origin: 'external'`; omitted for inline stylesheets. */
  resourcePath?: string;
  /** Raw extracted or loaded stylesheet text before host preprocessing and Angular `ShadowCss` scoping. */
  data: string;
}

/** Preprocessed CSS returned by {@link CompilerHost.transformStyle}. */
export interface StyleTransformResult {
  code: string;
}

/**
 * Asynchronous host boundary for driving the full Rust Angular compiler (`ng-analyze` +
 * `ng-transform` + `ng-shadow-css`) from external bundlers such as Vite plugins or Angular CLI.
 *
 * Extends {@link AnalyzerHost} with an optional {@link transformStyle} callback so the host can
 * preprocess inline (`@Component({ styles })`, `<style>`) and external (`styleUrl(s)`, `<link>`)
 * stylesheets (e.g. via Vite's `preprocessCSS`, Sass, PostCSS, Tailwind, or `@angular/build`'s
 * stylesheet bundler) before Angular applies `ShadowCss` encapsulation and finishes compilation.
 */
export interface CompilerHost extends AnalyzerHost {
  /**
   * Optional: batch-transforms component stylesheets. Index-aligned results:
   * - `{ code }` replaces the stylesheet with preprocessed CSS before `ShadowCss` runs.
   * - `null` leaves that stylesheet unchanged.
   * - `{ error }` reports a compilation diagnostic anchored at the component's styles/template.
   */
  transformStyle?(
    requests: readonly StyleTransformRequest[],
  ): Promise<ReadonlyArray<StyleTransformResult | HostItemError | null>>;
}

/**
 * Selective asynchronous host used alongside `tsconfigPath` / `hostFs`: any omitted method
 * (`resolve`, `resolveResource`, `load`) stays in Rust's `DefaultFsHost` (`oxc_resolver` +
 * `hostFs`) with zero JS round-trips, while provided callbacks (such as `transformStyle`) run
 * asynchronously in batched pump waves.
 */
export type PartialCompilerHost = Partial<CompilerHost>;

export interface WasmSpan {
  start: number;
  end: number;
}

export interface WasmTemplateTarget {
  typeCheckId: string;
  className: string;
  templateUrlResolvedPath?: string;
  templateUrlSpan?: WasmSpan;
  template?: string;
  hasInlineTemplateContentSpan: boolean;
  templateSpan?: WasmSpan;
}

export interface WasmStyleUrlInfo {
  resolvedPath: string;
  url: string;
}

export interface WasmClassResourceInfo {
  className: string;
  templateUrlResolvedPath?: string;
  styleUrls?: WasmStyleUrlInfo[];
}

export interface WasmCompiledFile {
  filePath: string;
  code: string;
  sourceMapJson?: string;
  tcbCode?: string;
  templateTargets?: WasmTemplateTarget[];
  classes?: WasmClassResourceInfo[];
}

export interface WasmProcessError {
  filePath: string;
  message: string;
}

export interface WasmEmitFilter {
  emitAll: boolean;
  emitted: string[];
  needsEmit: string[];
}

export interface WasmCompileResponse {
  optionDiagnostics: nga.NgDiagnostic[];
  diagnosticsMap: Record<string, nga.NgDiagnostic[]>;
  files: WasmCompiledFile[];
  processErrors?: WasmProcessError[];
  emitFilter?: WasmEmitFilter;
}

export interface WasmCompilerOptions {
  host?: PartialCompilerHost;
}

/** The wasm-bindgen `WasmCompiler` surface exported by `ng_transform_wasm.js`. */
export interface WasmCompilerInner {
  free(): void;
  pump(): string | undefined;
  compile(): number;
  emit_hmr_update_module?(filePath: string, className: string): number;
  emitHmrUpdateModule?(filePath: string, className: string): number;
  update_file_content?(updatesJson: string): string;
  updateFileContent?(updatesJson: string): string;
  invalidate_files?(updatesJson: string): string;
  invalidateFiles?(updatesJson: string): string;
  set_entry_points?(entryPointsJson: string): string;
  setEntryPoints?(entryPointsJson: string): string;
  clear_resolution_cache?(): string;
  clearResolutionCache?(): string;
  record_successful_emit?(emittedFilesJson: string): void;
  recordSuccessfulEmit?(emittedFilesJson: string): void;
  get_ts_file_for_template?(templateRef: string): string | undefined;
  getTsFileForTemplate?(templateRef: string): string | undefined;
  provide_host_results?(batchId: number, resultsJson: string): void;
  provideHostResults?(batchId: number, resultsJson: string): void;
  cancel?(): void;
}

type WasmCompilerEvent =
  | {
      id: number;
      event: 'compileResult';
      data?: WasmCompileResponse;
      error?: string;
    }
  | {
      id: number;
      event: 'hmrResult';
      data: string | null;
      error?: string;
    }
  | {
      id: number;
      event: 'hostRequests';
      resolve: ResolveRequest[];
      resolveResource?: ResourceRequest[];
      load: LoadRequest[];
      transformStyle?: StyleTransformRequest[];
    };

interface PendingRequest<T> {
  resolve: (value: T) => void;
  reject: (err: Error) => void;
}

function normalizeStyleTransformResult(
  slot: Record<string, unknown>,
): StyleTransformResult | string {
  const code = slot['code'];
  if (typeof code !== 'string') {
    return "'code' must be a string";
  }
  return {code};
}

/**
 * High-level JavaScript wrapper around the WebAssembly `ng-transform` compiler (`WasmCompiler`).
 *
 * Drives the Rust `LocalPool` via a microtask/timer pump loop and dispatches batched host
 * requests (`resolve`, `resolveResource`, `load`, `transformStyle`) to {@link CompilerHost}.
 */
export class WasmCompiler {
  private inner: WasmCompilerInner;
  private host: PartialCompilerHost | undefined;
  private compileRequests = new Map<number, PendingRequest<WasmCompileResponse>>();
  private hmrRequests = new Map<number, PendingRequest<string | null>>();
  private pendingHostBatches = 0;
  private microtaskScheduled = false;
  private pumpTimer: ReturnType<typeof setTimeout> | null = null;
  private closed = false;

  constructor(inner: WasmCompilerInner, options?: WasmCompilerOptions) {
    if (options?.host && !(inner.provideHostResults ?? inner.provide_host_results)) {
      throw new Error(
        "WasmCompiler: 'host' requires an engine build with host request support, " +
          "but this build does not export 'provideHostResults'",
      );
    }
    this.inner = inner;
    this.host = options?.host;
  }

  private hasActivePumpWork(): boolean {
    return this.compileRequests.size > 0 || this.hmrRequests.size > 0;
  }

  private clearPumpTimer(): void {
    if (this.pumpTimer !== null) {
      clearTimeout(this.pumpTimer);
      this.pumpTimer = null;
    }
  }

  private schedulePump(): void {
    if (this.closed || this.microtaskScheduled) {
      return;
    }
    this.clearPumpTimer();
    this.microtaskScheduled = true;
    queueMicrotask(this.pumpLoop);
  }

  private rejectAllPending(error: Error): void {
    for (const pending of this.compileRequests.values()) {
      pending.reject(error);
    }
    this.compileRequests.clear();
    for (const pending of this.hmrRequests.values()) {
      pending.reject(error);
    }
    this.hmrRequests.clear();
  }

  private async fulfilHostBatch(
    batchId: number,
    resolveReqs: readonly ResolveRequest[],
    resolveResourceReqs: readonly ResourceRequest[],
    loadReqs: readonly LoadRequest[],
    transformStyleReqs: readonly StyleTransformRequest[],
  ): Promise<void> {
    const host = this.host;
    let resolveResults: ReadonlyArray<ResolveResult | HostItemError | null>;
    let resolveResourceResults: ReadonlyArray<ResourceResolveResult | HostItemError | null>;
    let loadResults: ReadonlyArray<LoadResult | HostItemError | null>;
    let transformStyleResults: ReadonlyArray<StyleTransformResult | HostItemError | null>;

    if (!host) {
      const noHost = {error: 'No CompilerHost configured for hostRequests'};
      resolveResults = resolveReqs.map(() => noHost);
      resolveResourceResults = resolveResourceReqs.map(() => noHost);
      loadResults = loadReqs.map(() => noHost);
      transformStyleResults = transformStyleReqs.map(() => noHost);
    } else {
      const resolvePromise =
        resolveReqs.length === 0
          ? Promise.resolve<ReadonlyArray<ResolveResult | HostItemError | null>>([])
          : host.resolve
            ? settleHostSubBatch(
                resolveReqs,
                (reqs) => host.resolve!(reqs),
                'resolve',
                normalizeResolveResult,
              )
            : Promise.resolve(
                resolveReqs.map(() => ({error: 'CompilerHost does not implement resolve'})),
              );

      const resolveResourcePromise =
        resolveResourceReqs.length === 0
          ? Promise.resolve<ReadonlyArray<ResourceResolveResult | HostItemError | null>>([])
          : host.resolveResource
            ? settleHostSubBatch(
                resolveResourceReqs,
                (reqs) => host.resolveResource!(reqs),
                'resolveResource',
                normalizeResourceResolveResult,
              )
            : host.resolve
              ? resolveResourcesViaResolveFallback(host as AnalyzerHost, resolveResourceReqs)
              : Promise.resolve(
                  resolveResourceReqs.map(() => ({
                    error: 'CompilerHost does not implement resolveResource',
                  })),
                );

      const loadPromise =
        loadReqs.length === 0
          ? Promise.resolve<ReadonlyArray<LoadResult | HostItemError | null>>([])
          : host.load
            ? settleHostSubBatch(loadReqs, (reqs) => host.load!(reqs), 'load', normalizeLoadResult)
            : Promise.resolve(
                loadReqs.map(() => ({error: 'CompilerHost does not implement load'})),
              );

      const transformStylePromise =
        transformStyleReqs.length === 0
          ? Promise.resolve<ReadonlyArray<StyleTransformResult | HostItemError | null>>([])
          : host.transformStyle
            ? settleHostSubBatch(
                transformStyleReqs,
                (reqs) => host.transformStyle!(reqs),
                'transformStyle',
                normalizeStyleTransformResult,
              )
            : Promise.resolve(transformStyleReqs.map(() => null));

      [resolveResults, resolveResourceResults, loadResults, transformStyleResults] =
        await Promise.all([
          resolvePromise,
          resolveResourcePromise,
          loadPromise,
          transformStylePromise,
        ]);
    }

    this.pendingHostBatches--;
    if (this.closed) {
      return;
    }

    const payload: Record<string, unknown> = {
      resolve: resolveResults,
      load: loadResults,
    };
    if (resolveResourceResults.length > 0) {
      payload['resolveResource'] = resolveResourceResults;
    }
    if (transformStyleResults.length > 0) {
      payload['transformStyle'] = transformStyleResults;
    }

    try {
      this.invoke(
        this.inner.provideHostResults ?? this.inner.provide_host_results,
        'provideHostResults',
        batchId,
        JSON.stringify(payload),
      );
    } catch (err) {
      const wrapped = err instanceof Error ? err : new Error(String(err));
      this.rejectAllPending(wrapped);
      try {
        this.inner.cancel?.();
      } catch {
        // Best-effort cleanup after host batch failure.
      }
      return;
    }

    if (this.hasActivePumpWork()) {
      this.schedulePump();
    }
  }

  private dispatchEvent(event: WasmCompilerEvent): void {
    if (event.event === 'hostRequests') {
      this.pendingHostBatches++;
      void this.fulfilHostBatch(
        event.id,
        event.resolve ?? [],
        event.resolveResource ?? [],
        event.load ?? [],
        event.transformStyle ?? [],
      );
      return;
    }

    if (event.event === 'compileResult') {
      const pending = this.compileRequests.get(event.id);
      if (pending) {
        this.compileRequests.delete(event.id);
        if (event.error !== undefined) {
          pending.reject(new Error(event.error));
        } else if (event.data !== undefined) {
          pending.resolve(event.data);
        } else {
          pending.reject(new Error('WasmCompiler returned an empty compileResult'));
        }
      }
      return;
    }

    if (event.event === 'hmrResult') {
      const pending = this.hmrRequests.get(event.id);
      if (pending) {
        this.hmrRequests.delete(event.id);
        if (event.error !== undefined) {
          pending.reject(new Error(event.error));
        } else {
          pending.resolve(event.data ?? null);
        }
      }
    }
  }

  private pumpLoop = () => {
    this.microtaskScheduled = false;
    this.clearPumpTimer();
    if (this.closed || !this.hasActivePumpWork()) {
      return;
    }

    const start = Date.now();
    let idleCount = 0;
    let stalledOnHost = false;
    while (this.hasActivePumpWork() && Date.now() - start < 15) {
      const eventStr = this.inner.pump();
      if (!eventStr) {
        if (this.pendingHostBatches > 0) {
          stalledOnHost = true;
          break;
        }
        idleCount++;
        if (idleCount > 1000) {
          break;
        }
        continue;
      }
      idleCount = 0;
      try {
        const event = JSON.parse(eventStr) as WasmCompilerEvent;
        this.dispatchEvent(event);
      } catch (err) {
        const wrapped = err instanceof Error ? err : new Error(String(err));
        this.rejectAllPending(wrapped);
        return;
      }
    }

    if (this.hasActivePumpWork() && !stalledOnHost && !this.microtaskScheduled) {
      this.pumpTimer = setTimeout(this.pumpLoop, 0);
    }
  };

  private invoke<A extends unknown[], R>(
    fn: ((...args: A) => R) | undefined,
    name: string,
    ...args: A
  ): R {
    if (this.closed) {
      throw new Error('WasmCompiler is closed');
    }
    if (!fn) {
      throw new Error(`WasmCompilerInner does not support ${name}`);
    }
    try {
      return fn.apply(this.inner, args);
    } catch (e) {
      throw e instanceof Error ? e : new Error(String(e));
    }
  }

  /**
   * Runs a full (initial) or incremental (delta) compilation pass, suspending cleanly across
   * batched host requests (`resolve`, `resolveResource`, `load`, `transformStyle`).
   */
  compile(): Promise<WasmCompileResponse> {
    const id = this.invoke(this.inner.compile, 'compile');
    return new Promise<WasmCompileResponse>((resolve, reject) => {
      this.compileRequests.set(id, {resolve, reject});
      this.schedulePump();
    });
  }

  /**
   * Compiles the standalone Angular HMR update callback module for `className` in `filePath`,
   * routing any resource loads and inline style transforms through {@link CompilerHost}.
   */
  emitHmrUpdateModule(filePath: string, className: string): Promise<string | null> {
    const id = this.invoke(
      this.inner.emitHmrUpdateModule ?? this.inner.emit_hmr_update_module,
      'emitHmrUpdateModule',
      filePath,
      className,
    );
    return new Promise<string | null>((resolve, reject) => {
      this.hmrRequests.set(id, {resolve, reject});
      this.schedulePump();
    });
  }

  /** Pushes updated in-memory file contents and returns invalidated paths. */
  updateFileContent(updates: readonly nga.FileUpdate[]): string[] {
    if (this.hasActivePumpWork()) {
      this.rejectAllPending(new Error('Compiler operation cancelled by updateFileContent'));
    }
    const res = this.invoke(
      this.inner.updateFileContent ?? this.inner.update_file_content,
      'updateFileContent',
      JSON.stringify(updates),
    );
    return JSON.parse(res) as string[];
  }

  /** Notifies the compiler that files/resources were created, changed, or deleted. */
  invalidateFiles(updates: readonly nga.FileInvalidation[]): string[] {
    if (this.hasActivePumpWork()) {
      this.rejectAllPending(new Error('Compiler operation cancelled by invalidateFiles'));
    }
    const stringNames = ['Created', 'Deleted', 'Changed'];
    const mapped = updates.map((u) => ({
      filePath: u.filePath,
      updateType:
        typeof u.updateType === 'number'
          ? (stringNames[u.updateType] ?? u.updateType)
          : u.updateType,
      ...(u.idKind !== undefined ? {idKind: u.idKind} : {}),
    }));
    const res = this.invoke(
      this.inner.invalidateFiles ?? this.inner.invalidate_files,
      'invalidateFiles',
      JSON.stringify(mapped),
    );
    return JSON.parse(res) as string[];
  }

  /** Replaces the entry point set for the compilation graph and returns invalidated paths. */
  setEntryPoints(entryPoints: readonly nga.ModuleRef[]): string[] {
    if (this.hasActivePumpWork()) {
      this.rejectAllPending(new Error('Compiler operation cancelled by setEntryPoints'));
    }
    const res = this.invoke(
      this.inner.setEntryPoints ?? this.inner.set_entry_points,
      'setEntryPoints',
      JSON.stringify(entryPoints),
    );
    return JSON.parse(res) as string[];
  }

  /** Clears cached module and resource resolutions and returns invalidated paths. */
  clearResolutionCache(): string[] {
    if (this.hasActivePumpWork()) {
      this.rejectAllPending(new Error('Compiler operation cancelled by clearResolutionCache'));
    }
    const res = this.invoke(
      this.inner.clearResolutionCache ?? this.inner.clear_resolution_cache,
      'clearResolutionCache',
    );
    return JSON.parse(res) as string[];
  }

  /** Advances the incremental emit baseline after the bundler emits compiled files. */
  recordSuccessfulEmit(emittedFiles: readonly string[]): void {
    this.invoke(
      this.inner.recordSuccessfulEmit ?? this.inner.record_successful_emit,
      'recordSuccessfulEmit',
      JSON.stringify(emittedFiles),
    );
  }

  /**
   * Returns components referencing `templateRef` (external template or stylesheet), useful for
   * bundler watch & HMR invalidation.
   */
  getTsFileForTemplate(templateRef: nga.ModuleRef): nga.TemplateUsage[] | null {
    const arg = typeof templateRef === 'string' ? templateRef : JSON.stringify(templateRef);
    const res = this.invoke(
      this.inner.getTsFileForTemplate ?? this.inner.get_ts_file_for_template,
      'getTsFileForTemplate',
      arg,
    );
    return res ? (JSON.parse(res) as nga.TemplateUsage[]) : null;
  }

  /** Cancels any in-flight compilation or HMR request and drops pending host batches. */
  cancel(): void {
    if (this.closed) {
      return;
    }
    this.clearPumpTimer();
    this.rejectAllPending(new Error('WasmCompiler operation cancelled'));
    this.inner.cancel?.();
  }

  /** Frees the underlying WebAssembly instance and rejects any pending requests. */
  close(): void {
    if (this.closed) {
      return;
    }
    this.closed = true;
    this.clearPumpTimer();
    this.rejectAllPending(new Error('WasmCompiler closed'));
    try {
      this.inner.cancel?.();
    } catch {
      // Ignore cancel errors during teardown.
    }
    try {
      this.inner.free();
    } catch {
      // Ignore if already freed.
    }
  }
}
