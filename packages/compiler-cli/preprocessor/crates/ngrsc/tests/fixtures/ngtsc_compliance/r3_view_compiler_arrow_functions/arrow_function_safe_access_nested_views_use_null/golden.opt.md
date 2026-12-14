# /out/arrow_function_safe_access_nested_views_use_null.ngtypecheck.ts
```ts
/**
 * TCB for /arrow_function_safe_access_nested_views_use_null.ts
 * @generated
 */

import * as i0 from './arrow_function_safe_access_nested_views_use_null';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComp) {
  if (true) {
    if (true /*78,82*/) {
      if (true /*97,101*/) {
        if (true /*118,122*/) {
          '' +
            (() =>
              this.componentProp /*144,157*/ /*144,157*/?.a /*159,160*/ /*144,160*/?.b /*162,163*/ /*144,163*/
                ?.c?.(/*165,166*/
                /*144,166*/)?.(/*144,170*/)?.(/*144,174*/)?.(/*144,178*/)) /*144,182*/;
        }
      }
    }
  }
}

```

# /out/arrow_function_safe_access_nested_views_use_null.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const arrowFn0 =
  (ctx: any, view: any): any =>
  (): any => {
    let tmp_4_0;
    i0.ɵɵrestoreView(view);
    const ctx_r0: any = i0.ɵɵnextContext(3);
    return i0.ɵɵresetView(
      ctx_r0.componentProp == null
        ? null
        : ctx_r0.componentProp.a == null
          ? null
          : ctx_r0.componentProp.a.b == null
            ? null
            : ctx_r0.componentProp.a.b.c == null
              ? null
              : (tmp_4_0 = ctx_r0.componentProp.a.b.c()) == null
                ? null
                : (tmp_4_0 = tmp_4_0()) == null
                  ? null
                  : (tmp_4_0 = tmp_4_0()) == null
                    ? null
                    : tmp_4_0(),
    );
  };
function TestComp_Conditional_0_Conditional_0_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    i0.ɵɵtextInterpolate1(' ', i0.ɵɵarrowFunction(1, arrowFn0, ctx), ' ');
  }
}
function TestComp_Conditional_0_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵconditionalCreate(0, TestComp_Conditional_0_Conditional_0_Conditional_0_Template, 1, 2);
  }
  if (rf & 2) {
    i0.ɵɵconditional(true ? 0 : -1);
  }
}
function TestComp_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵconditionalCreate(0, TestComp_Conditional_0_Conditional_0_Template, 1, 1);
  }
  if (rf & 2) {
    i0.ɵɵconditional(true ? 0 : -1);
  }
}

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
      decls: 1,
      vars: 1,
      template: function TestComp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, TestComp_Conditional_0_Template, 1, 1);
        }
        if (rf & 2) {
          i0.ɵɵconditional(true ? 0 : -1);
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
    @if (true) {
      @if (true) {
        @if (true) {
          {{() => componentProp?.a?.b?.c?.()?.()?.()?.()}}
        }
      }
    }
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
      filePath: 'arrow_function_safe_access_nested_views_use_null.ts',
      lineNumber: 14,
    });
})();

```