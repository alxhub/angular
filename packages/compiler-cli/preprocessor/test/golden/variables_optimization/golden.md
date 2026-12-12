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
    i0.ɵɵelementStart(0, 'button', 0);
    i0.ɵɵlistener(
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
    i0.ɵɵelementEnd();
    i0.ɵɵelementStart(2, 'button', 0);
    i0.ɵɵlistener(
      'click',
      function FenceCmp_For_1_Conditional_0_Template_button_click_2_listener(): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r4: any = i0.ɵɵnextContext(2);
        return i0.ɵɵresetView(ctx_r4.other());
      },
    );
    i0.ɵɵelementEnd();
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
    i0.ɵɵelementStart(1, 'button', 0);
    i0.ɵɵlistener(
      'click',
      function AlwaysInlineCmp_Conditional_0_Template_button_click_1_listener(): any {
        const v_r2: any = i0.ɵɵrestoreView(_r1);
        const ctx_r2: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r2.use(v_r2));
      },
    );
    i0.ɵɵelementEnd();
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
    i0.ɵɵelementStart(0, 'button', 0);
    i0.ɵɵlistener(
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
    i0.ɵɵelementEnd();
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
          i0.ɵɵtemplate(0, InlineCmp_ng_template_0_Template, 1, 3, 'ng-template');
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
          i0.ɵɵelementStart(3, 'span');
          i0.ɵɵtext(4);
          i0.ɵɵelementEnd();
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