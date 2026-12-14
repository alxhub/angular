# /out/params.component.ngtypecheck.ts
```ts
/**
 * TCB for /params.component.ts
 * @generated
 */

import * as i0 from './params.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ParamsComponent) {
  if (true) {
    if (this.s /*106,107*/ /*106,107*/ === ';' /*112,115*/ /*106,115*/) {
    }
    var _t1 /*149,154*/ =
      this.s /*133,134*/ /*133,134*/ === 'a)b' /*139,144*/ /*133,144*/; /*149,154*/
    if (this.s /*133,134*/ /*133,134*/ === 'a)b' /*139,144*/ /*133,144*/ && _t1) {
      '' + _t1 /*160,165*/;
    }
    for (const _t2 /*180,185*/ of this.items /*192,197*/ /*192,197*/! /*192,197*/) {
      var _t3 /*218,219*/ = null! as number; /*T:VAE*/ /*218,228*/
      var _t4 /*230,234*/ = null! as boolean; /*T:VAE*/ /*230,242*/
      '' + _t3 /*248,249*/ + _t4 /*255,259*/ + _t2 /*265,269*/.id /*270,272*/ /*265,272*/;
      _t2 /*205,209*/.id /*210,212*/ /*205,212*/;
    }
    for (const _t5 /*287,293*/ of this.entries /*297,304*/ /*297,304*/! /*297,304*/) {
      '' + _t5 /*323,328*/;
      _t5 /*312,317*/;
    }
    switch (this.s /*346,347*/ /*346,347*/) {
      case ';' /*358,361*/:
        break;
      default:
        break;
    }
  }
}

```

# /out/params.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _forTrack0 = ($index: number, $item: any): any => $item.id;
function ParamsComponent_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'semi');
  }
}
function ParamsComponent_Conditional_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    i0.ɵɵtextInterpolate(ctx);
  }
}
function ParamsComponent_For_3_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    const ɵ$index_5_r2: any = ctx.$index;
    const ɵ$count_5_r3: any = ctx.$count;
    i0.ɵɵtextInterpolate3('', ɵ$index_5_r2, '', ɵ$index_5_r2 === ɵ$count_5_r3 - 1, '', item_r1.id);
  }
}
function ParamsComponent_For_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const entry_r4: any = ctx.$implicit;
    i0.ɵɵtextInterpolate(entry_r4);
  }
}
function ParamsComponent_Case_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'semi');
  }
}
function ParamsComponent_Case_7_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'other');
  }
}

export class ParamsComponent {
  s = ';';
  items = [{ id: 1 }];
  entries = ['x'];
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ParamsComponent, never> = function ParamsComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ParamsComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ParamsComponent,
    'app-params',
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
      type: ParamsComponent,
      selectors: [['app-params']],
      decls: 8,
      vars: 3,
      template: function ParamsComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, ParamsComponent_Conditional_0_Template, 1, 0);
          i0.ɵɵconditionalCreate(1, ParamsComponent_Conditional_1_Template, 1, 1);
          i0.ɵɵrepeaterCreate(2, ParamsComponent_For_3_Template, 1, 3, null, null, _forTrack0);
          i0.ɵɵrepeaterCreate(
            4,
            ParamsComponent_For_5_Template,
            1,
            1,
            null,
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
          i0.ɵɵconditionalCreate(6, ParamsComponent_Case_6_Template, 1, 0)(
            7,
            ParamsComponent_Case_7_Template,
            1,
            0,
          );
        }
        if (rf & 2) {
          let tmp_1_0;
          let tmp_4_0;
          i0.ɵɵconditional(ctx.s === ';' ? 0 : -1);
          i0.ɵɵadvance();
          i0.ɵɵconditional((tmp_1_0 = ctx.s === 'a)b') ? 1 : -1, tmp_1_0);
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
          i0.ɵɵadvance(2);
          i0.ɵɵrepeater(ctx.entries);
          i0.ɵɵadvance(2);
          i0.ɵɵconditional((tmp_4_0 = ctx.s) === ';' ? 6 : 7);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ParamsComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-params',
                template: `
    @if (s === ';') {semi}
    @if (s === 'a)b'; as value) {{{ value }}}
    @for (item
    of items; track item.id; let i = $index, last = $last) {{{ i }}{{ last }}{{ item.id }}}
    @for ((entry of entries);track entry) {{{ entry }}}
    @switch (s) { @case (';') {semi} @default {other} }
  `,
                standalone: true,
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
    i0.ɵsetClassDebugInfo(ParamsComponent, {
      className: 'ParamsComponent',
      filePath: 'params.component.ts',
      lineNumber: 15,
    });
})();

```