# /out/ref_branches.ngtypecheck.ts
```ts
/**
 * TCB for /ref_branches.ts
 * @generated
 */

import * as i0 from './ref_branches';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.RefBranchesCmp) {
  if (true) {
    if (this.cond /*231,235*/ /*231,235*/) {
      var _t1 /*245,284*/ = document.createElement('input'); /*245,284*/ /*245,284*/
      var _t2 /*253,256*/ = _t1; /*252,256*/
      _t1.addEventListener(/*258,263*/ 'keyup', ($event /*T:EP*/): any => {
        if (this.cond /*231,235*/ /*D:ignore*/ /*231,235*/) {
          i1.ɵassertType<typeof _t1>($event.target);
          this.log(/*266,269*/ _t2 /*270,273*/.value /*274,279*/ /*270,279*/) /*266,280*/;
        }
      }) /*257,281*/;
      '' + _t2 /*270,273*/ /*288,291*/.value /*292,297*/ /*288,297*/;
    } else {
      var _t3 /*321,360*/ = document.createElement('input'); /*321,360*/ /*321,360*/
      var _t4 /*329,332*/ = _t3; /*328,332*/
      _t3.addEventListener(/*334,339*/ 'keyup', ($event /*T:EP*/): any => {
        if (!(this.cond /*231,235*/ /*D:ignore*/ /*231,235*/)) {
          i1.ɵassertType<typeof _t3>($event.target);
          this.log(/*342,345*/ _t4 /*346,349*/.value /*350,355*/ /*346,355*/) /*342,356*/;
        }
      }) /*333,357*/;
      '' + _t4 /*346,349*/ /*364,367*/.value /*368,373*/ /*364,373*/;
    }
  }
}

/*tcb2*/
function _tcb2(this: i0.RefBeforeDeclCmp) {
  if (true) {
    var _t1 /*585,612*/ = document.createElement('button'); /*585,612*/ /*585,612*/
    var _t3 = null! as any; /*T:VAE*/
    var _t2 /*649,652*/ = _t3 as any as i1.TemplateRef<any>; /*648,652*/
    _t1.addEventListener(/*594,599*/ 'click', ($event /*T:EP*/): any => {
      this.use(/*602,605*/ _t2 /*606,609*/) /*602,610*/;
    }) /*593,611*/;
    '' + _t2 /*615,618*/;
  }
}

```

# /out/ref_branches.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function RefBranchesCmp_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'input', 1, 0);
    i0.ɵɵdomListener(
      'keyup',
      function RefBranchesCmp_Conditional_0_Template_input_keyup_0_listener(): any {
        i0.ɵɵrestoreView(_r1);
        const box_r2: any = i0.ɵɵreference(1);
        const ctx_r2: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r2.log(box_r2.value));
      },
    );
    i0.ɵɵdomElementEnd();
    i0.ɵɵtext(2);
  }
  if (rf & 2) {
    const box_r2: any = i0.ɵɵreference(1);
    i0.ɵɵadvance(2);
    i0.ɵɵtextInterpolate1(' ', box_r2.value, ' ');
  }
}
function RefBranchesCmp_Conditional_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r4: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'input', 1, 0);
    i0.ɵɵdomListener(
      'keyup',
      function RefBranchesCmp_Conditional_1_Template_input_keyup_0_listener(): any {
        i0.ɵɵrestoreView(_r4);
        const box_r5: any = i0.ɵɵreference(1);
        const ctx_r2: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r2.log(box_r5.value));
      },
    );
    i0.ɵɵdomElementEnd();
    i0.ɵɵtext(2);
  }
  if (rf & 2) {
    const box_r5: any = i0.ɵɵreference(1);
    i0.ɵɵadvance(2);
    i0.ɵɵtextInterpolate1(' ', box_r5.value, ' ');
  }
}
function RefBeforeDeclCmp_ng_template_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'content');
  }
}

// The same local reference name declared in sibling `@if`/`@else` views resolves to the reference
// in its own view.
export class RefBranchesCmp {
  cond = true;
  log(v: any) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<RefBranchesCmp, never> = function RefBranchesCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || RefBranchesCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    RefBranchesCmp,
    'ref-branches-cmp',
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
      type: RefBranchesCmp,
      selectors: [['ref-branches-cmp']],
      decls: 2,
      vars: 1,
      consts: [
        ['box', ''],
        [3, 'keyup'],
      ],
      template: function RefBranchesCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, RefBranchesCmp_Conditional_0_Template, 3, 1)(
            1,
            RefBranchesCmp_Conditional_1_Template,
            3,
            1,
          );
        }
        if (rf & 2) {
          i0.ɵɵconditional(ctx.cond ? 0 : 1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        RefBranchesCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'ref-branches-cmp',
                template: `
    @if (cond) {
      <input #box (keyup)="log(box.value)" /> {{ box.value }}
    } @else {
      <input #box (keyup)="log(box.value)" /> {{ box.value }}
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
    i0.ɵsetClassDebugInfo(RefBranchesCmp, {
      className: 'RefBranchesCmp',
      filePath: 'ref_branches.ts',
      lineNumber: 15,
    });
})();

// A local reference used before the element that declares it.
export class RefBeforeDeclCmp {
  use(v: any) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<RefBeforeDeclCmp, never> = function RefBeforeDeclCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || RefBeforeDeclCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    RefBeforeDeclCmp,
    'ref-before-decl-cmp',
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
      type: RefBeforeDeclCmp,
      selectors: [['ref-before-decl-cmp']],
      decls: 4,
      vars: 1,
      consts: [
        ['tpl', ''],
        [3, 'click'],
      ],
      template: function RefBeforeDeclCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          const _r1: any = i0.ɵɵgetCurrentView();
          i0.ɵɵdomElementStart(0, 'button', 1);
          i0.ɵɵdomListener(
            'click',
            function RefBeforeDeclCmp_Template_button_click_0_listener(): any {
              i0.ɵɵrestoreView(_r1);
              const tpl_r2: any = i0.ɵɵreference(3);
              return i0.ɵɵresetView(ctx.use(tpl_r2));
            },
          );
          i0.ɵɵtext(1);
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomTemplate(
            2,
            RefBeforeDeclCmp_ng_template_2_Template,
            1,
            0,
            'ng-template',
            null,
            0,
            i0.ɵɵtemplateRefExtractor,
          );
        }
        if (rf & 2) {
          const tpl_r2: any = i0.ɵɵreference(3);
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate(tpl_r2);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        RefBeforeDeclCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'ref-before-decl-cmp',
                template: `
    <button (click)="use(tpl)">{{ tpl }}</button>
    <ng-template #tpl>content</ng-template>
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
    i0.ɵsetClassDebugInfo(RefBeforeDeclCmp, {
      className: 'RefBeforeDeclCmp',
      filePath: 'ref_branches.ts',
      lineNumber: 28,
    });
})();

```