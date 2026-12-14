/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

/**
 * @module
 * @description
 * Entry point for `@angular/compiler/jit`.
 *
 * Synchronously publishes a `CompilerFacade` onto `globalThis.ng.ɵcompilerFacade` backed by
 * the Rust Angular template compiler compiled to WebAssembly (`ng-jit-wasm`), without pulling
 * in the TypeScript template compiler from `@angular/compiler`.
 */

import {publishFacade} from './src/jit_facade';

publishFacade(globalThis);

export {ensureNgJitWasm} from './src/ng_jit_wasm_embedded';
export {
  publishFacade,
  WasmCompilerFacadeImpl,
  ɵisWasmCompilerFacade,
  ɵWASM_COMPILER_FACADE_MARKER,
} from './src/jit_facade';
export {FactoryTarget, ResourceLoader} from './src/types';
export type {CompilerFacade, CoreEnvironment, ParseSourceSpan} from './src/types';
