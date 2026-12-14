# /out/defer_control.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function DeferOrderCmp_Defer_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' main ');
  }
}
function DeferOrderCmp_DeferPlaceholder_3_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'span');
    i0.ɵɵtext(1, 'placeholder');
    i0.ɵɵelementEnd();
  }
}
function DeferOrderCmp_Defer_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' default idle ');
  }
}
function DeferOrderCmp_Defer_9_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' when only ');
  }
}

// Upstream ingestDeferBlock ingests hydrate, then main, then prefetch triggers, each in the fixed
// order idle, immediate, timer, hover, interaction, viewport, never, when; the default `idle`
// trigger is appended after all of them when there is no main trigger.
export class DeferOrderCmp {
  a = true;
  b = true;
  c = true;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DeferOrderCmp, never> = function DeferOrderCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DeferOrderCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    DeferOrderCmp,
    'defer-order-cmp',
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
      type: DeferOrderCmp,
      selectors: [['defer-order-cmp']],
      decls: 12,
      vars: 5,
      consts: [['btn', '']],
      template: function DeferOrderCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'button', null, 0);
          i0.ɵɵdomTemplate(2, DeferOrderCmp_Defer_2_Template, 1, 0)(
            3,
            DeferOrderCmp_DeferPlaceholder_3_Template,
            2,
            0,
          );
          i0.ɵɵenableIncrementalHydrationRuntime();
          i0.ɵɵdefer(4, 2, null, null, 3, null, null, null, null, 1);
          i0.ɵɵdeferOnIdle();
          i0.ɵɵdeferOnTimer(1000);
          i0.ɵɵdeferOnViewport(0, -1);
          i0.ɵɵdeferPrefetchOnImmediate();
          i0.ɵɵdeferPrefetchOnHover(0);
          i0.ɵɵdomTemplate(6, DeferOrderCmp_Defer_6_Template, 1, 0);
          i0.ɵɵdefer(7, 6);
          i0.ɵɵdeferPrefetchOnIdle();
          i0.ɵɵdeferOnIdle();
          i0.ɵɵdomTemplate(9, DeferOrderCmp_Defer_9_Template, 1, 0);
          i0.ɵɵdefer(10, 9, null, null, null, null, null, null, null, 1);
          i0.ɵɵdeferHydrateOnInteraction();
        }
        if (rf & 2) {
          i0.ɵɵadvance(4);
          i0.ɵɵdeferHydrateWhen(ctx.c);
          i0.ɵɵdeferWhen(ctx.b);
          i0.ɵɵdeferPrefetchWhen(ctx.a);
          i0.ɵɵadvance(3);
          i0.ɵɵdeferPrefetchWhen(ctx.a);
          i0.ɵɵadvance(3);
          i0.ɵɵdeferWhen(ctx.b);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DeferOrderCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'defer-order-cmp',
                template: `
    <button #btn></button>
    @defer (prefetch when a; when b; hydrate when c; on viewport, timer(1s), idle; prefetch on hover(btn), immediate) {
      main
    } @placeholder {
      <span>placeholder</span>
    }
    @defer (prefetch on idle; prefetch when a) {
      default idle
    }
    @defer (hydrate on interaction; when b) {
      when only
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
    i0.ɵsetClassDebugInfo(DeferOrderCmp, {
      className: 'DeferOrderCmp',
      filePath: 'defer_control.ts',
      lineNumber: 23,
    });
})();

// `ɵɵcontrol` ops use no variable slots (upstream ControlOp has no ConsumesVars trait).
export class ControlVarsCmp {
  field: any;
  title = '';
  value = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ControlVarsCmp, never> = function ControlVarsCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ControlVarsCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ControlVarsCmp,
    'control-vars-cmp',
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
      type: ControlVarsCmp,
      selectors: [['control-vars-cmp']],
      decls: 4,
      vars: 5,
      consts: [
        [3, 'formField', 'title'],
        [3, 'ngModel'],
      ],
      template: function ControlVarsCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'input', 0);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(1, 'input', 1);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'span');
          i0.ɵɵtext(3);
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵproperty('formField', ctx.field)('title', ctx.title);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate2('', ctx.title, ' ', ctx.value);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ControlVarsCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'control-vars-cmp',
                template: `
    <input [formField]="field" [title]="title" />
    <input [ngModel]="value" />
    <span>{{ title }} {{ value }}</span>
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
    i0.ɵsetClassDebugInfo(ControlVarsCmp, {
      className: 'ControlVarsCmp',
      filePath: 'defer_control.ts',
      lineNumber: 38,
    });
})();

```