/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

import {
  compileJitHostBindingsWasm,
  compileJitTemplateWasm,
  parseSelectorToR3Wasm,
} from './ng_jit_wasm_embedded';
import {newTrustedFunctionForJIT} from './trusted_types';
import {
  ChangeDetectionStrategy,
  CompilerFacade,
  CoreEnvironment,
  createJitTypeSourceSpan,
  ExportedCompilerFacade,
  FactoryTarget,
  InjectFlags,
  InputFlags,
  LegacyInputPartialMapping,
  OpaqueValue,
  ParseSourceSpan,
  QueryFlags,
  R3ComponentMetadataFacade,
  R3DeclareComponentFacade,
  R3DeclareDependencyMetadataFacade,
  R3DeclareDirectiveFacade,
  R3DeclareFactoryFacade,
  R3DeclareInjectableFacade,
  R3DeclareInjectorFacade,
  R3DeclareNgModuleFacade,
  R3DeclarePipeFacade,
  R3DeclareQueryMetadataFacade,
  R3DeclareServiceFacade,
  R3DependencyMetadataFacade,
  R3DirectiveMetadataFacade,
  R3FactoryDefMetadataFacade,
  R3HostDirectiveMetadataFacade,
  R3InjectableMetadataFacade,
  R3InjectorMetadataFacade,
  R3NgModuleMetadataFacade,
  R3PipeMetadataFacade,
  R3QueryMetadataFacade,
  R3ServiceMetadataFacade,
  RenderFlags,
  ResourceLoader,
  ViewEncapsulation,
} from './types';

/** Marker property identifying the WebAssembly-backed compiler facade. */
export const ɵWASM_COMPILER_FACADE_MARKER = 'ɵisWasmCompilerFacade';

/** Whether `facade` is the WebAssembly-backed compiler facade from `@angular/compiler/jit`. */
export function ɵisWasmCompilerFacade(facade: unknown): boolean {
  return (
    !!facade && (facade as Record<string, unknown>)[ɵWASM_COMPILER_FACADE_MARKER] === true
  );
}

// g3-only export const LEGACY_OPTIONAL_CHAINING_DEFAULT = true;
const LEGACY_OPTIONAL_CHAINING_DEFAULT = false; // 3p-only

const DEFAULT_COMPONENT_ELEMENT_NAME = 'ng-component';
const CORE_NAMESPACE = 'i0';

const V1_TO_18 = /^([1-9]|1[0-8])\./;
const V1_TO_21 = /^([1-9]|1[0-9]|2[0-1])\./;

function getJitStandaloneDefaultForVersion(version: string): boolean {
  return !V1_TO_18.test(version);
}

function getJitChangeDetectionDefaultForVersion(version: string): ChangeDetectionStrategy {
  return V1_TO_21.test(version) ? ChangeDetectionStrategy.Eager : ChangeDetectionStrategy.OnPush;
}

interface NormalizedDep {
  token: OpaqueValue | null;
  isAttribute: boolean;
  host: boolean;
  optional: boolean;
  self: boolean;
  skipSelf: boolean;
}

interface NormalizedInput {
  bindingPropertyName: string;
  classPropertyName: string;
  transformFunction: Function | null;
  isSignal: boolean;
}

interface NormalizedQuery {
  propertyName: string;
  first: boolean;
  predicate: OpaqueValue | string[];
  descendants: boolean;
  read: OpaqueValue | null;
  static: boolean;
  emitDistinctChangesOnly: boolean;
  isSignal: boolean;
}

interface NormalizedHostDirective {
  directive: OpaqueValue;
  inputs: string[] | null;
  outputs: string[] | null;
}

interface NormalizedHost {
  properties: [string, string][];
  listeners: [string, string][];
  attributes: {name: string; stringValue?: string; refVar?: string}[];
  classAttribute?: string;
  styleAttribute?: string;
  refNames: string[];
  refValues: unknown[];
  verify: boolean;
}

interface WasmTemplateResponse {
  error?: string;
  js?: string;
  decls?: number;
  vars?: number;
  styles?: string[];
  styleUrls?: string[];
  encapsulation?: number;
}

interface WasmHostBindingsResponse {
  error?: string;
  js?: string | null;
  hostVars: number;
}

interface WasmSelectorResponse {
  error?: string;
  selectors?: (string | number)[][];
}

function evalJitBody(
  body: string,
  angularCoreEnv: CoreEnvironment,
  sourceMapUrl: string,
  extraParamNames: string[] = [],
  extraParamValues: unknown[] = [],
): any {
  const sourceUrlSuffix = sourceMapUrl ? `\n//# sourceURL=${sourceMapUrl}` : '';
  const fn = newTrustedFunctionForJIT(
    CORE_NAMESPACE,
    ...extraParamNames,
    `'use strict';\n${body}${sourceUrlSuffix}`,
  );
  return fn(angularCoreEnv, ...extraParamValues);
}

function parseSelectorToR3(selector: string | null): (string | number)[][] {
  if (!selector) {
    return [];
  }
  const resp = JSON.parse(parseSelectorToR3Wasm(selector)) as WasmSelectorResponse;
  if (resp.error !== undefined) {
    throw new Error(resp.error);
  }
  return resp.selectors ?? [];
}

function normalizeFacadeDep(dep: R3DependencyMetadataFacade): NormalizedDep {
  const isAttribute = dep.attribute != null;
  return {
    token: isAttribute ? dep.attribute : dep.token,
    isAttribute,
    host: dep.host,
    optional: dep.optional,
    self: dep.self,
    skipSelf: dep.skipSelf,
  };
}

function normalizeDeclareDep(dep: R3DeclareDependencyMetadataFacade): NormalizedDep {
  return {
    token: dep.token,
    isAttribute: dep.attribute ?? false,
    host: dep.host ?? false,
    optional: dep.optional ?? false,
    self: dep.self ?? false,
    skipSelf: dep.skipSelf ?? false,
  };
}

function resolveDependencies(
  deps: NormalizedDep[],
  target: FactoryTarget,
  core: CoreEnvironment,
): unknown[] {
  const injectFn =
    target === FactoryTarget.Component ||
    target === FactoryTarget.Directive ||
    target === FactoryTarget.Pipe
      ? core['ɵɵdirectiveInject']
      : core['ɵɵinject'];

  return deps.map((dep, index) => {
    if (dep.token === null) {
      return core['ɵɵinvalidFactoryDep'](index);
    }
    if (dep.isAttribute) {
      return core['ɵɵinjectAttribute'](dep.token);
    }
    const flags =
      InjectFlags.Default |
      (dep.self ? InjectFlags.Self : 0) |
      (dep.skipSelf ? InjectFlags.SkipSelf : 0) |
      (dep.host ? InjectFlags.Host : 0) |
      (dep.optional ? InjectFlags.Optional : 0) |
      (target === FactoryTarget.Pipe ? InjectFlags.ForPipe : 0);

    return flags !== InjectFlags.Default || dep.optional
      ? injectFn(dep.token, flags)
      : injectFn(dep.token);
  });
}

function setFunctionName<T extends Function>(fn: T, name: string): T {
  try {
    Object.defineProperty(fn, 'name', {value: name, configurable: true});
  } catch {
    // Ignore if environment disallows redefining function names.
  }
  return fn;
}

function buildFactoryFunction(
  name: string,
  type: any,
  deps: NormalizedDep[] | 'invalid' | null,
  target: FactoryTarget,
  core: CoreEnvironment,
): Function {
  if (deps === 'invalid') {
    return setFunctionName(function () {
      return core['ɵɵinvalidFactory']();
    }, `${name}_Factory`);
  }
  if (deps === null) {
    let baseFactory: Function | undefined;
    return setFunctionName(function (t?: any) {
      return (baseFactory || (baseFactory = core['ɵɵgetInheritedFactory'](type)))(t || type);
    }, `${name}_Factory`);
  }
  return setFunctionName(function (t?: any) {
    const ctor = t || type;
    return new ctor(...resolveDependencies(deps, target, core));
  }, `${name}_Factory`);
}

function parseMappingString(value: string): [alias: string, fieldName: string] {
  const [fieldName, bindingPropertyName] = value.split(':', 2).map((str) => str.trim());
  return [bindingPropertyName ?? fieldName, fieldName];
}

function parseMappingStringArray(values: string[]): Record<string, string> {
  const results: Record<string, string> = {};
  for (const value of values) {
    const [alias, fieldName] = parseMappingString(value);
    results[fieldName] = alias;
  }
  return results;
}

function parseInputsArray(
  values: (string | {name: string; alias?: string; required?: boolean; transform?: Function})[],
): Record<string, NormalizedInput> {
  const results: Record<string, NormalizedInput> = {};
  for (const value of values) {
    if (typeof value === 'string') {
      const [bindingPropertyName, classPropertyName] = parseMappingString(value);
      results[classPropertyName] = {
        bindingPropertyName,
        classPropertyName,
        isSignal: false,
        transformFunction: null,
      };
    } else {
      results[value.name] = {
        bindingPropertyName: value.alias || value.name,
        classPropertyName: value.name,
        isSignal: false,
        transformFunction: value.transform != null ? value.transform : null,
      };
    }
  }
  return results;
}

function parseLegacyInputPartialOutput(value: LegacyInputPartialMapping): NormalizedInput {
  if (typeof value === 'string') {
    return {
      bindingPropertyName: value,
      classPropertyName: value,
      transformFunction: null,
      isSignal: false,
    };
  }
  return {
    bindingPropertyName: value[0],
    classPropertyName: value[1],
    transformFunction: value[2] ?? null,
    isSignal: false,
  };
}

function inputsPartialMetadataToNormalized(
  inputs: NonNullable<R3DeclareDirectiveFacade['inputs']>,
): Record<string, NormalizedInput> {
  const result: Record<string, NormalizedInput> = {};
  for (const minifiedClassName of Object.keys(inputs)) {
    const value = inputs[minifiedClassName];
    if (typeof value === 'string' || Array.isArray(value)) {
      result[minifiedClassName] = parseLegacyInputPartialOutput(value);
    } else {
      result[minifiedClassName] = {
        bindingPropertyName: value.publicName,
        classPropertyName: minifiedClassName,
        transformFunction: value.transformFunction,
        isSignal: value.isSignal,
      };
    }
  }
  return result;
}

function buildInputsDef(
  map: Record<string, NormalizedInput>,
): Record<string, string | unknown[]> | undefined {
  const keys = Object.getOwnPropertyNames(map);
  if (keys.length === 0) {
    return undefined;
  }
  const out: Record<string, string | unknown[]> = {};
  for (const key of keys) {
    const value = map[key];
    const declaredName = value.classPropertyName;
    const publicName = value.bindingPropertyName;
    const differentDeclaringName = publicName !== declaredName;
    const hasTransform = value.transformFunction !== null;
    let flags = InputFlags.None;
    if (value.isSignal) {
      flags |= InputFlags.SignalBased;
    }
    if (hasTransform) {
      flags |= InputFlags.HasDecoratorInputTransform;
    }

    if (differentDeclaringName || hasTransform || flags !== InputFlags.None) {
      const tuple: unknown[] = [flags, publicName];
      if (differentDeclaringName || hasTransform) {
        tuple.push(declaredName);
      }
      if (hasTransform) {
        tuple.push(value.transformFunction);
      }
      out[key] = tuple;
    } else {
      out[key] = publicName;
    }
  }
  return out;
}

function buildOutputsDef(map: Record<string, string>): Record<string, string> | undefined {
  const keys = Object.getOwnPropertyNames(map);
  if (keys.length === 0) {
    return undefined;
  }
  const out: Record<string, string> = {};
  for (const key of keys) {
    out[key] = map[key];
  }
  return out;
}

function getSafePropertyAccessString(object: string, name: string): string {
  // Matches upstream `getSafePropertyAccessString` for `@HostBinding` member access.
  if (/^[$_a-zA-Z][$_a-zA-Z0-9]*$/.test(name)) {
    return `${object}.${name}`;
  }
  return `${object}[${JSON.stringify(name)}]`;
}

function extractFacadeHost(
  propMetadata: {[key: string]: any[]},
  host?: {[key: string]: string},
): NormalizedHost {
  const propertiesMap: Record<string, string> = {};
  const listenersMap: Record<string, string> = {};
  const attributesMap: Record<string, string> = {};
  let classAttribute: string | undefined;
  let styleAttribute: string | undefined;

  if (host) {
    for (const key of Object.keys(host)) {
      const value = host[key];
      const eventMatch = key.match(/^\((.+)\)$/);
      const propMatch = key.match(/^\[(.+)\]$/);
      if (eventMatch) {
        listenersMap[eventMatch[1]] = value;
      } else if (propMatch) {
        propertiesMap[propMatch[1]] = value;
      } else if (key === 'class') {
        classAttribute = value;
      } else if (key === 'style') {
        styleAttribute = value;
      } else {
        attributesMap[key] = value;
      }
    }
  }

  for (const field in propMetadata) {
    if (!Object.hasOwn(propMetadata, field)) {
      continue;
    }
    for (const ann of propMetadata[field]) {
      if (ann?.ngMetadataName === 'HostBinding') {
        propertiesMap[ann.hostPropertyName || field] = getSafePropertyAccessString('this', field);
      } else if (ann?.ngMetadataName === 'HostListener') {
        listenersMap[ann.eventName || field] = `${field}(${(ann.args || []).join(',')})`;
      }
    }
  }

  return {
    properties: Object.entries(propertiesMap),
    listeners: Object.entries(listenersMap),
    attributes: Object.entries(attributesMap).map(([name, stringValue]) => ({name, stringValue})),
    classAttribute,
    styleAttribute,
    refNames: [],
    refValues: [],
    verify: true,
  };
}

function extractDeclareHost(host: R3DeclareDirectiveFacade['host'] = {}): NormalizedHost {
  const attributes: {name: string; stringValue?: string; refVar?: string}[] = [];
  const refNames: string[] = [];
  const refValues: unknown[] = [];

  for (const [name, value] of Object.entries(host.attributes ?? {})) {
    if (typeof value === 'string') {
      attributes.push({name, stringValue: value});
    } else {
      const refVar = `_hr${refNames.length}`;
      refNames.push(refVar);
      refValues.push(value);
      attributes.push({name, refVar});
    }
  }

  return {
    properties: Object.entries(host.properties ?? {}),
    listeners: Object.entries(host.listeners ?? {}),
    attributes,
    classAttribute: host.classAttribute,
    styleAttribute: host.styleAttribute,
    refNames,
    refValues,
    verify: false,
  };
}

function toQueryFlags(query: NormalizedQuery): number {
  return (
    (query.descendants ? QueryFlags.descendants : QueryFlags.none) |
    (query.static ? QueryFlags.isStatic : QueryFlags.none) |
    (query.emitDistinctChangesOnly ? QueryFlags.emitDistinctChangesOnly : QueryFlags.none)
  );
}

function normalizeQueryPredicate(predicate: OpaqueValue | string[]): string[] | OpaqueValue {
  if (Array.isArray(predicate)) {
    const selectors: string[] = [];
    for (const selector of predicate) {
      for (const token of selector.split(',')) {
        selectors.push(token.trim());
      }
    }
    return selectors;
  }
  return predicate;
}

function buildViewQueriesFunction(
  queries: NormalizedQuery[],
  name: string,
  core: CoreEnvironment,
): Function {
  const prepared = queries.map((q) => ({
    query: q,
    isStringPredicate: Array.isArray(q.predicate),
    predicate: normalizeQueryPredicate(q.predicate),
    flags: toQueryFlags(q),
  }));
  const signalQueries = prepared.filter((p) => p.query.isSignal);
  const decoratorQueries = prepared.filter((p) => !p.query.isSignal);

  return setFunctionName(function (rf: number, ctx: any) {
    if (rf & RenderFlags.Create) {
      for (const item of signalQueries) {
        const pred = item.isStringPredicate
          ? item.predicate
          : core['resolveForwardRef'](item.predicate);
        if (item.query.read !== null) {
          core['ɵɵviewQuerySignal'](ctx[item.query.propertyName], pred, item.flags, item.query.read);
        } else {
          core['ɵɵviewQuerySignal'](ctx[item.query.propertyName], pred, item.flags);
        }
      }
      for (const item of decoratorQueries) {
        const pred = item.isStringPredicate
          ? item.predicate
          : core['resolveForwardRef'](item.predicate);
        if (item.query.read !== null) {
          core['ɵɵviewQuery'](pred, item.flags, item.query.read);
        } else {
          core['ɵɵviewQuery'](pred, item.flags);
        }
      }
    }
    if (rf & RenderFlags.Update) {
      for (const item of prepared) {
        if (item.query.isSignal) {
          core['ɵɵqueryAdvance']();
        } else {
          const tmp = core['ɵɵloadQuery']();
          if (core['ɵɵqueryRefresh'](tmp)) {
            ctx[item.query.propertyName] = item.query.first ? tmp.first : tmp;
          }
        }
      }
    }
  }, `${name}_Query`);
}

function buildContentQueriesFunction(
  queries: NormalizedQuery[],
  name: string,
  core: CoreEnvironment,
): Function {
  const prepared = queries.map((q) => ({
    query: q,
    isStringPredicate: Array.isArray(q.predicate),
    predicate: normalizeQueryPredicate(q.predicate),
    flags: toQueryFlags(q),
  }));
  const signalQueries = prepared.filter((p) => p.query.isSignal);
  const decoratorQueries = prepared.filter((p) => !p.query.isSignal);

  return setFunctionName(function (rf: number, ctx: any, dirIndex: number) {
    if (rf & RenderFlags.Create) {
      for (const item of signalQueries) {
        const pred = item.isStringPredicate
          ? item.predicate
          : core['resolveForwardRef'](item.predicate);
        if (item.query.read !== null) {
          core['ɵɵcontentQuerySignal'](
            dirIndex,
            ctx[item.query.propertyName],
            pred,
            item.flags,
            item.query.read,
          );
        } else {
          core['ɵɵcontentQuerySignal'](dirIndex, ctx[item.query.propertyName], pred, item.flags);
        }
      }
      for (const item of decoratorQueries) {
        const pred = item.isStringPredicate
          ? item.predicate
          : core['resolveForwardRef'](item.predicate);
        if (item.query.read !== null) {
          core['ɵɵcontentQuery'](dirIndex, pred, item.flags, item.query.read);
        } else {
          core['ɵɵcontentQuery'](dirIndex, pred, item.flags);
        }
      }
    }
    if (rf & RenderFlags.Update) {
      for (const item of prepared) {
        if (item.query.isSignal) {
          core['ɵɵqueryAdvance']();
        } else {
          const tmp = core['ɵɵloadQuery']();
          if (core['ɵɵqueryRefresh'](tmp)) {
            ctx[item.query.propertyName] = item.query.first ? tmp.first : tmp;
          }
        }
      }
    }
  }, `${name}_ContentQueries`);
}

function normalizeFacadeHostDirectives(
  hostDirectives: (OpaqueValue | R3HostDirectiveMetadataFacade)[] | null,
): NormalizedHostDirective[] | null {
  if (!hostDirectives?.length) {
    return null;
  }
  return hostDirectives.map((hd) => {
    if (typeof hd === 'function') {
      return {directive: hd, inputs: null, outputs: null};
    }
    const obj = hd as R3HostDirectiveMetadataFacade;
    return {
      directive: obj.directive,
      inputs: obj.inputs ? mappingRecordToFlatArray(parseMappingStringArray(obj.inputs)) : null,
      outputs: obj.outputs ? mappingRecordToFlatArray(parseMappingStringArray(obj.outputs)) : null,
    };
  });
}

function mappingRecordToFlatArray(mapping: Record<string, string>): string[] | null {
  const flat: string[] = [];
  for (const publicName of Object.keys(mapping)) {
    flat.push(publicName, mapping[publicName]);
  }
  return flat.length > 0 ? flat : null;
}

function buildHostDirectivesArg(hostDirectives: NormalizedHostDirective[]): unknown[] {
  return hostDirectives.map((hd) => {
    if (!hd.inputs?.length && !hd.outputs?.length) {
      return hd.directive;
    }
    const entry: Record<string, unknown> = {directive: hd.directive};
    if (hd.inputs?.length) {
      entry['inputs'] = hd.inputs;
    }
    if (hd.outputs?.length) {
      entry['outputs'] = hd.outputs;
    }
    return entry;
  });
}

interface BaseDirectiveBuildInput {
  name: string;
  type: OpaqueValue;
  selector: string | null;
  inputs: Record<string, NormalizedInput>;
  outputs: Record<string, string>;
  queries: NormalizedQuery[];
  viewQueries: NormalizedQuery[];
  host: NormalizedHost;
  providers: OpaqueValue | null;
  viewProviders?: OpaqueValue | null;
  exportAs: string[] | null;
  usesInheritance: boolean;
  usesOnChanges: boolean;
  controlCreate: {passThroughInput: string | null} | null;
  isStandalone: boolean;
  hostDirectives: NormalizedHostDirective[] | null;
  externalStyles?: string[];
  legacyOptionalChaining: boolean;
}

function buildBaseDirectiveDef(
  input: BaseDirectiveBuildInput,
  angularCoreEnv: CoreEnvironment,
  sourceMapUrl: string,
): Record<string, unknown> {
  const def: Record<string, unknown> = {
    type: input.type,
  };

  const selectors = parseSelectorToR3(input.selector);
  if (selectors.length > 0) {
    def['selectors'] = selectors;
  }

  if (input.queries.length > 0) {
    def['contentQueries'] = buildContentQueriesFunction(input.queries, input.name, angularCoreEnv);
  }

  if (input.viewQueries.length > 0) {
    def['viewQuery'] = buildViewQueriesFunction(input.viewQueries, input.name, angularCoreEnv);
  }

  // Compile host bindings via Rust→WASM only when host metadata is non-empty.
  const hasHost =
    input.host.properties.length > 0 ||
    input.host.listeners.length > 0 ||
    input.host.attributes.length > 0 ||
    !!input.host.classAttribute ||
    !!input.host.styleAttribute;

  if (hasHost) {
    const hostReq = {
      componentName: input.name,
      selector: input.selector || '',
      sourceUrl: sourceMapUrl,
      legacyOptionalChaining: input.legacyOptionalChaining,
      verify: input.host.verify,
      properties: input.host.properties,
      listeners: input.host.listeners,
      attributes: input.host.attributes,
      classAttribute: input.host.classAttribute,
      styleAttribute: input.host.styleAttribute,
      coreNamespace: CORE_NAMESPACE,
    };
    const hostResp = JSON.parse(
      compileJitHostBindingsWasm(JSON.stringify(hostReq)),
    ) as WasmHostBindingsResponse;

    if (hostResp.error !== undefined) {
      throw new Error(hostResp.error);
    }

    if (hostResp.js) {
      const evaluated = evalJitBody(
        hostResp.js,
        angularCoreEnv,
        sourceMapUrl,
        input.host.refNames,
        input.host.refValues,
      ) as {hostAttrs?: unknown[]; hostBindings?: Function};
      if (evaluated.hostAttrs !== undefined) {
        def['hostAttrs'] = evaluated.hostAttrs;
      }
      if (evaluated.hostBindings !== undefined) {
        def['hostBindings'] = evaluated.hostBindings;
      }
    }
    if (hostResp.hostVars > 0) {
      def['hostVars'] = hostResp.hostVars;
    }
  }

  const inputsDef = buildInputsDef(input.inputs);
  if (inputsDef !== undefined) {
    def['inputs'] = inputsDef;
  }

  const outputsDef = buildOutputsDef(input.outputs);
  if (outputsDef !== undefined) {
    def['outputs'] = outputsDef;
  }

  if (input.exportAs !== null) {
    def['exportAs'] = input.exportAs;
  }

  if (input.isStandalone === false) {
    def['standalone'] = false;
  }

  const features: unknown[] = [];
  if (input.providers || input.viewProviders) {
    const args: unknown[] = [input.providers || []];
    if (input.viewProviders) {
      args.push(input.viewProviders);
    }
    features.push(angularCoreEnv['ɵɵProvidersFeature'](...args));
  }
  // HostDirectivesFeature must precede InheritDefinitionFeature.
  if (input.hostDirectives?.length) {
    features.push(
      angularCoreEnv['ɵɵHostDirectivesFeature'](buildHostDirectivesArg(input.hostDirectives)),
    );
  }
  if (input.usesInheritance) {
    features.push(angularCoreEnv['ɵɵInheritDefinitionFeature']);
  }
  if (input.usesOnChanges) {
    features.push(angularCoreEnv['ɵɵNgOnChangesFeature']);
  }
  if (input.controlCreate !== null) {
    features.push(angularCoreEnv['ɵɵControlFeature'](input.controlCreate.passThroughInput));
  }
  if (input.externalStyles?.length) {
    features.push(angularCoreEnv['ɵɵExternalStylesFeature'](input.externalStyles));
  }
  if (features.length > 0) {
    def['features'] = features;
  }

  return def;
}

function facadeInputsAndOutputs(facade: R3DirectiveMetadataFacade): {
  inputs: Record<string, NormalizedInput>;
  outputs: Record<string, string>;
} {
  const inputs: Record<string, NormalizedInput> = parseInputsArray(facade.inputs || []);
  const outputs: Record<string, string> = parseMappingStringArray(facade.outputs || []);
  const propMetadata = facade.propMetadata;
  for (const field in propMetadata) {
    if (!Object.hasOwn(propMetadata, field)) {
      continue;
    }
    for (const ann of propMetadata[field]) {
      if (ann?.ngMetadataName === 'Input') {
        inputs[field] = {
          bindingPropertyName: ann.alias || field,
          classPropertyName: field,
          isSignal: !!ann.isSignal,
          transformFunction: ann.transform != null ? ann.transform : null,
        };
      } else if (ann?.ngMetadataName === 'Output') {
        outputs[field] = ann.alias || field;
      }
    }
  }
  return {inputs, outputs};
}

function normalizeFacadeQuery(facade: R3QueryMetadataFacade): NormalizedQuery {
  return {
    propertyName: facade.propertyName,
    first: facade.first,
    predicate: facade.predicate,
    descendants: facade.descendants,
    emitDistinctChangesOnly: facade.emitDistinctChangesOnly,
    read: facade.read ?? null,
    static: facade.static,
    isSignal: !!facade.isSignal,
  };
}

function normalizeDeclareQuery(decl: R3DeclareQueryMetadataFacade): NormalizedQuery {
  return {
    propertyName: decl.propertyName,
    first: decl.first ?? false,
    predicate: decl.predicate,
    descendants: decl.descendants ?? false,
    read: decl.read ?? null,
    static: decl.static ?? false,
    emitDistinctChangesOnly: decl.emitDistinctChangesOnly ?? true,
    isSignal: !!decl.isSignal,
  };
}

/**
 * `CompilerFacade` implementation backed by the Rust Angular template compiler compiled to
 * WebAssembly (`ng-jit-wasm`), with zero dependency on the TypeScript `@angular/compiler`.
 */
export class WasmCompilerFacadeImpl implements CompilerFacade {
  readonly [ɵWASM_COMPILER_FACADE_MARKER] = true;
  FactoryTarget = FactoryTarget;
  ResourceLoader = ResourceLoader;

  compilePipe(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    facade: R3PipeMetadataFacade,
  ): any {
    const def: Record<string, unknown> = {
      name: facade.pipeName ?? facade.name,
      type: facade.type,
      pure: facade.pure,
    };
    if (facade.isStandalone === false) {
      def['standalone'] = false;
    }
    return angularCoreEnv['ɵɵdefinePipe'](def);
  }

  compilePipeDeclaration(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    declaration: R3DeclarePipeFacade,
  ): any {
    const isStandalone =
      declaration.isStandalone ?? getJitStandaloneDefaultForVersion(declaration.version);
    const def: Record<string, unknown> = {
      name: declaration.name ?? declaration.type.name,
      type: declaration.type,
      pure: declaration.pure ?? true,
    };
    if (isStandalone === false) {
      def['standalone'] = false;
    }
    return angularCoreEnv['ɵɵdefinePipe'](def);
  }

  compileInjectable(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    facade: R3InjectableMetadataFacade,
  ): any {
    return this.compileInjectableInternal(
      angularCoreEnv,
      facade.name,
      facade.type,
      facade,
      facade.deps?.map(normalizeFacadeDep),
    );
  }

  compileInjectableDeclaration(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    declaration: R3DeclareInjectableFacade,
  ): any {
    return this.compileInjectableInternal(
      angularCoreEnv,
      declaration.type.name,
      declaration.type,
      declaration,
      declaration.deps?.map(normalizeDeclareDep),
    );
  }

  private compileInjectableInternal(
    core: CoreEnvironment,
    name: string,
    type: any,
    facade: {
      providedIn?: OpaqueValue;
      useClass?: OpaqueValue;
      useFactory?: OpaqueValue;
      useExisting?: OpaqueValue;
      useValue?: OpaqueValue;
    },
    deps: NormalizedDep[] | undefined,
  ): any {
    let factory: Function;

    if (Object.hasOwn(facade, 'useClass')) {
      const useClass = facade.useClass as any;
      if (deps !== undefined) {
        factory = setFunctionName(function (t?: any) {
          return t ? new t() : new useClass(...resolveDependencies(deps, FactoryTarget.Injectable, core));
        }, `${name}_Factory`);
      } else if (useClass === type) {
        factory = setFunctionName(function (t?: any) {
          return new (t || type)();
        }, `${name}_Factory`);
      } else {
        factory = (t?: any) => core['resolveForwardRef'](useClass).ɵfac(t);
      }
    } else if (Object.hasOwn(facade, 'useFactory')) {
      const useFactory = facade.useFactory as Function;
      if (deps !== undefined) {
        factory = setFunctionName(function (t?: any) {
          return t ? new t() : useFactory(...resolveDependencies(deps, FactoryTarget.Injectable, core));
        }, `${name}_Factory`);
      } else {
        factory = () => useFactory();
      }
    } else if (Object.hasOwn(facade, 'useValue')) {
      const useValue = facade.useValue;
      factory = setFunctionName(function (t?: any) {
        return t ? new t() : useValue;
      }, `${name}_Factory`);
    } else if (Object.hasOwn(facade, 'useExisting')) {
      const useExisting = facade.useExisting;
      factory = setFunctionName(function (t?: any) {
        return t ? new t() : core['ɵɵinject'](useExisting);
      }, `${name}_Factory`);
    } else {
      factory = type.ɵfac;
    }

    const def: Record<string, unknown> = {
      token: type,
      factory,
    };
    if (facade.providedIn !== null && facade.providedIn !== undefined) {
      def['providedIn'] = facade.providedIn;
    }
    return core['ɵɵdefineInjectable'](def);
  }

  compileService(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    facade: R3ServiceMetadataFacade,
  ): any {
    return this.compileServiceInternal(angularCoreEnv, facade.type, facade);
  }

  compileServiceDeclaration(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    declaration: R3DeclareServiceFacade,
  ): any {
    return this.compileServiceInternal(angularCoreEnv, declaration.type, declaration);
  }

  private compileServiceInternal(
    core: CoreEnvironment,
    type: any,
    facade: {autoProvided?: boolean; factory?: OpaqueValue},
  ): any {
    const hasFactory = Object.hasOwn(facade, 'factory') && facade.factory !== undefined;
    const factory = hasFactory ? () => (facade.factory as Function)() : type.ɵfac;
    const def: Record<string, unknown> = {
      token: type,
      factory,
    };
    if (facade.autoProvided === false) {
      def['autoProvided'] = false;
    }
    return core['ɵɵdefineService'](def);
  }

  compileInjector(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    facade: R3InjectorMetadataFacade,
  ): any {
    const def: Record<string, unknown> = {};
    if (facade.providers && facade.providers.length > 0) {
      def['providers'] = facade.providers;
    }
    if (facade.imports.length > 0) {
      def['imports'] = facade.imports;
    }
    return angularCoreEnv['ɵɵdefineInjector'](def);
  }

  compileInjectorDeclaration(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    declaration: R3DeclareInjectorFacade,
  ): any {
    const def: Record<string, unknown> = {};
    if (declaration.providers !== undefined && declaration.providers.length > 0) {
      def['providers'] = declaration.providers;
    }
    if (declaration.imports !== undefined && declaration.imports.length > 0) {
      def['imports'] = declaration.imports;
    }
    return angularCoreEnv['ɵɵdefineInjector'](def);
  }

  compileNgModule(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    facade: R3NgModuleMetadataFacade,
  ): any {
    const def: Record<string, unknown> = {type: facade.type};
    if (facade.bootstrap.length > 0) {
      def['bootstrap'] = facade.bootstrap;
    }
    if (facade.declarations.length > 0) {
      def['declarations'] = facade.declarations;
    }
    if (facade.imports.length > 0) {
      def['imports'] = facade.imports;
    }
    if (facade.exports.length > 0) {
      def['exports'] = facade.exports;
    }
    if (facade.schemas && facade.schemas.length > 0) {
      def['schemas'] = facade.schemas;
    }
    if (facade.id) {
      def['id'] = facade.id;
    }
    return angularCoreEnv['ɵɵdefineNgModule'](def);
  }

  compileNgModuleDeclaration(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    declaration: R3DeclareNgModuleFacade,
  ): any {
    const def: Record<string, unknown> = {type: declaration.type};
    if (declaration.bootstrap !== undefined) {
      def['bootstrap'] = declaration.bootstrap;
    }
    if (declaration.declarations !== undefined) {
      def['declarations'] = declaration.declarations;
    }
    if (declaration.imports !== undefined) {
      def['imports'] = declaration.imports;
    }
    if (declaration.exports !== undefined) {
      def['exports'] = declaration.exports;
    }
    if (declaration.schemas !== undefined) {
      def['schemas'] = declaration.schemas;
    }
    if (declaration.id !== undefined) {
      def['id'] = declaration.id;
    }
    return angularCoreEnv['ɵɵdefineNgModule'](def);
  }

  compileDirective(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    facade: R3DirectiveMetadataFacade,
  ): any {
    const {inputs, outputs} = facadeInputsAndOutputs(facade);
    const def = buildBaseDirectiveDef(
      {
        name: facade.name,
        type: facade.type,
        selector: facade.selector,
        inputs,
        outputs,
        queries: facade.queries.map(normalizeFacadeQuery),
        viewQueries: facade.viewQueries.map(normalizeFacadeQuery),
        host: extractFacadeHost(facade.propMetadata, facade.host),
        providers: facade.providers,
        exportAs: facade.exportAs,
        usesInheritance: facade.usesInheritance,
        usesOnChanges: facade.lifecycle.usesOnChanges,
        controlCreate: facade.controlCreate,
        isStandalone: facade.isStandalone,
        hostDirectives: normalizeFacadeHostDirectives(facade.hostDirectives),
        legacyOptionalChaining: facade.legacyOptionalChaining ?? LEGACY_OPTIONAL_CHAINING_DEFAULT,
      },
      angularCoreEnv,
      sourceMapUrl,
    );
    return angularCoreEnv['ɵɵdefineDirective'](def);
  }

  compileDirectiveDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareDirectiveFacade,
  ): any {
    const def = buildBaseDirectiveDef(
      {
        name: declaration.type.name,
        type: declaration.type,
        selector: declaration.selector ?? null,
        inputs: declaration.inputs ? inputsPartialMetadataToNormalized(declaration.inputs) : {},
        outputs: declaration.outputs ?? {},
        queries: (declaration.queries ?? []).map(normalizeDeclareQuery),
        viewQueries: (declaration.viewQueries ?? []).map(normalizeDeclareQuery),
        host: extractDeclareHost(declaration.host),
        providers: declaration.providers !== undefined ? declaration.providers : null,
        exportAs: declaration.exportAs ?? null,
        usesInheritance: declaration.usesInheritance ?? false,
        usesOnChanges: declaration.usesOnChanges ?? false,
        controlCreate: declaration.controlCreate ?? null,
        isStandalone:
          declaration.isStandalone ?? getJitStandaloneDefaultForVersion(declaration.version),
        hostDirectives: declaration.hostDirectives?.length
          ? declaration.hostDirectives.map((hd) => ({
              directive: hd.directive,
              inputs: hd.inputs ?? null,
              outputs: hd.outputs ?? null,
            }))
          : null,
        legacyOptionalChaining:
          declaration.legacyOptionalChaining ?? LEGACY_OPTIONAL_CHAINING_DEFAULT,
      },
      angularCoreEnv,
      sourceMapUrl,
    );
    return angularCoreEnv['ɵɵdefineDirective'](def);
  }

  compileComponent(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    facade: R3ComponentMetadataFacade,
  ): any {
    const jitSourceMapUrl = `ng:///${facade.name}.js`;
    const {inputs, outputs} = facadeInputsAndOutputs(facade);
    const selector = facade.selector || DEFAULT_COMPONENT_ELEMENT_NAME;

    const def = buildBaseDirectiveDef(
      {
        name: facade.name,
        type: facade.type,
        selector,
        inputs,
        outputs,
        queries: facade.queries.map(normalizeFacadeQuery),
        viewQueries: facade.viewQueries.map(normalizeFacadeQuery),
        host: extractFacadeHost(facade.propMetadata, facade.host),
        providers: facade.providers,
        viewProviders: facade.viewProviders,
        exportAs: facade.exportAs,
        usesInheritance: facade.usesInheritance,
        usesOnChanges: facade.lifecycle.usesOnChanges,
        controlCreate: facade.controlCreate,
        isStandalone: facade.isStandalone,
        hostDirectives: normalizeFacadeHostDirectives(facade.hostDirectives),
        externalStyles: facade.externalStyles,
        legacyOptionalChaining: facade.legacyOptionalChaining ?? LEGACY_OPTIONAL_CHAINING_DEFAULT,
      },
      angularCoreEnv,
      jitSourceMapUrl,
    );

    const templateReq = {
      componentName: facade.name,
      template: facade.template,
      sourceMapUrl,
      preserveWhitespaces: facade.preserveWhitespaces,
      legacyOptionalChaining: facade.legacyOptionalChaining ?? LEGACY_OPTIONAL_CHAINING_DEFAULT,
      hasDirectiveDependencies: !facade.isStandalone || facade.hasDirectiveDependencies,
      styles: facade.styles,
      includeTemplateStyles: true,
      hasExternalStyles: !!facade.externalStyles?.length,
      encapsulation: facade.encapsulation ?? ViewEncapsulation.Emulated,
      deferBlockRefNames: [] as (string | null)[],
      i18nUseExternalIds: true,
      coreNamespace: CORE_NAMESPACE,
    };

    const tmplResp = JSON.parse(
      compileJitTemplateWasm(JSON.stringify(templateReq)),
    ) as WasmTemplateResponse;
    if (tmplResp.error !== undefined) {
      throw new Error(tmplResp.error);
    }

    const evaluated = evalJitBody(tmplResp.js!, angularCoreEnv, jitSourceMapUrl) as {
      template: Function;
      consts?: unknown;
      ngContentSelectors?: unknown;
    };

    if (evaluated.ngContentSelectors !== undefined) {
      def['ngContentSelectors'] = evaluated.ngContentSelectors;
    }
    def['decls'] = tmplResp.decls;
    def['vars'] = tmplResp.vars;
    if (evaluated.consts !== undefined) {
      def['consts'] = evaluated.consts;
    }
    def['template'] = evaluated.template;

    if (facade.declarations.length > 0) {
      def['dependencies'] = facade.declarations.map((d) => d.type);
    }
    if (tmplResp.styles && tmplResp.styles.length > 0) {
      def['styles'] = tmplResp.styles;
    }
    if (
      tmplResp.encapsulation !== undefined &&
      tmplResp.encapsulation !== ViewEncapsulation.Emulated
    ) {
      def['encapsulation'] = tmplResp.encapsulation;
    }
    if (facade.animations != null) {
      def['data'] = {animation: facade.animations};
    }
    if (
      facade.changeDetection != null &&
      facade.changeDetection !== ChangeDetectionStrategy.OnPush
    ) {
      def['changeDetection'] = facade.changeDetection;
    }

    return angularCoreEnv['ɵɵdefineComponent'](def);
  }

  compileComponentDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareComponentFacade,
  ): any {
    const isStandalone =
      declaration.isStandalone ?? getJitStandaloneDefaultForVersion(declaration.version);
    const defaultCdStrategy = getJitChangeDetectionDefaultForVersion(declaration.version);
    const changeDetection = declaration.changeDetection ?? defaultCdStrategy;

    const declarationTypes: OpaqueValue[] = [];
    let hasDirectiveDependencies = false;

    if (declaration.dependencies) {
      for (const dep of declaration.dependencies) {
        declarationTypes.push(dep.type);
        if (dep.kind === 'directive' || dep.kind === 'component' || dep.kind === 'ngmodule') {
          hasDirectiveDependencies = true;
        }
      }
    } else if (declaration.components || declaration.directives || declaration.pipes) {
      if (declaration.components) {
        for (const c of declaration.components) {
          declarationTypes.push(c.type);
          hasDirectiveDependencies = true;
        }
      }
      if (declaration.directives) {
        for (const d of declaration.directives) {
          declarationTypes.push(d.type);
          hasDirectiveDependencies = true;
        }
      }
      if (declaration.pipes) {
        for (const pipeName of Object.keys(declaration.pipes)) {
          declarationTypes.push(declaration.pipes[pipeName]);
        }
      }
    }

    const def = buildBaseDirectiveDef(
      {
        name: declaration.type.name,
        type: declaration.type,
        selector: declaration.selector ?? null,
        inputs: declaration.inputs ? inputsPartialMetadataToNormalized(declaration.inputs) : {},
        outputs: declaration.outputs ?? {},
        queries: (declaration.queries ?? []).map(normalizeDeclareQuery),
        viewQueries: (declaration.viewQueries ?? []).map(normalizeDeclareQuery),
        host: extractDeclareHost(declaration.host),
        providers: declaration.providers !== undefined ? declaration.providers : null,
        viewProviders: declaration.viewProviders !== undefined ? declaration.viewProviders : null,
        exportAs: declaration.exportAs ?? null,
        usesInheritance: declaration.usesInheritance ?? false,
        usesOnChanges: declaration.usesOnChanges ?? false,
        controlCreate: declaration.controlCreate ?? null,
        isStandalone,
        hostDirectives: declaration.hostDirectives?.length
          ? declaration.hostDirectives.map((hd) => ({
              directive: hd.directive,
              inputs: hd.inputs ?? null,
              outputs: hd.outputs ?? null,
            }))
          : null,
        externalStyles: declaration.externalStyles,
        legacyOptionalChaining:
          declaration.legacyOptionalChaining ?? LEGACY_OPTIONAL_CHAINING_DEFAULT,
      },
      angularCoreEnv,
      sourceMapUrl,
    );

    const deferBlockRefNames: (string | null)[] = [];
    const deferParamNames: string[] = [];
    const deferParamValues: unknown[] = [];
    if (declaration.deferBlockDependencies) {
      for (const depFn of declaration.deferBlockDependencies) {
        if (depFn) {
          const refName = `_defer${deferParamNames.length}`;
          deferBlockRefNames.push(refName);
          deferParamNames.push(refName);
          deferParamValues.push(depFn);
        } else {
          deferBlockRefNames.push(null);
        }
      }
    }

    const templateReq = {
      componentName: declaration.type.name,
      template: declaration.template,
      sourceMapUrl,
      preserveWhitespaces: declaration.preserveWhitespaces ?? false,
      legacyOptionalChaining:
        declaration.legacyOptionalChaining ?? LEGACY_OPTIONAL_CHAINING_DEFAULT,
      hasDirectiveDependencies: !isStandalone || hasDirectiveDependencies,
      styles: declaration.styles ?? [],
      includeTemplateStyles: false,
      hasExternalStyles: !!declaration.externalStyles?.length,
      encapsulation: declaration.encapsulation ?? ViewEncapsulation.Emulated,
      deferBlockRefNames,
      i18nUseExternalIds: true,
      coreNamespace: CORE_NAMESPACE,
    };

    const tmplResp = JSON.parse(
      compileJitTemplateWasm(JSON.stringify(templateReq)),
    ) as WasmTemplateResponse;
    if (tmplResp.error !== undefined) {
      throw new Error(tmplResp.error);
    }

    const evaluated = evalJitBody(
      tmplResp.js!,
      angularCoreEnv,
      sourceMapUrl,
      deferParamNames,
      deferParamValues,
    ) as {
      template: Function;
      consts?: unknown;
      ngContentSelectors?: unknown;
    };

    if (evaluated.ngContentSelectors !== undefined) {
      def['ngContentSelectors'] = evaluated.ngContentSelectors;
    }
    def['decls'] = tmplResp.decls;
    def['vars'] = tmplResp.vars;
    if (evaluated.consts !== undefined) {
      def['consts'] = evaluated.consts;
    }
    def['template'] = evaluated.template;

    if (declarationTypes.length > 0) {
      def['dependencies'] = () =>
        declarationTypes.map((t) => angularCoreEnv['resolveForwardRef'](t));
    }
    if (tmplResp.styles && tmplResp.styles.length > 0) {
      def['styles'] = tmplResp.styles;
    }
    if (
      tmplResp.encapsulation !== undefined &&
      tmplResp.encapsulation !== ViewEncapsulation.Emulated
    ) {
      def['encapsulation'] = tmplResp.encapsulation;
    }
    if (declaration.animations !== undefined) {
      def['data'] = {animation: declaration.animations};
    }
    if (changeDetection !== ChangeDetectionStrategy.OnPush) {
      def['changeDetection'] = changeDetection;
    }

    return angularCoreEnv['ɵɵdefineComponent'](def);
  }

  compileFactory(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    meta: R3FactoryDefMetadataFacade,
  ): any {
    const deps = meta.deps == null ? null : meta.deps.map(normalizeFacadeDep);
    return buildFactoryFunction(meta.name, meta.type, deps, meta.target, angularCoreEnv);
  }

  compileFactoryDeclaration(
    angularCoreEnv: CoreEnvironment,
    _sourceMapUrl: string,
    meta: R3DeclareFactoryFacade,
  ): any {
    const deps = Array.isArray(meta.deps) ? meta.deps.map(normalizeDeclareDep) : meta.deps;
    return buildFactoryFunction(meta.type.name, meta.type, deps, meta.target, angularCoreEnv);
  }

  createParseSourceSpan(kind: string, typeName: string, sourceUrl: string): ParseSourceSpan {
    return createJitTypeSourceSpan(kind, typeName, sourceUrl);
  }
}

/**
 * Publishes the WebAssembly-backed `CompilerFacade` onto `global.ng.ɵcompilerFacade`.
 */
export function publishFacade(global: any): void {
  const ng: ExportedCompilerFacade = global.ng || (global.ng = {});
  ng.ɵcompilerFacade = new WasmCompilerFacadeImpl();
}
