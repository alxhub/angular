# /out/app.module.ts
```ts
import { NgModule } from '@angular/core';
import { LegacyDir, NotAModule, PlainClass, StandaloneCmp } from './parts';
// @ts-ignore
import * as i0 from '@angular/core';

export class AppModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppModule, never> = function AppModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<
    AppModule,
    [typeof PlainClass, typeof StandaloneCmp, typeof LegacyDir],
    [typeof NotAModule],
    [typeof NotAModule]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: AppModule, bootstrap: [StandaloneCmp] });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<AppModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({ imports: [NotAModule] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AppModule,
        [
          {
            type: NgModule,
            args: [
              {
                // NG6001: a plain class is not declarable; NG6008: standalone components cannot be declared.
                declarations: [PlainClass, StandaloneCmp, LegacyDir],
                // NG6002: only NgModules and standalone types can be imported.
                imports: [NotAModule],
                // NG6003: exports must be declared or imported.
                exports: [NotAModule],
                // NG6009: a standalone component cannot be bootstrapped by an NgModule.
                bootstrap: [StandaloneCmp],
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(AppModule, {
      declarations: [PlainClass, StandaloneCmp, LegacyDir],
      imports: [NotAModule],
      exports: [NotAModule],
    });
})();

```

# /out/parts.ngtypecheck.ts
```ts
/**
 * TCB for /parts.ts
 * @generated
 */

import * as i0 from './parts';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.StandaloneCmp) {
  if (true) {
  }
}

```

# /out/parts.ts
```ts
import { Component, Directive, Injectable } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class StandaloneCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<StandaloneCmp, never> = function StandaloneCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || StandaloneCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    StandaloneCmp,
    'standalone-cmp',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: StandaloneCmp,
      selectors: [['standalone-cmp']],
      decls: 0,
      vars: 0,
      template: function StandaloneCmp_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        StandaloneCmp,
        [{ type: Component, args: [{ selector: 'standalone-cmp', template: '' }] }],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(StandaloneCmp, {
      className: 'StandaloneCmp',
      filePath: 'parts.ts',
      lineNumber: 4,
    });
})();

export class LegacyDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LegacyDir, never> = function LegacyDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LegacyDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    LegacyDir,
    '[legacy]',
    never,
    {},
    {},
    never,
    never,
    false,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: LegacyDir,
      selectors: [['', 'legacy', '']],
      standalone: false,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LegacyDir,
        [{ type: Directive, args: [{ selector: '[legacy]', standalone: false }] }],
        null,
        null,
      );
  }
}

export class NotAModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NotAModule, never> = function NotAModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NotAModule)();
  };
  // @ts-ignore
  static ɵprov: i0.ɵɵInjectableDeclaration<any> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjectable({ token: NotAModule, factory: NotAModule.ɵfac });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(NotAModule, [{ type: Injectable }], null, null);
  }
}

export class PlainClass {}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 6001,
      "messageText": "The class 'PlainClass' is listed in the declarations of the NgModule 'AppModule', but is not a directive, a component, or a pipe. Either remove it from the NgModule's declarations, or add an appropriate Angular decorator.",
      "span": {
        "start": 240,
        "end": 250
      },
      "relatedInformation": [
        {
          "filePath": "/parts.ts",
          "span": {
            "start": 287,
            "end": 297
          },
          "messageText": "'PlainClass' is declared here."
        }
      ]
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 6008,
      "messageText": "Component StandaloneCmp is standalone, and cannot be declared in an NgModule. Did you mean to import it instead?",
      "span": {
        "start": 252,
        "end": 265
      }
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 6002,
      "messageText": "'NotAModule' does not appear to be an NgModule class.",
      "span": {
        "start": 357,
        "end": 367
      },
      "relatedInformation": [
        {
          "filePath": "/parts.ts",
          "span": {
            "start": 259,
            "end": 269
          },
          "messageText": "Is it missing an @NgModule annotation?"
        }
      ]
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 6003,
      "messageText": "'NotAModule' does not appear to be an NgModule, Component, Directive, or Pipe class.",
      "span": {
        "start": 433,
        "end": 443
      },
      "relatedInformation": [
        {
          "filePath": "/parts.ts",
          "span": {
            "start": 259,
            "end": 269
          },
          "messageText": "Is it missing an Angular annotation?"
        }
      ]
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 6009,
      "messageText": "The `StandaloneCmp` class is a standalone component, which can not be used in the `@NgModule.bootstrap` array. Use the `bootstrapApplication` function for bootstrap instead.",
      "span": {
        "start": 534,
        "end": 549
      }
    }
  ]
}

```