# /out/when_condition.ngtypecheck.ts
```ts
/**
 * TCB for /when_condition.ts
 * @generated
 */

import * as i0 from './when_condition';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComponent) {
  if (true) {
    try {
    } catch (err) {
      var _t1 /*156,156*/ = err as Error; /*156,156*/
      var _t2 /*156,156*/ = () => {}; /*156,156*/
      var _t3 /*122,125*/ = err as Error; /*122,125*/
      if (_t3 /*132,135*/.message /*136,143*/ /*132,143*/ === '404' /*148,153*/ /*132,153*/) {
      }
    }
  }
}

```

# /out/when_condition.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function TestComponent_Primary_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' Main Content ');
  }
}
function TestComponent_Error_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' Not Found ');
  }
}

export class TestComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TestComponent, never> = function TestComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TestComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TestComponent,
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
      type: TestComponent,
      selectors: [['ng-component']],
      decls: 3,
      vars: 1,
      template: function TestComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵboundaryCreate(0);
          i0.ɵɵconditionalBranchCreate(1, TestComponent_Primary_1_Template, 1, 0)(
            2,
            TestComponent_Error_2_Template,
            1,
            0,
          );
        }
        if (rf & 2) {
          const bnd_r1: any = i0.ɵɵgetBoundary(0);
          i0.ɵɵboundaryUpdate(
            0,
            bnd_r1.error === null ? 1 : bnd_r1.error.message === '404' ? 2 : -1,
            1,
          );
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TestComponent,
        [
          {
            type: Component,
            args: [
              {
                template: `
    @boundary {
      Main Content
    } @error (let err; when err.message === '404') {
      Not Found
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
    i0.ɵsetClassDebugInfo(TestComponent, {
      className: 'TestComponent',
      filePath: 'when_condition.ts',
      lineNumber: 12,
    });
})();

```