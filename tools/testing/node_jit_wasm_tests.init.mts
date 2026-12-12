/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

import 'reflect-metadata';
import 'zone.js';
import './zone_base_setup.mjs';

(global as any).isNode = true;
(global as any).isBrowser = false;

// Deliberately import ONLY `@angular/compiler/jit` (NOT `@angular/compiler`) so tests run
// against the Rust→WASM JIT compiler with zero dependency on the TypeScript compiler.
import {ensureNgJitWasm} from '@angular/compiler/jit';

// Warm up WASM compilation once during test harness init so wall-clock timer tests (e.g. @defer
// `minimum`/`after` timelines) don't pay one-time WASM instantiation cost mid-spec.
ensureNgJitWasm();

import {NgModule, provideZonelessChangeDetection} from '@angular/core';
import {TestBed} from '@angular/core/testing';
import {ɵDominoAdapter as DominoAdapter} from '@angular/platform-server';
import {platformServerTesting, ServerTestingModule} from '@angular/platform-server/testing';
import domino from '../../packages/platform-server/third_party/domino/bundled-domino';

@NgModule({
  providers: [provideZonelessChangeDetection()],
})
export class TestModule {}

TestBed.initTestEnvironment([ServerTestingModule, TestModule], platformServerTesting());
DominoAdapter.makeCurrent();
(global as any).document =
  (DominoAdapter as any).defaultDoc ||
  ((DominoAdapter as any).defaultDoc = domino.createDocument());
