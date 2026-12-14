# /out/precedence.component.ngtypecheck.ts
```ts
/**
 * TCB for /precedence.component.ts
 * @generated
 */

import * as i0 from './precedence.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.PrecedenceComponent) {
  if (true) {
    (this.a /*120,121*/ /*120,121*/ ?? this.b /*125,126*/ /*125,126*/) /*120,126*/ &&
      this.c /*130,131*/ /*130,131*/; /*120,131*/
    this.a /*160,161*/ /*160,161*/ &&
      (this.b /*165,166*/ /*165,166*/ ?? this.c /*170,171*/ /*170,171*/) /*165,171*/; /*160,171*/
    this.a /*200,201*/ /*200,201*/ ||
      (this.b /*205,206*/ /*205,206*/ ?? this.c /*210,211*/ /*210,211*/) /*205,211*/; /*200,211*/
    (this.a /*240,241*/ /*240,241*/ ?? this.b /*245,246*/ /*245,246*/) /*240,246*/ ||
      this.c /*250,251*/ /*250,251*/; /*240,251*/
    (this.a /*281,282*/ /*281,282*/ ?? this.b /*286,287*/ /*286,287*/) /*281,287*/ ||
      this.c /*292,293*/ /*292,293*/; /*280,293*/
    this.a /*322,323*/ /*322,323*/ ??
      (this.b /*328,329*/ /*328,329*/ || this.c /*333,334*/ /*333,334*/) /*328,334*/; /*322,335*/
    this.a /*364,365*/ /*364,365*/ ??
      this.b /*369,370*/ /*369,370*/ /*364,370*/ ??
      this.c /*374,375*/ /*374,375*/; /*364,375*/
    this.a /*404,405*/ /*404,405*/ ??
      this.b /*409,410*/ /*409,410*/ === this.c /*415,416*/ /*415,416*/ /*409,416*/; /*404,416*/
    this.a /*445,446*/ /*445,446*/ === this.b /*451,452*/ /*451,452*/ /*445,452*/ ??
      this.c /*456,457*/ /*456,457*/; /*445,457*/
    (this.a /*486,487*/ /*486,487*/ ?? this.b /*491,492*/ /*491,492*/) /*486,492*/
      ? this.c /*495,496*/ /*495,496*/
      : this.d /*499,500*/ /*499,500*/; /*486,500*/
    !(this.a /*530,531*/ /*530,531*/) /*529,531*/ ?? this.b /*535,536*/ /*535,536*/; /*529,536*/
    this.a /*565,566*/ /*565,566*/ ??
      this.b /*570,571*/ /*570,571*/ + this.c /*574,575*/ /*574,575*/ /*570,575*/; /*565,575*/
    (this.a /*604,605*/ /*604,605*/ && this.b /*609,610*/ /*609,610*/) /*604,610*/ ||
      (this.c /*614,615*/ /*614,615*/ && this.d /*619,620*/ /*619,620*/) /*614,620*/; /*604,620*/
    this.a /*649,650*/ /*649,650*/ ||
      (this.b /*654,655*/ /*654,655*/ && this.c /*659,660*/ /*659,660*/) /*654,660*/; /*649,660*/
    (this.a /*690,691*/ /*690,691*/ || this.b /*695,696*/ /*695,696*/) /*690,696*/ &&
      this.c /*701,702*/ /*701,702*/; /*689,702*/
    var _t1 /*716,750*/ = document.createElement('button'); /*716,750*/ /*716,750*/
    _t1.addEventListener(/*725,730*/ 'click', ($event /*T:EP*/): any => {
      this.x /*733,734*/ /*733,734*/ =
        (this.a /*737,738*/ /*737,738*/ ?? this.b /*742,743*/ /*742,743*/) /*737,743*/ &&
        this.c /*747,748*/ /*747,748*/ /*737,748*/; /*733,748*/
    }); /*724,749*/
  }
}

/* Diagnostics:
 - (120, 131) Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114
 - (160, 171) Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114
 - (200, 211) Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114
 - (240, 251) Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114
 - (737, 748) Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114
*/

```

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
          i0.ɵɵdomElement(0, 'span', 0)(1, 'span', 0)(2, 'span', 0)(3, 'span', 0)(4, 'span', 0)(
            5,
            'span',
            0,
          )(6, 'span', 0)(7, 'span', 0)(8, 'span', 0)(9, 'span', 0)(10, 'span', 0)(11, 'span', 0)(
            12,
            'span',
            0,
          )(13, 'span', 0)(14, 'span', 0);
          i0.ɵɵdomElementStart(15, 'button', 1);
          i0.ɵɵdomListener(
            'click',
            function PrecedenceComponent_Template_button_click_15_listener(): any {
              return (ctx.x = (ctx.a ?? ctx.b) && ctx.c);
            },
          );
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', (ctx.a ?? ctx.b) && ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a && (ctx.b ?? ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a || (ctx.b ?? ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', (ctx.a ?? ctx.b) || ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', (ctx.a ?? ctx.b) || ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a ?? (ctx.b || ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a ?? ctx.b ?? ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a ?? ctx.b === ctx.c);
          i0.ɵɵadvance();
          // @ts-ignore
          i0.ɵɵdomProperty('title', ctx.a === ctx.b ?? ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', (ctx.a ?? ctx.b) ? ctx.c : ctx.d);
          i0.ɵɵadvance();
          // @ts-ignore
          i0.ɵɵdomProperty('title', !ctx.a ?? ctx.b);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a ?? ctx.b + ctx.c);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', (ctx.a && ctx.b) || (ctx.c && ctx.d));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.a || (ctx.b && ctx.c));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', (ctx.a || ctx.b) && ctx.c);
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

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/precedence.component.ts",
      "category": "warning",
      "code": 8114,
      "messageText": "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114",
      "span": {
        "start": 120,
        "end": 131
      }
    },
    {
      "filePath": "/precedence.component.ts",
      "category": "warning",
      "code": 8114,
      "messageText": "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114",
      "span": {
        "start": 160,
        "end": 171
      }
    },
    {
      "filePath": "/precedence.component.ts",
      "category": "warning",
      "code": 8114,
      "messageText": "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114",
      "span": {
        "start": 200,
        "end": 211
      }
    },
    {
      "filePath": "/precedence.component.ts",
      "category": "warning",
      "code": 8114,
      "messageText": "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114",
      "span": {
        "start": 240,
        "end": 251
      }
    },
    {
      "filePath": "/precedence.component.ts",
      "category": "warning",
      "code": 8114,
      "messageText": "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114",
      "span": {
        "start": 737,
        "end": 748
      }
    }
  ]
}

```