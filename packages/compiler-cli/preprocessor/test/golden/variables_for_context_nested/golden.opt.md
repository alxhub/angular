# /out/for_ctx.ngtypecheck.ts
```ts
/**
 * TCB for /for_ctx.ts
 * @generated
 */

import * as i0 from './for_ctx';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ForCtxCmp) {
  if (true) {
    for (const _t1 /*275,279*/ of this.items /*283,288*/ /*283,288*/! /*283,288*/) {
      var _t3 /*331,331*/ = null! as number; /*T:VAE*/ /*331,331*/
      var _t4 /*331,331*/ = null! as number; /*T:VAE*/ /*331,331*/
      var _t5 /*306,307*/ = null! as number; /*T:VAE*/ /*306,316*/
      var _t6 /*331,331*/ = null! as boolean; /*T:VAE*/ /*331,331*/
      var _t7 /*331,331*/ = null! as boolean; /*T:VAE*/ /*331,331*/
      var _t8 /*318,321*/ = null! as boolean; /*T:VAE*/ /*318,328*/
      if (this.show /*343,347*/ /*343,347*/) {
        var _t2 /*359,405*/ = document.createElement('span'); /*359,405*/ /*359,405*/
        _t2.addEventListener(/*366,371*/ 'click', ($event /*T:EP*/): any => {
          if (this.show /*343,347*/ /*D:ignore*/ /*343,347*/) {
            this.pick(
              /*374,378*/ _t1 /*379,383*/,
              _t3 /*385,391*/,
              _t4 /*393,399*/,
              _t5 /*401,402*/,
            ) /*374,403*/;
          }
        }) /*365,404*/;
        '' +
          _t3 /*408,414*/ +
          _t6 /*421,427*/ +
          _t4 /*434,440*/ +
          _t7 /*447,452*/ +
          _t8 /*459,462*/;
      }
      _t1 /*296,300*/;
    }
  }
}

```

# /out/for_ctx.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function ForCtxCmp_For_1_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'span', 0);
    i0.ɵɵdomListener(
      'click',
      function ForCtxCmp_For_1_Conditional_0_Template_span_click_0_listener(): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r1: any = i0.ɵɵnextContext();
        const item_r3: any = ctx_r1.$implicit;
        const $index_r4: any = ctx_r1.$index;
        const ɵ$index_1_r5: any = ctx_r1.$index;
        const $count_r6: any = ctx_r1.$count;
        const ctx_r6: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r6.pick(item_r3, $index_r4, $count_r6, ɵ$index_1_r5));
      },
    );
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const ctx_r1: any = i0.ɵɵnextContext();
    const $index_r4: any = ctx_r1.$index;
    const ɵ$index_1_r5: any = ctx_r1.$index;
    const $count_r6: any = ctx_r1.$count;
    const ɵ$count_1_r8: any = ctx_r1.$count;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate5(
      '',
      $index_r4,
      ' ',
      ɵ$index_1_r5 === 0,
      ' ',
      $count_r6,
      ' ',
      ɵ$index_1_r5 === ɵ$count_1_r8 - 1,
      ' ',
      ɵ$index_1_r5 % 2 !== 0,
    );
  }
}
function ForCtxCmp_For_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵconditionalCreate(0, ForCtxCmp_For_1_Conditional_0_Template, 2, 5, 'span');
  }
  if (rf & 2) {
    const ctx_r6: any = i0.ɵɵnextContext();
    i0.ɵɵconditional(ctx_r6.show ? 0 : -1);
  }
}

// `@for` context variables ($index, $first, $count, ...) read from a nested `@if` view must be
// resolved through nextContext() in both update blocks and listeners.
export class ForCtxCmp {
  items: any[] = [];
  show = true;
  pick(...args: any[]) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ForCtxCmp, never> = function ForCtxCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ForCtxCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ForCtxCmp,
    'for-ctx-cmp',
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
      type: ForCtxCmp,
      selectors: [['for-ctx-cmp']],
      decls: 2,
      vars: 0,
      consts: [[3, 'click']],
      template: function ForCtxCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵrepeaterCreate(
            0,
            ForCtxCmp_For_1_Template,
            1,
            1,
            null,
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
        }
        if (rf & 2) {
          i0.ɵɵrepeater(ctx.items);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ForCtxCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'for-ctx-cmp',
                template: `
    @for (item of items; track item; let i = $index, odd = $odd) {
      @if (show) {
        <span (click)="pick(item, $index, $count, i)">{{ $index }} {{ $first }} {{ $count }} {{ $last }} {{ odd }}</span>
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
    i0.ɵsetClassDebugInfo(ForCtxCmp, {
      className: 'ForCtxCmp',
      filePath: 'for_ctx.ts',
      lineNumber: 15,
    });
})();

```