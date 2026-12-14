# /out/safe_access_non_null_use_null.ngtypecheck.ts
```ts
/**
 * TCB for /safe_access_non_null_use_null.ts
 * @generated
 */

import * as i0 from './safe_access_non_null_use_null';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
    '' +
      (this.val /*88,91*/ /*88,91*/?.foo) /*93,96*/ /*88,96*/! /*88,97*/.bar /*98,101*/ /*88,101*/ +
      (this.val /*112,115*/ /*112,115*/?.[0 /*118,119*/] /*112,120*/
        .foo) /*121,124*/ /*112,124*/! /*112,125*/.bar /*126,129*/ /*112,129*/ +
      (this.foo(/*140,143*/ this.val /*144,147*/ /*144,147*/) /*140,148*/
        ?.foo) /*150,153*/ /*140,153*/! /*140,154*/.bar /*155,158*/ /*140,158*/ +
      ((this.val /*174,177*/ /*174,177*/ as any) /*169,178*/
        ?.foo) /*180,183*/ /*169,183*/! /*169,184*/.bar /*185,188*/ /*169,188*/;
  }
}

```

# /out/safe_access_non_null_use_null.ts
```ts
import { Component, NgModule } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class MyApp {
  val: any = null;

  foo(val: unknown) {
    return val;
  }
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyApp, never> = function MyApp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyApp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MyApp,
    'ng-component',
    never,
    {},
    {},
    never,
    never,
    false,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: MyApp,
      selectors: [['ng-component']],
      standalone: false,
      decls: 1,
      vars: 4,
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtext(0);
        }
        if (rf & 2) {
          let tmp_0_0;
          i0.ɵɵtextInterpolate4(
            ' ',
            ctx.val == null ? null : ctx.val.foo.bar,
            ' ',
            ctx.val == null ? null : ctx.val[0].foo.bar,
            ' ',
            (tmp_0_0 = ctx.foo(ctx.val)) == null ? null : tmp_0_0.foo.bar,
            ' ',
            ctx.val == null ? null : ctx.val.foo.bar,
            ' ',
          );
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyApp,
        [
          {
            type: Component,
            args: [
              {
                template: `
    {{ val?.foo!.bar }}
    {{ val?.[0].foo!.bar }}
    {{ foo(val)?.foo!.bar }}
    {{ $any(val)?.foo!.bar }}
  `,
                standalone: false,
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(MyApp, {
      className: 'MyApp',
      filePath: 'safe_access_non_null_use_null.ts',
      lineNumber: 12,
    });
})();

export class MyModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyModule, never> = function MyModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<MyModule, [typeof MyApp], never, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: MyModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<MyModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({});
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyModule,
        [{ type: NgModule, args: [{ declarations: [MyApp] }] }],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(MyModule, { declarations: [MyApp] });
})();

```