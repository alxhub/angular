/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

/**
 * Self-contained facade interfaces, enums, and minimal support types for `@angular/compiler/jit`.
 *
 * Kept independent of `//packages/compiler` so importing `@angular/compiler/jit` never pulls in
 * the TypeScript template compiler.
 */

export interface ExportedCompilerFacade {
  ɵcompilerFacade: CompilerFacade;
}

export interface CoreEnvironment {
  [name: string]: Function;
}

export type OpaqueValue = unknown;

export enum FactoryTarget {
  Directive = 0,
  Component = 1,
  Injectable = 2,
  Pipe = 3,
  NgModule = 4,
}

export const enum ViewEncapsulation {
  Emulated = 0,
  None = 2,
  ShadowDom = 3,
  ExperimentalIsolatedShadowDom = 4,
}

export const enum ChangeDetectionStrategy {
  OnPush = 0,
  Default = 1,
  Eager = 1,
}

export const enum InputFlags {
  None = 0,
  SignalBased = 1 << 0,
  HasDecoratorInputTransform = 1 << 1,
}

export const enum InjectFlags {
  Default = 0,
  Host = 1 << 0,
  Self = 1 << 1,
  SkipSelf = 1 << 2,
  Optional = 1 << 3,
  ForPipe = 1 << 4,
}

export const enum RenderFlags {
  Create = 0b01,
  Update = 0b10,
}

export const enum QueryFlags {
  none = 0b0000,
  descendants = 0b0001,
  isStatic = 0b0010,
  emitDistinctChangesOnly = 0b0100,
}

export class ResourceLoader {
  get(_url: string): Promise<string> | string {
    return '';
  }
}

export class ParseSourceFile {
  constructor(
    public content: string,
    public url: string,
  ) {}
}

export class ParseLocation {
  constructor(
    public file: ParseSourceFile,
    public offset: number,
    public line: number,
    public col: number,
  ) {}

  toString(): string {
    return this.offset != null ? `${this.file.url}@${this.line}:${this.col}` : this.file.url;
  }
}

export class ParseSourceSpan {
  public fullStart: ParseLocation;
  constructor(
    public start: ParseLocation,
    public end: ParseLocation,
    fullStart?: ParseLocation,
    public details: string | null = null,
  ) {
    this.fullStart = fullStart || start;
  }

  toString(): string {
    return this.start.file.content.substring(this.start.offset, this.end.offset);
  }
}

export function createJitTypeSourceSpan(
  kind: string,
  typeName: string,
  sourceUrl: string,
): ParseSourceSpan {
  const sourceFileName = `in ${kind} ${typeName} in ${sourceUrl}`;
  const sourceFile = new ParseSourceFile('', sourceFileName);
  return new ParseSourceSpan(
    new ParseLocation(sourceFile, -1, -1, -1),
    new ParseLocation(sourceFile, -1, -1, -1),
  );
}

export interface R3DependencyMetadataFacade {
  token: OpaqueValue;
  attribute: string | null;
  host: boolean;
  optional: boolean;
  self: boolean;
  skipSelf: boolean;
}

export interface R3PipeMetadataFacade {
  name: string;
  type: OpaqueValue;
  pipeName: string | null;
  pure: boolean;
  isStandalone: boolean;
}

export interface R3InjectableMetadataFacade {
  name: string;
  type: OpaqueValue;
  typeArgumentCount: number;
  providedIn?: OpaqueValue;
  useClass?: OpaqueValue;
  useFactory?: OpaqueValue;
  useExisting?: OpaqueValue;
  useValue?: OpaqueValue;
  deps?: R3DependencyMetadataFacade[];
}

export interface R3ServiceMetadataFacade {
  name: string;
  type: OpaqueValue;
  typeArgumentCount: number;
  autoProvided?: boolean;
  factory?: OpaqueValue;
}

export interface R3NgModuleMetadataFacade {
  type: OpaqueValue;
  bootstrap: Function[];
  declarations: Function[];
  imports: Function[];
  exports: Function[];
  schemas: {name: string}[] | null;
  id: string | null;
}

export interface R3InjectorMetadataFacade {
  name: string;
  type: OpaqueValue;
  providers: OpaqueValue[];
  imports: OpaqueValue[];
}

export interface R3QueryMetadataFacade {
  propertyName: string;
  first: boolean;
  predicate: OpaqueValue | string[];
  descendants: boolean;
  emitDistinctChangesOnly: boolean;
  read: OpaqueValue | null;
  static: boolean;
  isSignal: boolean;
}

export interface R3HostDirectiveMetadataFacade {
  directive: OpaqueValue;
  inputs?: string[];
  outputs?: string[];
}

export interface R3DirectiveMetadataFacade {
  name: string;
  type: OpaqueValue;
  typeSourceSpan: ParseSourceSpan;
  selector: string | null;
  queries: R3QueryMetadataFacade[];
  host: {[key: string]: string};
  propMetadata: {[key: string]: any[]};
  lifecycle: {usesOnChanges: boolean};
  inputs: (string | {name: string; alias?: string; required?: boolean; transform?: Function})[];
  outputs: string[];
  usesInheritance: boolean;
  controlCreate: {passThroughInput: string | null} | null;
  exportAs: string[] | null;
  providers: OpaqueValue[] | null;
  viewQueries: R3QueryMetadataFacade[];
  isStandalone: boolean;
  hostDirectives: (OpaqueValue | R3HostDirectiveMetadataFacade)[] | null;
  legacyOptionalChaining?: boolean;
}

export interface R3TemplateDependencyFacade {
  kind: number;
  type: OpaqueValue;
}

export interface R3ComponentMetadataFacade extends R3DirectiveMetadataFacade {
  template: string;
  preserveWhitespaces: boolean;
  animations: OpaqueValue[] | undefined;
  declarations: R3TemplateDependencyFacade[];
  styles: string[];
  encapsulation: ViewEncapsulation;
  viewProviders: OpaqueValue[] | null;
  changeDetection?: ChangeDetectionStrategy;
  hasDirectiveDependencies: boolean;
  externalStyles?: string[];
}

export interface R3FactoryDefMetadataFacade {
  name: string;
  type: OpaqueValue;
  typeArgumentCount: number;
  deps: R3DependencyMetadataFacade[] | null;
  target: FactoryTarget;
}

export interface R3DeclareDependencyMetadataFacade {
  token: OpaqueValue;
  attribute?: boolean;
  host?: boolean;
  optional?: boolean;
  self?: boolean;
  skipSelf?: boolean;
}

export interface R3DeclarePipeFacade {
  version: string;
  type: Function;
  name: string;
  pure?: boolean;
  isStandalone?: boolean;
}

export interface R3DeclareInjectableFacade {
  version: string;
  type: Function;
  providedIn?: OpaqueValue;
  useClass?: OpaqueValue;
  useFactory?: OpaqueValue;
  useExisting?: OpaqueValue;
  useValue?: OpaqueValue;
  deps?: R3DeclareDependencyMetadataFacade[];
}

export interface R3DeclareServiceFacade {
  version: string;
  type: Function;
  autoProvided?: boolean;
  factory?: OpaqueValue;
}

export interface R3DeclareInjectorFacade {
  version: string;
  type: Function;
  providers?: OpaqueValue[];
  imports?: OpaqueValue[];
}

export interface R3DeclareNgModuleFacade {
  version: string;
  type: Function;
  bootstrap?: Function[] | (() => Function[]);
  declarations?: Function[] | (() => Function[]);
  imports?: Function[] | (() => Function[]);
  exports?: Function[] | (() => Function[]);
  schemas?: {name: string}[];
  id?: string;
}

export interface R3DeclareQueryMetadataFacade {
  propertyName: string;
  first?: boolean;
  predicate: OpaqueValue | string[];
  descendants?: boolean;
  read?: OpaqueValue;
  static?: boolean;
  emitDistinctChangesOnly?: boolean;
  isSignal?: boolean;
}

export type LegacyInputPartialMapping =
  | string
  | [bindingPropertyName: string, classPropertyName: string, transformFunction?: Function];

export interface R3DeclareDirectiveFacade {
  version: string;
  type: Function;
  selector?: string;
  inputs?: {
    [fieldName: string]:
      | {
          classPropertyName: string;
          publicName: string;
          isSignal: boolean;
          isRequired: boolean;
          transformFunction: Function | null;
        }
      | LegacyInputPartialMapping;
  };
  outputs?: {[fieldName: string]: string};
  host?: {
    attributes?: {[key: string]: OpaqueValue};
    listeners?: {[key: string]: string};
    properties?: {[key: string]: string};
    classAttribute?: string;
    styleAttribute?: string;
  };
  queries?: R3DeclareQueryMetadataFacade[];
  viewQueries?: R3DeclareQueryMetadataFacade[];
  providers?: OpaqueValue;
  exportAs?: string[];
  usesInheritance?: boolean;
  controlCreate?: {passThroughInput: string | null} | null;
  usesOnChanges?: boolean;
  isStandalone?: boolean;
  hostDirectives?: {
    directive: OpaqueValue;
    inputs?: string[];
    outputs?: string[];
  }[];
  legacyOptionalChaining?: boolean;
}

export interface R3DeclareDirectiveDependencyFacade {
  kind?: string;
  selector: string;
  type: OpaqueValue;
  inputs?: string[];
  outputs?: string[];
  exportAs?: string[];
}

export interface R3DeclarePipeDependencyFacade {
  kind?: 'pipe';
  name: string;
  type: OpaqueValue;
}

export interface R3DeclareNgModuleDependencyFacade {
  kind: 'ngmodule';
  type: OpaqueValue;
}

export type R3DeclareTemplateDependencyFacade =
  | R3DeclareDirectiveDependencyFacade
  | R3DeclarePipeDependencyFacade
  | R3DeclareNgModuleDependencyFacade;

export interface R3DeclareComponentFacade extends R3DeclareDirectiveFacade {
  template: string;
  isInline?: boolean;
  styles?: string[];
  dependencies?: R3DeclareTemplateDependencyFacade[];
  components?: R3DeclareDirectiveDependencyFacade[];
  directives?: R3DeclareDirectiveDependencyFacade[];
  pipes?: {[pipeName: string]: OpaqueValue};
  viewProviders?: OpaqueValue;
  animations?: OpaqueValue;
  changeDetection?: ChangeDetectionStrategy;
  encapsulation?: ViewEncapsulation;
  preserveWhitespaces?: boolean;
  deferBlockDependencies?: ((() => Promise<unknown> | null) | null)[];
  externalStyles?: string[];
}

export interface R3DeclareFactoryFacade {
  version: string;
  type: Function;
  deps: R3DeclareDependencyMetadataFacade[] | 'invalid' | null;
  target: FactoryTarget;
}

export interface CompilerFacade {
  compilePipe(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3PipeMetadataFacade,
  ): any;
  compilePipeDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclarePipeFacade,
  ): any;
  compileInjectable(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3InjectableMetadataFacade,
  ): any;
  compileInjectableDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareInjectableFacade,
  ): any;
  compileService(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3ServiceMetadataFacade,
  ): any;
  compileServiceDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareServiceFacade,
  ): any;
  compileInjector(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3InjectorMetadataFacade,
  ): any;
  compileInjectorDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareInjectorFacade,
  ): any;
  compileNgModule(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3NgModuleMetadataFacade,
  ): any;
  compileNgModuleDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareNgModuleFacade,
  ): any;
  compileDirective(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3DirectiveMetadataFacade,
  ): any;
  compileDirectiveDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareDirectiveFacade,
  ): any;
  compileComponent(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3ComponentMetadataFacade,
  ): any;
  compileComponentDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareComponentFacade,
  ): any;
  compileFactory(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    meta: R3FactoryDefMetadataFacade,
  ): any;
  compileFactoryDeclaration(
    angularCoreEnv: CoreEnvironment,
    sourceMapUrl: string,
    declaration: R3DeclareFactoryFacade,
  ): any;

  createParseSourceSpan(kind: string, typeName: string, sourceUrl: string): ParseSourceSpan;

  FactoryTarget: typeof FactoryTarget;
  ResourceLoader: {new (): ResourceLoader};
}
