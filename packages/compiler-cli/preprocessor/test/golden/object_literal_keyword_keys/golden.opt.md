# /out/keys.component.ngtypecheck.ts
```ts
/**
 * TCB for /keys.component.ts
 * @generated
 */

import * as i0 from './keys.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.KeysComponent) {
  if (true) {
    ({
      'true' /*114,118*/: this.a /*120,121*/ /*120,121*/,
      'false' /*123,128*/: this.b /*130,131*/ /*130,131*/,
      'null' /*133,137*/: this.c /*139,140*/ /*139,140*/,
      'undefined' /*142,151*/: this.d /*153,154*/ /*153,154*/,
    }) /*113,155*/;
    ({
      'in' /*183,185*/: this.a /*187,188*/ /*187,188*/,
      'instanceof' /*190,200*/: this.b /*202,203*/ /*202,203*/,
      'typeof' /*205,211*/: this.c /*213,214*/ /*213,214*/,
      'void' /*216,220*/: this.d /*222,223*/ /*222,223*/,
      'this' /*225,229*/: this.a /*231,232*/ /*231,232*/,
    }) /*182,233*/;
    ({
      'quoted-key' /*261,273*/: this.a /*275,276*/ /*275,276*/,
      'plain' /*278,283*/: this.b /*285,286*/ /*285,286*/,
      'a' /*288,289*/: this.a /*288,289*/ /*288,289*/,
    }) /*260,290*/;
    var _t1 /*303,346*/ = document.createElement('button'); /*303,346*/ /*303,346*/
    _t1.addEventListener(/*312,317*/ 'click', ($event /*T:EP*/): any => {
      this.handle(
        /*320,326*/ {
          'true' /*328,332*/: this.a /*334,335*/ /*334,335*/,
          'of' /*337,339*/: this.b /*341,342*/ /*341,342*/,
        } /*327,343*/,
      ) /*320,344*/;
    }) /*311,345*/;
  }
}

```

# /out/keys.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (a0: any, a1: any, a2: any, a3: any): any => ({
  true: a0,
  false: a1,
  null: a2,
  undefined: a3,
});
const _c1 = (a0: any, a1: any, a2: any, a3: any, a4: any): any => ({
  in: a0,
  instanceof: a1,
  typeof: a2,
  void: a3,
  this: a4,
});
const _c2 = (a0: any, a1: any, a2: any): any => ({ 'quoted-key': a0, plain: a1, a: a2 });

export class KeysComponent {
  a = 1;
  b = 2;
  c = 3;
  d = 4;
  handle(value: unknown) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<KeysComponent, never> = function KeysComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || KeysComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    KeysComponent,
    'app-keys',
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
      type: KeysComponent,
      selectors: [['app-keys']],
      decls: 4,
      vars: 18,
      consts: [
        [3, 'title'],
        [3, 'click'],
      ],
      template: function KeysComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'div', 0)(1, 'div', 0)(2, 'div', 0);
          i0.ɵɵdomElementStart(3, 'button', 1);
          i0.ɵɵdomListener('click', function KeysComponent_Template_button_click_3_listener(): any {
            return ctx.handle({ true: ctx.a, of: ctx.b });
          });
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', i0.ɵɵpureFunction4(3, _c0, ctx.a, ctx.b, ctx.c, ctx.d));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', i0.ɵɵpureFunction5(8, _c1, ctx.a, ctx.b, ctx.c, ctx.d, ctx.a));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', i0.ɵɵpureFunction3(14, _c2, ctx.a, ctx.b, ctx.a));
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        KeysComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-keys',
                template: `
    <div [title]="{true: a, false: b, null: c, undefined: d}"></div>
    <div [title]="{in: a, instanceof: b, typeof: c, void: d, this: a}"></div>
    <div [title]="{'quoted-key': a, plain: b, a}"></div>
    <button (click)="handle({true: a, of: b})"></button>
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
    i0.ɵsetClassDebugInfo(KeysComponent, {
      className: 'KeysComponent',
      filePath: 'keys.component.ts',
      lineNumber: 13,
    });
})();

```