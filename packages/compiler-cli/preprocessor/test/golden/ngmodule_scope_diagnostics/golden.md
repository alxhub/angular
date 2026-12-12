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
  static ɵmod: AppModule =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: AppModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<AppModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({ imports: [NotAModule, NotAModule] });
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
      bootstrap: [StandaloneCmp],
    });
})();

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