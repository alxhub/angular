# /out/arrow_function_safe_access_use_null.ngtypecheck.ts
```ts
/**
 * TCB for /arrow_function_safe_access_use_null.ts
 * @generated
 */

import * as i0 from './arrow_function_safe_access_use_null';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComp) {
  if (true) {
    '' +
      ((value) /*76,81*/ =>
        value /*85,90*/?.a /*92,93*/ /*85,93*/?.b /*95,96*/ /*85,96*/
          ?.c?.(/*98,99*/
          /*85,99*/)?.(/*85,103*/)?.(/*85,107*/)?.(/*85,111*/)) /*85,115*/(
        this.componentProp /*117,130*/ /*117,130*/,
      ) /*75,131*/;
    '' +
      (() =>
        this.componentProp /*155,168*/ /*155,168*/?.a /*170,171*/ /*155,171*/?.b /*173,174*/ /*155,174*/
          ?.c?.(/*176,177*/
          /*155,177*/)?.(/*155,181*/)?.(/*155,185*/)?.(/*155,189*/)) /*155,193*/;
  }
}

```

# /out/arrow_function_safe_access_use_null.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const arrowFn0 =
  (ctx: any, view: any): any =>
  (value: any): any => {
    let tmp_0_0;
    return value == null
      ? null
      : value.a == null
        ? null
        : value.a.b == null
          ? null
          : value.a.b.c == null
            ? null
            : (tmp_0_0 = value.a.b.c()) == null
              ? null
              : (tmp_0_0 = tmp_0_0()) == null
                ? null
                : (tmp_0_0 = tmp_0_0()) == null
                  ? null
                  : tmp_0_0();
  };
const arrowFn1 =
  (ctx: any, view: any): any =>
  (): any => {
    let tmp_0_0;
    return ctx.componentProp == null
      ? null
      : ctx.componentProp.a == null
        ? null
        : ctx.componentProp.a.b == null
          ? null
          : ctx.componentProp.a.b.c == null
            ? null
            : (tmp_0_0 = ctx.componentProp.a.b.c()) == null
              ? null
              : (tmp_0_0 = tmp_0_0()) == null
                ? null
                : (tmp_0_0 = tmp_0_0()) == null
                  ? null
                  : tmp_0_0();
  };
export class TestComp {
  componentProp: { a?: { b?: { c?: () => () => () => () => string } } } = {};
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TestComp, never> = function TestComp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TestComp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TestComp,
    'ng-component',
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
      type: TestComp,
      selectors: [['ng-component']],
      decls: 3,
      vars: 4,
      template: function TestComp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtext(0);
          i0.ɵɵdomElement(1, 'hr');
          i0.ɵɵtext(2);
        }
        if (rf & 2) {
          i0.ɵɵtextInterpolate1(' ', i0.ɵɵarrowFunction(2, arrowFn0, ctx)(ctx.componentProp), ' ');
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate1(' ', i0.ɵɵarrowFunction(3, arrowFn1, ctx), ' ');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TestComp,
        [
          {
            type: Component,
            args: [
              {
                template: `
    {{(value => value?.a?.b?.c?.()?.()?.()?.())(componentProp)}}
    <hr>
    {{() => componentProp?.a?.b?.c?.()?.()?.()?.()}}
  `,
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
    i0.ɵsetClassDebugInfo(TestComp, {
      className: 'TestComp',
      filePath: 'arrow_function_safe_access_use_null.ts',
      lineNumber: 10,
    });
})();

```