# /out/let_refs.ngtypecheck.ts
```ts
/**
 * TCB for /let_refs.ts
 * @generated
 */

import * as i0 from './let_refs';
import * as i1 from '@angular/core';

var _pipe1 = null! as i0.DoublePipe;

/*tcb1*/
function _tcb1(this: i0.LetRefsCmp) {
  if (true) {
    const _t1 /*412,418*/ = this
      .compute /*421,428*/
      () /*421,430*/; /*407,431*/
    const _t2 /*441,446*/ = _pipe1.transform(
      /*457,463*/ this.value /*449,454*/ /*449,454*/,
    ) /*449,463*/; /*436,464*/
    const _t3 /*474,488*/ =
      this.value /*491,496*/ /*491,496*/ + 1 /*499,500*/ /*491,500*/; /*469,501*/
    var _t7 /*506,521*/ = document.createElement('input'); /*506,521*/ /*506,521*/
    var _t6 /*514,518*/ = _t7; /*513,518*/
    if (this.show /*531,535*/ /*531,535*/) {
      for (const _t4 /*551,555*/ of this.items /*559,564*/ /*559,564*/! /*559,564*/) {
        var _t5 /*588,659*/ = document.createElement('button'); /*588,659*/ /*588,659*/
        var _t8 /*579,579*/ = null! as number; /*T:VAE*/ /*579,579*/
        _t5.addEventListener(/*597,602*/ 'click', ($event /*T:EP*/): any => {
          if (this.show /*531,535*/ /*D:ignore*/ /*531,535*/) {
            this.use(
              /*605,608*/ _t4 /*609,613*/,
              _t2 /*615,620*/,
              _t3 /*622,636*/,
              _t6 /*638,642*/.value /*643,648*/ /*638,648*/,
              _t8 /*650,656*/,
            ); /*605,657*/
          }
        }); /*596,658*/
        '' +
          _t2 /*673,678*/ +
          _t6 /*638,642*/ /*685,689*/.value /*690,695*/ /*685,695*/ +
          _t4 /*702,706*/;
        var _t9 = null! as any; /*T:VAE*/
        {
          var _t10 /*760,761*/ = _t9.$implicit; /*756,761*/
          '' + _t10 /*765,766*/ + _t4 /*773,777*/ + _t2 /*784,789*/;
        }
        var _t11 /*750,755*/ = _t9 as any as i1.TemplateRef<any>; /*749,755*/
        '' + _t11 /*824,829*/;
        _t4; /*572,576*/
      }
    }
    switch (this.mode /*867,871*/ /*867,871*/) {
      case 'a' /*888,891*/:
        const _t12 /*908,915*/ =
          this.value /*918,923*/ /*918,923*/ * 3 /*926,927*/ /*918,927*/; /*903,928*/
        var _t13 /*937,966*/ = document.createElement('span'); /*937,966*/ /*937,966*/
        _t13.addEventListener(/*944,949*/ 'click', ($event /*T:EP*/): any => {
          if (this.mode /*867,871*/ /*867,871*/ === 'a' /*D:ignore*/ /*888,891*/) {
            this.use(/*952,955*/ _t12 /*956,963*/); /*952,964*/
          }
        }); /*943,965*/
        '' + _t12 /*969,976*/;
        break;
      default:
        '' + _t2 /*1023,1028*/;
        break;
    }
  }
}

/* Diagnostics:
 - (407, 431) @let unused is declared but its value is never read. Find more at https://angular.dev/extended-diagnostics/NG8112
*/

```

# /out/let_refs.ts
```ts
import { Component, Pipe } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function LetRefsCmp_Conditional_5_For_1_ng_template_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const x_r9: any = ctx.$implicit;
    const item_r3: any = i0.ɵɵnextContext().$implicit;
    i0.ɵɵnextContext(2);
    const piped_r7: any = i0.ɵɵreadContextLet(0);
    i0.ɵɵtextInterpolate3('', x_r9, ' ', item_r3, ' ', piped_r7);
  }
}
function LetRefsCmp_Conditional_5_For_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'button', 2);
    i0.ɵɵdomListener(
      'click',
      function LetRefsCmp_Conditional_5_For_1_Template_button_click_0_listener(): any {
        const ctx_r1: any = i0.ɵɵrestoreView(_r1);
        const item_r3: any = ctx_r1.$implicit;
        const $index_r4: any = ctx_r1.$index;
        const ctx_r4: any = i0.ɵɵnextContext(2);
        const name_r6: any = i0.ɵɵreference(4);
        const piped_r7: any = i0.ɵɵreadContextLet(0);
        const onlyInListener_r8: any = i0.ɵɵreadContextLet(2);
        return i0.ɵɵresetView(
          ctx_r4.use(item_r3, piped_r7, onlyInListener_r8, name_r6.value, $index_r4),
        );
      },
    );
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
    i0.ɵɵdomTemplate(
      2,
      LetRefsCmp_Conditional_5_For_1_ng_template_2_Template,
      1,
      3,
      'ng-template',
      null,
      1,
      i0.ɵɵtemplateRefExtractor,
    );
    i0.ɵɵdomElementStart(4, 'span');
    i0.ɵɵtext(5);
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const item_r3: any = ctx.$implicit;
    const inner_r10: any = i0.ɵɵreference(3);
    i0.ɵɵnextContext(2);
    const name_r6: any = i0.ɵɵreference(4);
    const piped_r7: any = i0.ɵɵreadContextLet(0);
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate3(' ', piped_r7, ' ', name_r6.value, ' ', item_r3, ' ');
    i0.ɵɵadvance(4);
    i0.ɵɵtextInterpolate(inner_r10);
  }
}
function LetRefsCmp_Conditional_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵrepeaterCreate(
      0,
      LetRefsCmp_Conditional_5_For_1_Template,
      6,
      4,
      null,
      null,
      i0.ɵɵrepeaterTrackByIdentity,
    );
  }
  if (rf & 2) {
    const ctx_r4: any = i0.ɵɵnextContext();
    i0.ɵɵrepeater(ctx_r4.items);
  }
}
function LetRefsCmp_Case_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r11: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdeclareLet(0);
    i0.ɵɵdomElementStart(1, 'span', 2);
    i0.ɵɵdomListener('click', function LetRefsCmp_Case_6_Template_span_click_1_listener(): any {
      i0.ɵɵrestoreView(_r11);
      const caseLet_r12: any = i0.ɵɵreadContextLet(0);
      const ctx_r4: any = i0.ɵɵnextContext();
      return i0.ɵɵresetView(ctx_r4.use(caseLet_r12));
    });
    i0.ɵɵtext(2);
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const caseLet_r13: any = i0.ɵɵstoreLet(i0.ɵɵnextContext().value * 3);
    i0.ɵɵadvance(2);
    i0.ɵɵtextInterpolate(caseLet_r13);
  }
}
function LetRefsCmp_Case_7_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    i0.ɵɵnextContext();
    const piped_r7: any = i0.ɵɵreadContextLet(0);
    i0.ɵɵtextInterpolate1(' ', piped_r7, ' ');
  }
}

export class DoublePipe {
  transform(v: number) {
    return v * 2;
  }
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DoublePipe, never> = function DoublePipe_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DoublePipe)();
  };
  // @ts-ignore
  static ɵpipe: i0.ɵɵPipeDeclaration<DoublePipe, 'double', true> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefinePipe({ name: 'double', type: DoublePipe, pure: true });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(DoublePipe, [{ type: Pipe, args: [{ name: 'double' }] }], null, null);
  }
}

// `@let` declarations and local references read from nested views and listeners
// (upstream generate_local_let_references.ts, local_refs.ts, store_let_optimization.ts).
export class LetRefsCmp {
  value = 1;
  show = true;
  mode = 'a';
  items: number[] = [];
  compute() {
    return 1;
  }
  use(...args: any[]) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LetRefsCmp, never> = function LetRefsCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LetRefsCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    LetRefsCmp,
    'let-refs-cmp',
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
      type: LetRefsCmp,
      selectors: [['let-refs-cmp']],
      decls: 8,
      vars: 6,
      consts: [
        ['name', ''],
        ['inner', ''],
        [3, 'click'],
      ],
      template: function LetRefsCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdeclareLet(0);
          i0.ɵɵpipe(1, 'double');
          i0.ɵɵdeclareLet(2);
          i0.ɵɵdomElement(3, 'input', null, 0);
          i0.ɵɵconditionalCreate(5, LetRefsCmp_Conditional_5_Template, 2, 0);
          i0.ɵɵconditionalCreate(
            6,
            LetRefsCmp_Case_6_Template,
            3,
            2,
            'span',
          )(7, LetRefsCmp_Case_7_Template, 1, 1);
        }
        if (rf & 2) {
          let tmp_5_0;
          ctx.compute();
          i0.ɵɵstoreLet(i0.ɵɵpipeBind1(1, 2, ctx.value));
          i0.ɵɵadvance(2);
          i0.ɵɵstoreLet(ctx.value + 1);
          i0.ɵɵadvance(3);
          i0.ɵɵconditional(ctx.show ? 5 : -1);
          i0.ɵɵadvance();
          i0.ɵɵconditional((tmp_5_0 = ctx.mode) === 'a' ? 6 : 7);
        }
      },
      dependencies: [DoublePipe],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LetRefsCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'let-refs-cmp',
                imports: [DoublePipe],
                template: `
    @let unused = compute();
    @let piped = value | double;
    @let onlyInListener = value + 1;
    <input #name />
    @if (show) {
      @for (item of items; track item) {
        <button (click)="use(item, piped, onlyInListener, name.value, $index)">
          {{ piped }} {{ name.value }} {{ item }}
        </button>
        <ng-template #inner let-x>{{ x }} {{ item }} {{ piped }}</ng-template>
        <span>{{ inner }}</span>
      }
    }
    @switch (mode) {
      @case ('a') {
        @let caseLet = value * 3;
        <span (click)="use(caseLet)">{{ caseLet }}</span>
      }
      @default {
        {{ piped }}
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
    i0.ɵsetClassDebugInfo(LetRefsCmp, {
      className: 'LetRefsCmp',
      filePath: 'let_refs.ts',
      lineNumber: 40,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/let_refs.ts",
      "category": "warning",
      "code": 8112,
      "messageText": "@let unused is declared but its value is never read. Find more at https://angular.dev/extended-diagnostics/NG8112",
      "span": {
        "start": 407,
        "end": 431
      }
    }
  ]
}

```