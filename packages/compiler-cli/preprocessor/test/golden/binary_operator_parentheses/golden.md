# /out/parens.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (a0: any): any => [a0];

export class ParensComponent {
  a: any;
  b: any;
  c: any;
  d: any;
  e: any;
  f: any;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ParensComponent, never> = function ParensComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ParensComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ParensComponent,
    'app-parens',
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
      type: ParensComponent,
      selectors: [['app-parens']],
      decls: 29,
      vars: 31,
      consts: [[3, 'title']],
      template: function ParensComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'span', 0)(1, 'span', 0)(2, 'span', 0)(3, 'span', 0)(4, 'span', 0)(
            5,
            'span',
            0,
          )(6, 'span', 0)(7, 'span', 0)(8, 'span', 0)(9, 'span', 0)(10, 'span', 0)(11, 'span', 0)(
            12,
            'span',
            0,
          )(13, 'span', 0)(14, 'span', 0)(15, 'span', 0)(16, 'span', 0)(17, 'span', 0)(
            18,
            'span',
            0,
          )(19, 'span', 0)(20, 'span', 0)(21, 'span', 0)(22, 'span', 0)(23, 'span', 0)(
            24,
            'span',
            0,
          )(25, 'span', 0)(26, 'span', 0)(27, 'span', 0)(28, 'span', 0);
        }
        if (rf & 2) {
          i0.ɵɵproperty('title', ctx.a || ctx.b ? ctx.c : ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a && ctx.b ? ctx.c : ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ? (ctx.b ?? ctx.c) : ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ? ctx.b : (ctx.c ?? ctx.d));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ? ctx.b : ctx.c || (ctx.d && ctx.e));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a === ctx.b ? ctx.c : ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a || (ctx.b && ctx.c) || ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a && ctx.b && ctx.c) || ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a % ctx.b) * ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a * ctx.b) % ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a * ctx.b) / ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a / ctx.b) * ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a + (ctx.b % ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a - (ctx.b - ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a == ctx.b) == ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a ** (ctx.b ** ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ** ctx.b) ** ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.f((ctx.a ?? ctx.b) && ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', !(ctx.a ?? ctx.b));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ?? ctx.b).c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', i0.ɵɵpureFunction1(29, _c0, (ctx.a ?? ctx.b) || ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ?? ctx.b) ? (ctx.c ?? ctx.d) : (ctx.e ?? ctx.f));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ? ctx.b : ctx.c) ?? ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a ? ctx.b : ctx.c) || ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a < ctx.b && ctx.c > ctx.d);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a in ctx.b && ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.b ?? typeof ctx.a);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', (ctx.a % ctx.b) % ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.a && (ctx.b || ctx.c));
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ParensComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-parens',
                template: `
    <span [title]="a || b ? c : d"></span>
    <span [title]="a && b ? c : d"></span>
    <span [title]="a ? b ?? c : d"></span>
    <span [title]="a ? b : c ?? d"></span>
    <span [title]="a ? b : c || d && e"></span>
    <span [title]="a === b ? c : d"></span>
    <span [title]="a || b && c || d"></span>
    <span [title]="a && b && c || d"></span>
    <span [title]="a % b * c"></span>
    <span [title]="a * b % c"></span>
    <span [title]="a * b / c"></span>
    <span [title]="a / b * c"></span>
    <span [title]="a + b % c"></span>
    <span [title]="a - (b - c)"></span>
    <span [title]="a == b == c"></span>
    <span [title]="a ** b ** c"></span>
    <span [title]="(a ** b) ** c"></span>
    <span [title]="f(a ?? b && c)"></span>
    <span [title]="!(a ?? b)"></span>
    <span [title]="(a ?? b).c"></span>
    <span [title]="[a ?? b || c]"></span>
    <span [title]="a ?? b ? c ?? d : e ?? f"></span>
    <span [title]="(a ? b : c) ?? d"></span>
    <span [title]="(a ? b : c) || d"></span>
    <span [title]="a < b && c > d"></span>
    <span [title]="a in b && c"></span>
    <span [title]="b ?? typeof a"></span>
    <span [title]="a % b % c"></span>
    <span [title]="a && (b || c)"></span>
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
    i0.ɵsetClassDebugInfo(ParensComponent, {
      className: 'ParensComponent',
      filePath: 'parens.component.ts',
      lineNumber: 38,
    });
})();

```