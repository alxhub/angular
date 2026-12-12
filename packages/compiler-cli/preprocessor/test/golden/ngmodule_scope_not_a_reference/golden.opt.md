# /out/app.module.ts
```ts
import { Directive, NgModule } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

declare function someFn(): unknown;

export class Dir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Dir, never> = function Dir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Dir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<Dir, '[dir]', never, {}, {}, never, never, false, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Dir,
      selectors: [['', 'dir', '']],
      standalone: false,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Dir,
        [{ type: Directive, args: [{ selector: '[dir]', standalone: false }] }],
        null,
        null,
      );
  }
}

export class DirModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DirModule, never> = function DirModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DirModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<DirModule, [typeof Dir], never, [typeof Dir]> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: DirModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<DirModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({});
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DirModule,
        [{ type: NgModule, args: [{ declarations: [Dir], exports: [Dir] }] }],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(DirModule, { declarations: [Dir], exports: [Dir] });
})();

// NG1010: a literal is not a reference (the position counts references only).
@NgModule({ imports: [DirModule, [DirModule], 'x'] })
export class StringImportModule {}

// NG1010: `undefined` is not a reference.
@NgModule({ exports: [undefined] })
export class UndefinedExportModule {}

// NG1010: a value that cannot be determined statically is not a reference.
@NgModule({ declarations: [someFn()] })
export class DynamicDeclarationModule {}

// NG1010: an object literal without `ngModule` is not a reference.
@NgModule({ imports: [{ providers: [] }] })
export class MapImportModule {}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Value at position 2 in the NgModule.imports of StringImportModule is not a reference\n  Value is of type 'string'.",
      "span": {
        "start": 336,
        "end": 365
      }
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Value at position 0 in the NgModule.exports of UndefinedExportModule is not a reference\n  Value is of type 'undefined'.",
      "span": {
        "start": 467,
        "end": 478
      }
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Value at position 0 in the NgModule.declarations of DynamicDeclarationModule is not a reference\n  Value could not be determined statically.",
      "span": {
        "start": 621,
        "end": 631
      }
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Value at position 0 in the NgModule.imports of MapImportModule is not a reference\n  Value is of type '{ providers: Array }'.",
      "span": {
        "start": 764,
        "end": 781
      }
    }
  ]
}

```