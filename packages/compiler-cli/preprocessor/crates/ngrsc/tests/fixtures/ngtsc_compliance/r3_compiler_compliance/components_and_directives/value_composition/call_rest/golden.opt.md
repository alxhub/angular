# /out/call_rest.ngtypecheck.ts
```ts
/**
 * TCB for /call_rest.ts
 * @generated
 */

import * as i0 from './call_rest';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComp) {
  if (true) {
    '' + this.fn(/*75,77*/ ...this.foo /*81,84*/ /*81,84*/ /*78,84*/) /*75,85*/;
    '' +
      this.fn(
        /*103,105*/ 1 /*106,107*/,
        ...this.foo /*112,115*/ /*112,115*/ /*109,115*/,
        2 /*117,118*/,
      ) /*103,119*/;
    '' +
      this.fn(
        /*137,139*/ ...this.foo /*143,146*/ /*143,146*/ /*140,146*/,
        1 /*148,149*/,
        ...this.bar /*154,157*/ /*154,157*/ /*151,157*/,
        ...this.baz /*162,165*/ /*162,165*/ /*159,165*/,
        2 /*167,168*/,
      ) /*137,169*/;
    '' +
      this.fn(
        /*187,189*/ 1 /*190,191*/,
        ...[2 /*197,198*/, ...[3 /*204,205*/] /*203,206*/ /*200,206*/] /*196,207*/ /*193,207*/,
      ) /*187,208*/;
  }
}

```

# /out/call_rest.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (): any => [3];
const _c1 = (a0: any): any => [2, ...a0];

export class TestComp {
  foo = [];
  bar = [];
  baz = [];
  fn(..._: any[]) {}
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
      decls: 7,
      vars: 7,
      template: function TestComp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtext(0);
          i0.ɵɵdomElement(1, 'hr');
          i0.ɵɵtext(2);
          i0.ɵɵdomElement(3, 'hr');
          i0.ɵɵtext(4);
          i0.ɵɵdomElement(5, 'hr');
          i0.ɵɵtext(6);
        }
        if (rf & 2) {
          i0.ɵɵtextInterpolate1(' ', ctx.fn(...ctx.foo), ' ');
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate1(' ', ctx.fn(1, ...ctx.foo, 2), ' ');
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate1(' ', ctx.fn(...ctx.foo, 1, ...ctx.bar, ...ctx.baz, 2), ' ');
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate1(
            ' ',
            ctx.fn(1, ...i0.ɵɵpureFunction1(5, _c1, i0.ɵɵpureFunction0(4, _c0))),
            ' ',
          );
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
    {{fn(...foo)}}
    <hr>
    {{fn(1, ...foo, 2)}}
    <hr>
    {{fn(...foo, 1, ...bar, ...baz, 2)}}
    <hr>
    {{fn(1, ...[2, ...[3]])}}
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
      filePath: 'call_rest.ts',
      lineNumber: 14,
    });
})();

```