# /out/defer_never.ngtypecheck.ts
```ts
/**
 * TCB for /defer_never.ts
 * @generated
 */

import * as i0 from './defer_never';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.DeferNeverCmp) {
  if (true) {
  }
}

```

# /out/defer_never.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function DeferNeverCmp_Defer_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'p');
    i0.ɵɵtext(1, 'never hydrated');
    i0.ɵɵdomElementEnd();
  }
}
function DeferNeverCmp_Defer_3_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'p');
    i0.ɵɵtext(1, 'immediate');
    i0.ɵɵdomElementEnd();
  }
}
function DeferNeverCmp_DeferPlaceholder_4_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'span');
    i0.ɵɵtext(1, 'placeholder');
    i0.ɵɵdomElementEnd();
  }
}

// `never` is only a `hydrate` trigger; the block still gets the default `idle` trigger.
export class DeferNeverCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DeferNeverCmp, never> = function DeferNeverCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DeferNeverCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    DeferNeverCmp,
    'defer-never-cmp',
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
      type: DeferNeverCmp,
      selectors: [['defer-never-cmp']],
      decls: 7,
      vars: 0,
      template: function DeferNeverCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomTemplate(0, DeferNeverCmp_Defer_0_Template, 2, 0);
          i0.ɵɵenableIncrementalHydrationRuntime();
          i0.ɵɵdefer(1, 0, null, null, null, null, null, null, null, 1);
          i0.ɵɵdeferHydrateNever();
          i0.ɵɵdeferOnIdle();
          i0.ɵɵdomTemplate(3, DeferNeverCmp_Defer_3_Template, 2, 0)(
            4,
            DeferNeverCmp_DeferPlaceholder_4_Template,
            2,
            0,
          );
          i0.ɵɵdefer(5, 3, null, null, 4, null, null, null, null, 1);
          i0.ɵɵdeferHydrateNever();
          i0.ɵɵdeferOnImmediate();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DeferNeverCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'defer-never-cmp',
                template: `
    @defer (hydrate never) {
      <p>never hydrated</p>
    }
    @defer (on immediate; hydrate never) {
      <p>immediate</p>
    } @placeholder {
      <span>placeholder</span>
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
    i0.ɵsetClassDebugInfo(DeferNeverCmp, {
      className: 'DeferNeverCmp',
      filePath: 'defer_never.ts',
      lineNumber: 17,
    });
})();

```