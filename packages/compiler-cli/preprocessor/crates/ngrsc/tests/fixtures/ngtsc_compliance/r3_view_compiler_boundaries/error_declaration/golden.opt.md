# /out/error_declaration.ngtypecheck.ts
```ts
/**
 * TCB for /error_declaration.ts
 * @generated
 */

import * as i0 from './error_declaration';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComponent) {
  if (true) {
    try {
    } catch (err) {
      var _t1 /*128,128*/ = err as Error; /*128,128*/
      var _t2 /*128,128*/ = () => {}; /*128,128*/
      var _t3 /*122,125*/ = err as Error; /*122,125*/
      {
        '' + _t3 /*144,147*/.message /*148,155*/ /*144,155*/;
      }
    }
  }
}

```

# /out/error_declaration.ts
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
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    i0.ɵɵtextInterpolate1(' Error: ', ctx.$error.message, ' ');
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
            1,
          );
        }
        if (rf & 2) {
          i0.ɵɵboundaryUpdate(0, i0.ɵɵgetBoundary(0).error === null ? 1 : 2, 1);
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
    } @error (let err) {
      Error: {{err.message}}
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
      filePath: 'error_declaration.ts',
      lineNumber: 12,
    });
})();

```