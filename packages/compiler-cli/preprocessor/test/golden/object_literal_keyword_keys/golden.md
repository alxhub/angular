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
          i0.ɵɵelement(0, 'div', 0)(1, 'div', 0)(2, 'div', 0);
          i0.ɵɵelementStart(3, 'button', 1);
          i0.ɵɵlistener('click', function KeysComponent_Template_button_click_3_listener(): any {
            return ctx.handle({ true: ctx.a, of: ctx.b });
          });
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵproperty('title', i0.ɵɵpureFunction4(3, _c0, ctx.a, ctx.b, ctx.c, ctx.d));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', i0.ɵɵpureFunction5(8, _c1, ctx.a, ctx.b, ctx.c, ctx.d, ctx.a));
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', i0.ɵɵpureFunction3(14, _c2, ctx.a, ctx.b, ctx.a));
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