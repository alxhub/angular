# /out/coverage.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _forTrack0 = ($index: number, $item: any): any => $item?.id;
function CoverageCmp_For_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    i0.ɵɵtextInterpolate1(' ', item_r1, ' ');
  }
}
function CoverageCmp_Defer_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' hi ');
  }
}

// Phases visit every op with expressions (upstream transformExpressionsInOp), including the
// repeater collection/track and defer prefetch/hydrate `when` conditions.
export class CoverageCmp {
  a: any;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<CoverageCmp, never> = function CoverageCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || CoverageCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    CoverageCmp,
    'coverage-cmp',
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
      type: CoverageCmp,
      selectors: [['coverage-cmp']],
      decls: 5,
      vars: 2,
      template: function CoverageCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵrepeaterCreate(0, CoverageCmp_For_1_Template, 1, 1, null, null, _forTrack0);
          i0.ɵɵdomTemplate(2, CoverageCmp_Defer_2_Template, 1, 0);
          i0.ɵɵenableIncrementalHydrationRuntime();
          i0.ɵɵdefer(3, 2, null, null, null, null, null, null, null, 1);
          i0.ɵɵdeferOnIdle();
        }
        if (rf & 2) {
          i0.ɵɵrepeater(ctx.a?.b?.items);
          i0.ɵɵadvance(3);
          i0.ɵɵdeferHydrateWhen(ctx.a?.c);
          i0.ɵɵdeferPrefetchWhen(ctx.a?.b);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        CoverageCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'coverage-cmp',
                template: `
    @for (item of a?.b?.items; track item?.id) {
      {{ item }}
    }
    @defer (on idle; prefetch when a?.b; hydrate when a?.c) {
      hi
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
    i0.ɵsetClassDebugInfo(CoverageCmp, {
      className: 'CoverageCmp',
      filePath: 'coverage.ts',
      lineNumber: 16,
    });
})();

```