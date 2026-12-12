# /out/retry_alias.ngtypecheck.ts
```ts
/**
 * TCB for /retry_alias.ts
 * @generated
 */

import * as i0 from './retry_alias';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComponent) {
  if (true) {
    try {
    } catch (err) {
      var _t1 /*146,146*/ = err as Error; /*146,146*/
      var _t2 /*146,146*/ = () => {}; /*146,146*/
      var _t3 /*124,127*/ = err as Error; /*124,127*/
      var _t4 /*129,134*/ = () => {}; /*129,143*/
      {
        var _t5 /*153,179*/ = document.createElement('button'); /*153,179*/ /*153,179*/
        _t5.addEventListener(/*162,167*/ 'click', ($event /*T:EP*/): any => {
          _t4 /*170,175*/() /*170,177*/;
        }) /*161,178*/;
      }
    }
  }
}

```

# /out/retry_alias.ts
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
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'button', 0);
    i0.ɵɵdomListener(
      'click',
      function TestComponent_Error_2_Template_button_click_0_listener(): any {
        const ctx_r1: any = i0.ɵɵrestoreView(_r1);
        return i0.ɵɵresetView(ctx_r1.$reset());
      },
    );
    i0.ɵɵtext(1, 'Retry');
    i0.ɵɵdomElementEnd();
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
      consts: [[3, 'click']],
      template: function TestComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵboundaryCreate(0);
          i0.ɵɵconditionalBranchCreate(1, TestComponent_Primary_1_Template, 1, 0)(
            2,
            TestComponent_Error_2_Template,
            2,
            0,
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
    } @error (let err, retry = $reset) {
      <button (click)="retry()">Retry</button>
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
      filePath: 'retry_alias.ts',
      lineNumber: 12,
    });
})();

```