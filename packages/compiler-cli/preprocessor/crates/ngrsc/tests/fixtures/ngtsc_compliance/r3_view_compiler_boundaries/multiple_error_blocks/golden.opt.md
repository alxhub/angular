# /out/multiple_error_blocks.ngtypecheck.ts
```ts
/**
 * TCB for /multiple_error_blocks.ts
 * @generated
 */

import * as i0 from './multiple_error_blocks';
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
      } else {
        var _t4 /*197,197*/ = err as Error; /*197,197*/
        var _t5 /*197,197*/ = () => {}; /*197,197*/
        var _t6 /*191,194*/ = err as Error; /*191,194*/
        {
        }
      }
    }
  }
}

```

# /out/multiple_error_blocks.ts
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
function TestComponent_Error_3_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' Generic Error ');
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
      decls: 4,
      vars: 1,
      template: function TestComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵboundaryCreate(0);
          i0.ɵɵconditionalBranchCreate(1, TestComponent_Primary_1_Template, 1, 0)(
            2,
            TestComponent_Error_2_Template,
            1,
            0,
          )(3, TestComponent_Error_3_Template, 1, 0);
        }
        if (rf & 2) {
          const bnd_r1: any = i0.ɵɵgetBoundary(0);
          i0.ɵɵboundaryUpdate(
            0,
            bnd_r1.error === null ? 1 : bnd_r1.error.message === '404' ? 2 : 3,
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
    } @error (let err) {
      Generic Error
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
      filePath: 'multiple_error_blocks.ts',
      lineNumber: 14,
    });
})();

```