# /out/precedence.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class PrecedenceComponent {
  a: any = null;
  b: any = 1;
  c: any = 2;
  d: any = 3;
  x: any;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<PrecedenceComponent, never> =
    function PrecedenceComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || PrecedenceComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    PrecedenceComponent,
    'app-precedence',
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
      type: PrecedenceComponent,
      selectors: [['app-precedence']],
      decls: 16,
      vars: 15,
      consts: [
        [3, 'title'],
        [3, 'click'],
      ],
      template: function PrecedenceComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'span', 0)(1, 'span', 0)(2, 'span', 0)(3, 'span', 0)(4, 'span', 0)(
            5,
            'span',
            0,
          )(6, 'span', 0)(7, 'span', 0)(8, 'span', 0)(9, 'span', 0)(10, 'span', 0)(11, 'span', 0)(
            12,
            'span',
            0,
          )(13, 'span', 0)(14, 'span', 0);
          i0.ɵɵelementStart(15, 'button', 1);
          i0.ɵɵlistener(
            'click',
            function PrecedenceComponent_Template_button_click_15_listener(): any {
              return (ctx.x = (ctx.a ?? ctx.b) && ctx.c);
            },
          );
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵproperty('title', (ctx.a ?? ctx.b) && ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a && (ctx.b ?? ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a || (ctx.b ?? ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ?? ctx.b) || ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ?? ctx.b) || ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ?? (ctx.b || ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ?? ctx.b ?? ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ?? ctx.b === ctx.c);
          i0.ɵɵadvance();
          // @ts-ignore
          i0.ɵɵproperty('title', ctx.a === ctx.b ?? ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ?? ctx.b) ? ctx.c : ctx.d);
          i0.ɵɵadvance();
          // @ts-ignore
          i0.ɵɵproperty('title', !ctx.a ?? ctx.b);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ?? ctx.b + ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a && ctx.b) || (ctx.c && ctx.d));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a || (ctx.b && ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a || ctx.b) && ctx.c);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        PrecedenceComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-precedence',
                template: `
    <span [title]="a ?? b && c"></span>
    <span [title]="a && b ?? c"></span>
    <span [title]="a || b ?? c"></span>
    <span [title]="a ?? b || c"></span>
    <span [title]="(a ?? b) || c"></span>
    <span [title]="a ?? (b || c)"></span>
    <span [title]="a ?? b ?? c"></span>
    <span [title]="a ?? b === c"></span>
    <span [title]="a === b ?? c"></span>
    <span [title]="a ?? b ? c : d"></span>
    <span [title]="!a ?? b"></span>
    <span [title]="a ?? b + c"></span>
    <span [title]="a && b || c && d"></span>
    <span [title]="a || b && c"></span>
    <span [title]="(a || b) && c"></span>
    <button (click)="x = a ?? b && c"></button>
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
    i0.ɵsetClassDebugInfo(PrecedenceComponent, {
      className: 'PrecedenceComponent',
      filePath: 'precedence.component.ts',
      lineNumber: 25,
    });
})();

```