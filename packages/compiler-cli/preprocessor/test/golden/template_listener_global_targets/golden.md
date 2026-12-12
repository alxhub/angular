# /out/targets.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function TargetsComponent_ng_template_1_Template(rf: number, ctx: any): any {}
function TargetsComponent_Conditional_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵelementStart(0, 'span', 2);
    i0.ɵɵlistener(
      'keyup',
      function TargetsComponent_Conditional_2_Template_span_keyup_0_listener($event: any): any {
        i0.ɵɵrestoreView(_r1);
        const ctx_r1: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r1.onKey($event));
      },
      i0.ɵɵresolveDocument,
    );
    i0.ɵɵelementEnd();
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
          i0.ɵɵelementStart(0, 'div', 0);
          i0.ɵɵlistener(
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
          i0.ɵɵelementEnd();
          i0.ɵɵtemplate(1, TargetsComponent_ng_template_1_Template, 0, 0, 'ng-template', 1);
          i0.ɵɵlistener(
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