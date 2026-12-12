# /out/deferred_with_prefetch_triggers.ngtypecheck.ts
```ts
/**
 * TCB for /deferred_with_prefetch_triggers.ts
 * @generated
 */

import * as i0 from './deferred_with_prefetch_triggers';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
    '' + this.message /*77,84*/ /*77,84*/;
    if (
      this
        .isVisible /*120,129*/
        () /*120,131*/ ||
      this.isReady /*135,142*/ /*135,142*/ /*120,142*/
    ) {
    }
    '' + this.message /*312,319*/ /*312,319*/;
  }
}

/* Diagnostics:
 - (91, 394) Define a main trigger when using 'prefetch' triggers. Without an explicit main trigger, @defer defaults to 'idle' and prefetch may have no effect. Find more at https://angular.dev/extended-diagnostics/NG8021
*/

```

# /out/deferred_with_prefetch_triggers.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function MyApp_Defer_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const ctx_r0: any = i0.ɵɵnextContext();
    i0.ɵɵtextInterpolate1(' ', ctx_r0.message, ' ');
  }
}
function MyApp_DeferPlaceholder_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'button', null, 0);
    i0.ɵɵtext(2, 'Click me');
    i0.ɵɵelementEnd();
  }
}

export class MyApp {
  message = 'hello';
  isReady = true;

  isVisible() {
    return false;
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
      decls: 5,
      vars: 2,
      consts: [['button', '']],
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtext(0);
          i0.ɵɵdomTemplate(1, MyApp_Defer_1_Template, 1, 1)(
            2,
            MyApp_DeferPlaceholder_2_Template,
            3,
            0,
          );
          i0.ɵɵdefer(3, 1, null, null, 2);
          i0.ɵɵdeferPrefetchOnIdle();
          i0.ɵɵdeferPrefetchOnImmediate();
          i0.ɵɵdeferPrefetchOnTimer(1337);
          i0.ɵɵdeferPrefetchOnHover(0, -1);
          i0.ɵɵdeferPrefetchOnInteraction(0, -1);
          i0.ɵɵdeferPrefetchOnViewport(0, -1);
          i0.ɵɵdeferOnIdle();
        }
        if (rf & 2) {
          i0.ɵɵtextInterpolate1(' ', ctx.message, ' ');
          i0.ɵɵadvance(3);
          i0.ɵɵdeferPrefetchWhen(ctx.isVisible() || ctx.isReady);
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
    {{message}}
    @defer (
      prefetch when isVisible() || isReady;
      prefetch on idle, timer(1337);
      prefetch on immediate, hover(button);
      prefetch on interaction(button);
      prefetch on viewport(button)) {
        {{message}}
      } @placeholder {
        <button #button>Click me</button>
      }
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
      filePath: 'deferred_with_prefetch_triggers.ts',
      lineNumber: 19,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/deferred_with_prefetch_triggers.ts",
      "category": "warning",
      "code": 8021,
      "messageText": "NG8021: Define a main trigger when using 'prefetch' triggers. Without an explicit main trigger, @defer defaults to 'idle' and prefetch may have no effect. Find more at https://angular.dev/extended-diagnostics/NG8021",
      "span": {
        "start": 91,
        "end": 394
      }
    }
  ]
}

```