# /out/optimize.ngtypecheck.ts
```ts
/**
 * TCB for /optimize.ts
 * @generated
 */

import * as i0 from './optimize';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.InlineCmp) {
  if (true) {
    var _t1 = null! as any; /*T:VAE*/
    {
      var _t2 /*287,288*/ = _t1.$implicit; /*283,288*/
      var _t3 /*293,294*/ = _t1.bee /*296,299*/; /*289,300*/
      var _t4 /*305,311*/ = _t1.u /*313,314*/; /*301,315*/
      '' + _t2 /*326,327*/ + _t3 /*334,335*/ + _t3 /*342,343*/;
    }
  }
}

/*tcb2*/
function _tcb2(this: i0.FenceCmp) {
  if (true) {
    for (const _t1 /*463,467*/ of this.items /*471,476*/ /*471,476*/! /*471,476*/) {
      var _t2 /*493,493*/ = null! as number; /*T:VAE*/ /*493,493*/
      if (_t1 /*505,509*/.show /*510,514*/ /*505,514*/) {
        var _t3 /*526,578*/ = document.createElement('button'); /*526,578*/ /*526,578*/
        _t3.addEventListener(/*535,540*/ 'click', ($event /*T:EP*/): any => {
          if (_t1 /*505,509*/.show /*510,514*/ /*D:ignore*/ /*505,514*/) {
            (this.first(/*543,548*/ _t1 /*549,553*/) /*543,554*/,
              this.second(/*556,562*/ _t2 /*563,569*/, _t1 /*571,575*/)) /*556,576*/ /*543,576*/;
          }
        }) /*534,577*/;
        '' + _t1 /*581,585*/.name /*586,590*/ /*581,590*/;
        var _t4 /*611,637*/ = document.createElement('button'); /*611,637*/ /*611,637*/
        _t4.addEventListener(/*620,625*/ 'click', ($event /*T:EP*/): any => {
          if (_t1 /*505,509*/.show /*510,514*/ /*D:ignore*/ /*505,514*/) {
            this
              .other /*628,633*/
              () /*628,635*/;
          }
        }) /*619,636*/;
      }
      _t2 /*484,490*/;
    }
  }
}

/*tcb3*/
function _tcb3(this: i0.AlwaysInlineCmp) {
  if (true) {
    var _t1 /*856,857*/ = this.value /*846,851*/ /*846,851*/; /*856,857*/
    if (this.value /*846,851*/ /*846,851*/ && _t1) {
      '' + _t1 /*870,871*/ + _t1 /*878,879*/;
      var _t2 /*889,914*/ = document.createElement('button'); /*889,914*/ /*889,914*/
      _t2.addEventListener(/*898,903*/ 'click', ($event /*T:EP*/): any => {
        if (this.value /*846,851*/ /*846,851*/ && _t1 /*D:ignore*/) {
          this.use(/*906,909*/ _t1 /*910,911*/) /*906,912*/;
        }
      }) /*897,913*/;
    }
    for (const _t3 /*940,944*/ of this.items /*948,953*/ /*948,953*/! /*948,953*/) {
      var _t4 /*971,972*/ = null! as boolean; /*T:VAE*/ /*971,980*/
      var _t5 /*983,983*/ = null! as boolean; /*T:VAE*/ /*983,983*/
      '' + _t4 /*993,994*/ + _t5 /*1001,1005*/;
      _t3 /*961,965*/;
    }
  }
}

/*tcb4*/
function _tcb4(this: i0.LetFenceCmp) {
  if (true) {
    const _t1 /*1174,1175*/ = this
      .compute /*1178,1185*/
      () /*1178,1187*/; /*1169,1188*/
    const _t2 /*1198,1199*/ = _t1 /*1202,1203*/ + 1 /*1206,1207*/ /*1202,1207*/; /*1193,1208*/
    if (this.show /*1218,1222*/ /*1218,1222*/) {
      var _t3 /*1232,1260*/ = document.createElement('button'); /*1232,1260*/ /*1232,1260*/
      _t3.addEventListener(/*1241,1246*/ 'click', ($event /*T:EP*/): any => {
        if (this.show /*1218,1222*/ /*D:ignore*/ /*1218,1222*/) {
          this.use(/*1249,1252*/ _t1 /*1253,1254*/, _t2 /*1256,1257*/) /*1249,1258*/;
        }
      }) /*1240,1259*/;
      '' + _t2 /*1263,1264*/;
    }
    '' + _t1 /*1296,1297*/;
  }
}

```

# /out/optimize.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function InlineCmp_ng_template_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const a_r1: any = ctx.$implicit;
    const b_r2: any = ctx.bee;
    i0.ɵɵtextInterpolate3(' ', a_r1, ' ', b_r2, ' ', b_r2, ' ');
  }
}
function FenceCmp_For_1_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'button', 0);
    i0.ɵɵdomListener(
      'click',
      function FenceCmp_For_1_Conditional_0_Template_button_click_0_listener(): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r1: any = i0.ɵɵnextContext();
        const item_r3: any = ctx_r1.$implicit;
        const $index_r4: any = ctx_r1.$index;
        const ctx_r4: any = i0.ɵɵnextContext();
        ctx_r4.first(item_r3);
        return i0.ɵɵresetView(ctx_r4.second($index_r4, item_r3));
      },
    );
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
    i0.ɵɵdomElementStart(2, 'button', 0);
    i0.ɵɵdomListener(
      'click',
      function FenceCmp_For_1_Conditional_0_Template_button_click_2_listener(): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r4: any = i0.ɵɵnextContext(2);
        return i0.ɵɵresetView(ctx_r4.other());
      },
    );
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const item_r3: any = i0.ɵɵnextContext().$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r3.name);
  }
}
function FenceCmp_For_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵconditionalCreate(0, FenceCmp_For_1_Conditional_0_Template, 3, 1);
  }
  if (rf & 2) {
    const item_r3: any = ctx.$implicit;
    i0.ɵɵconditional(item_r3.show ? 0 : -1);
  }
}
function AlwaysInlineCmp_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵtext(0);
    i0.ɵɵdomElementStart(1, 'button', 0);
    i0.ɵɵdomListener(
      'click',
      function AlwaysInlineCmp_Conditional_0_Template_button_click_1_listener(): any {
        const v_r2: any = i0.ɵɵrestoreView(_r1);
        const ctx_r2: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r2.use(v_r2));
      },
    );
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const v_r2: any = ctx;
    i0.ɵɵtextInterpolate2(' ', v_r2, ' ', v_r2, ' ');
  }
}
function AlwaysInlineCmp_For_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const ɵ$index_5_r4: any = ctx.$index;
    i0.ɵɵtextInterpolate2(' ', ɵ$index_5_r4 % 2 === 0, ' ', ɵ$index_5_r4 % 2 !== 0, ' ');
  }
}
function LetFenceCmp_Conditional_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'button', 0);
    i0.ɵɵdomListener(
      'click',
      function LetFenceCmp_Conditional_2_Template_button_click_0_listener(): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r1: any = i0.ɵɵnextContext();
        const a_r3: any = i0.ɵɵreadContextLet(0);
        const b_r4: any = i0.ɵɵreadContextLet(1);
        return i0.ɵɵresetView(ctx_r1.use(a_r3, b_r4));
      },
    );
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    i0.ɵɵnextContext();
    const b_r4: any = i0.ɵɵreadContextLet(1);
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(b_r4);
  }
}

// variable_optimization.ts: single-use variables are inlined, unused ones removed, and fences
// (restoreView/nextContext/side effects) prevent reordering across them.
export class InlineCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<InlineCmp, never> = function InlineCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || InlineCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    InlineCmp,
    'inline-cmp',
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
      type: InlineCmp,
      selectors: [['inline-cmp']],
      decls: 1,
      vars: 0,
      template: function InlineCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomTemplate(0, InlineCmp_ng_template_0_Template, 1, 3, 'ng-template');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        InlineCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'inline-cmp',
                template: `
    <ng-template let-a let-b="bee" let-unused="u">
      {{ a }} {{ b }} {{ b }}
    </ng-template>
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
    i0.ɵsetClassDebugInfo(InlineCmp, {
      className: 'InlineCmp',
      filePath: 'optimize.ts',
      lineNumber: 13,
    });
})();

export class FenceCmp {
  items: any[] = [];
  first(x: any) {}
  second(...args: any[]) {}
  other() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<FenceCmp, never> = function FenceCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || FenceCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    FenceCmp,
    'fence-cmp',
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
      type: FenceCmp,
      selectors: [['fence-cmp']],
      decls: 2,
      vars: 0,
      consts: [[3, 'click']],
      template: function FenceCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵrepeaterCreate(
            0,
            FenceCmp_For_1_Template,
            1,
            1,
            null,
            null,
            i0.ɵɵrepeaterTrackByIndex,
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
        FenceCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'fence-cmp',
                template: `
    @for (item of items; track $index) {
      @if (item.show) {
        <button (click)="first(item); second($index, item)">{{ item.name }}</button>
        <button (click)="other()"></button>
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
    i0.ɵsetClassDebugInfo(FenceCmp, {
      className: 'FenceCmp',
      filePath: 'optimize.ts',
      lineNumber: 26,
    });
})();

export class AlwaysInlineCmp {
  value: any;
  items: any[] = [];
  use(v: any) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AlwaysInlineCmp, never> = function AlwaysInlineCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AlwaysInlineCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AlwaysInlineCmp,
    'always-inline-cmp',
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
      type: AlwaysInlineCmp,
      selectors: [['always-inline-cmp']],
      decls: 3,
      vars: 1,
      consts: [[3, 'click']],
      template: function AlwaysInlineCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, AlwaysInlineCmp_Conditional_0_Template, 2, 2);
          i0.ɵɵrepeaterCreate(
            1,
            AlwaysInlineCmp_For_2_Template,
            1,
            2,
            null,
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
        }
        if (rf & 2) {
          let tmp_0_0;
          i0.ɵɵconditional((tmp_0_0 = ctx.value) ? 0 : -1, tmp_0_0);
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AlwaysInlineCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'always-inline-cmp',
                template: `
    @if (value; as v) {
      {{ v }} {{ v }}
      <button (click)="use(v)"></button>
    }
    @for (item of items; track item; let e = $even) {
      {{ e }} {{ $odd }}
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
    i0.ɵsetClassDebugInfo(AlwaysInlineCmp, {
      className: 'AlwaysInlineCmp',
      filePath: 'optimize.ts',
      lineNumber: 45,
    });
})();

export class LetFenceCmp {
  show = true;
  compute() {
    return 1;
  }
  use(...args: any[]) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LetFenceCmp, never> = function LetFenceCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LetFenceCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    LetFenceCmp,
    'let-fence-cmp',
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
      type: LetFenceCmp,
      selectors: [['let-fence-cmp']],
      decls: 5,
      vars: 4,
      consts: [[3, 'click']],
      template: function LetFenceCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdeclareLet(0)(1);
          i0.ɵɵconditionalCreate(2, LetFenceCmp_Conditional_2_Template, 2, 1, 'button');
          i0.ɵɵdomElementStart(3, 'span');
          i0.ɵɵtext(4);
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          const a_r5: any = i0.ɵɵstoreLet(ctx.compute());
          i0.ɵɵadvance();
          i0.ɵɵstoreLet(a_r5 + 1);
          i0.ɵɵadvance();
          i0.ɵɵconditional(ctx.show ? 2 : -1);
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate(a_r5);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LetFenceCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'let-fence-cmp',
                template: `
    @let a = compute();
    @let b = a + 1;
    @if (show) {
      <button (click)="use(a, b)">{{ b }}</button>
    }
    <span>{{ a }}</span>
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
    i0.ɵsetClassDebugInfo(LetFenceCmp, {
      className: 'LetFenceCmp',
      filePath: 'optimize.ts',
      lineNumber: 62,
    });
})();

```