# /out/temps.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _forTrack0 = ($index: number, $item: any): any => $item?.id()?.x;
function _forTrack1($index: number, $item: any): any {
  let tmp_0_0;
  /* @ts-ignore */
  return $item == null ? null : (tmp_0_0 = $item.id()) == null ? null : tmp_0_0.x;
}
const arrowFn0 =
  (ctx: any, view: any): any =>
  (): any =>
    ctx.a?.b()?.c;
const arrowFn1 =
  (ctx: any, view: any): any =>
  (): any => {
    let tmp_0_0;
    return ctx.a == null ? null : (tmp_0_0 = ctx.a.b()) == null ? null : tmp_0_0.c;
  };
function TempsCmp_For_3_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    i0.ɵɵtextInterpolate1(' ', item_r1, ' ');
  }
}
function TempsCmp_For_7_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    let tmp_10_0;
    const item_r2: any = ctx.$implicit;
    i0.ɵɵtextInterpolate1(
      ' ',
      item_r2 == null ? null : (tmp_10_0 = item_r2.f()) == null ? null : tmp_10_0.g,
      ' ',
    );
  }
}

// Safe reads whose receivers have side effects need temporaries; upstream
// temporary_variables.ts generates them in every op list, including listeners, track functions
// and arrow functions.
export class TempsCmp {
  a: any;
  items: any[] = [];
  fn(x: any) {}
  handle(x: any) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TempsCmp, never> = function TempsCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TempsCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TempsCmp,
    'temps-cmp',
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
      type: TempsCmp,
      selectors: [['temps-cmp']],
      decls: 10,
      vars: 7,
      consts: [
        [3, 'click'],
        [3, 'title'],
        [3, 'click', 'title'],
      ],
      template: function TempsCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'button', 0);
          i0.ɵɵlistener('click', function TempsCmp_Template_button_click_0_listener(): any {
            return ctx.handle(ctx.a?.b()?.c);
          });
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(1, 'button', 0);
          i0.ɵɵlistener('click', function TempsCmp_Template_button_click_1_listener(): any {
            let tmp_0_0;
            return ctx.a == null ? null : (tmp_0_0 = ctx.a.b()) == null ? null : tmp_0_0.c;
          });
          i0.ɵɵelementEnd();
          i0.ɵɵrepeaterCreate(2, TempsCmp_For_3_Template, 1, 1, null, null, _forTrack0);
          i0.ɵɵelement(4, 'span', 1);
          i0.ɵɵtext(5);
          i0.ɵɵrepeaterCreate(6, TempsCmp_For_7_Template, 1, 1, null, null, _forTrack1);
          i0.ɵɵelement(8, 'span', 1);
          i0.ɵɵelementStart(9, 'div', 2);
          i0.ɵɵlistener('click', function TempsCmp_Template_div_click_9_listener(): any {
            let tmp_0_0;
            let tmp_1_0;
            ctx.a == null ? null : (tmp_0_0 = ctx.a.d()) == null ? null : tmp_0_0.e;
            return ctx.a == null ? null : (tmp_1_0 = ctx.a.f()) == null ? null : tmp_1_0.g;
          });
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          let tmp_5_0;
          i0.ɵɵadvance(2);
          i0.ɵɵrepeater(ctx.items);
          i0.ɵɵadvance(2);
          i0.ɵɵproperty('title', ctx.fn(i0.ɵɵarrowFunction(5, arrowFn0, ctx)));
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate2(' ', ctx.a?.b()?.c, ' ', ctx.a?.d()?.e, ' ');
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
          i0.ɵɵadvance(2);
          i0.ɵɵproperty('title', ctx.fn(i0.ɵɵarrowFunction(6, arrowFn1, ctx)));
          i0.ɵɵadvance();
          i0.ɵɵproperty(
            'title',
            ctx.a == null ? null : (tmp_5_0 = ctx.a.b()) == null ? null : tmp_5_0.c,
          );
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TempsCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'temps-cmp',
                template: `
    <button (click)="handle(a?.b()?.c)"></button>
    <button (click)="$safeNavigationMigration(a?.b()?.c)"></button>
    @for (item of items; track item?.id()?.x) {
      {{ item }}
    }
    <span [title]="fn(() => a?.b()?.c)"></span>
    {{ a?.b()?.c }} {{ a?.d()?.e }}
    @for (item of items; track $safeNavigationMigration(item?.id()?.x)) {
      {{ $safeNavigationMigration(item?.f()?.g) }}
    }
    <span [title]="fn(() => $safeNavigationMigration(a?.b()?.c))"></span>
    <div [title]="$safeNavigationMigration(a?.b()?.c)" (click)="$safeNavigationMigration(a?.d()?.e); $safeNavigationMigration(a?.f()?.g)"></div>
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
    i0.ɵsetClassDebugInfo(TempsCmp, {
      className: 'TempsCmp',
      filePath: 'temps.ts',
      lineNumber: 23,
    });
})();

```