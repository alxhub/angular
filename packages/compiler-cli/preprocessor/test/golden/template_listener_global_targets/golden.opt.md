# /out/targets.component.ngtypecheck.ts
```ts
/**
 * TCB for /targets.component.ts
 * @generated
 */

import * as i0 from './targets.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TargetsComponent) {
  if (true) {
    window.addEventListener(/*108,121*/ 'resize', ($event /*T:EP*/): any => {
      this.onResize(/*124,132*/ $event /*133,139*/) /*124,140*/;
    }) /*107,141*/;
    document.addEventListener(/*143,157*/ 'click', ($event /*T:EP*/): any => {
      this
        .onClick /*160,167*/
        () /*160,169*/;
    }) /*142,170*/;
    var _t1 /*102,202*/ = document.createElement('div'); /*102,202*/ /*102,202*/
    _t1.addEventListener(/*172,184*/ 'keydown', ($event /*T:EP*/): any => {
      this.onKey(/*187,192*/ $event /*193,199*/) /*187,200*/;
    }) /*171,201*/;
    if (this.show /*279,283*/ /*279,283*/) {
      document.addEventListener(/*300,314*/ 'keyup', ($event /*T:EP*/): any => {
        if (this.show /*279,283*/ /*D:ignore*/ /*279,283*/) {
          this.onKey(/*317,322*/ $event /*323,329*/) /*317,330*/;
        }
      }) /*299,331*/;
    }
  }
}

```

# /out/targets.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function TargetsComponent_ng_template_1_Template(rf: number, ctx: any): any {}
function TargetsComponent_Conditional_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'span', 2);
    i0.ɵɵdomListener(
      'keyup',
      function TargetsComponent_Conditional_2_Template_span_keyup_0_listener($event: any): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r1: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r1.onKey($event));
      },
      i0.ɵɵresolveDocument,
    );
    i0.ɵɵdomElementEnd();
  }
}

export class TargetsComponent {
  show = true;
  onResize(event: unknown) {}
  onClick() {}
  onKey(event: unknown) {}
  onScroll() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TargetsComponent, never> = function TargetsComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TargetsComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TargetsComponent,
    'app-targets',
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
      type: TargetsComponent,
      selectors: [['app-targets']],
      decls: 3,
      vars: 1,
      consts: [
        [3, 'resize', 'click', 'keydown'],
        [3, 'scroll'],
        [3, 'keyup'],
      ],
      template: function TargetsComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div', 0);
          i0.ɵɵdomListener(
            'resize',
            function TargetsComponent_Template_div_resize_0_listener($event: any): any {
              return ctx.onResize($event);
            },
            i0.ɵɵresolveWindow,
          )(
            'click',
            function TargetsComponent_Template_div_click_0_listener(): any {
              return ctx.onClick();
            },
            i0.ɵɵresolveDocument,
          )(
            'keydown',
            function TargetsComponent_Template_div_keydown_0_listener($event: any): any {
              return ctx.onKey($event);
            },
            i0.ɵɵresolveBody,
          );
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomTemplate(1, TargetsComponent_ng_template_1_Template, 0, 0, 'ng-template', 1);
          i0.ɵɵdomListener(
            'scroll',
            function TargetsComponent_Template_ng_template_scroll_1_listener(): any {
              return ctx.onScroll();
            },
            i0.ɵɵresolveWindow,
          );
          i0.ɵɵconditionalCreate(2, TargetsComponent_Conditional_2_Template, 1, 0, 'span');
        }
        if (rf & 2) {
          i0.ɵɵadvance(2);
          i0.ɵɵconditional(ctx.show ? 2 : -1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TargetsComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-targets',
                template: `
    <div (window:resize)="onResize($event)" (document:click)="onClick()" (body:keydown)="onKey($event)"></div>
    <ng-template (window:scroll)="onScroll()"></ng-template>
    @if (show) {
      <span (document:keyup)="onKey($event)"></span>
    }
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
    i0.ɵsetClassDebugInfo(TargetsComponent, {
      className: 'TargetsComponent',
      filePath: 'targets.component.ts',
      lineNumber: 14,
    });
})();

```