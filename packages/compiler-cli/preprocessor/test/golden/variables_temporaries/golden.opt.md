# /out/temps.ngtypecheck.ts
```ts
/**
 * TCB for /temps.ts
 * @generated
 */

import * as i0 from './temps';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TempsCmp) {
  if (true) {
    var _t1 /*295,331*/ = document.createElement('button'); /*295,331*/ /*295,331*/
    _t1.addEventListener(/*304,309*/ 'click', ($event /*T:EP*/): any => {
      this.handle(
        /*312,318*/ this.a /*319,320*/ /*319,320*/
          ?.b /*322,323*/ /*319,323*/
          ?.() /*319,325*/?.c /*327,328*/ /*319,328*/,
      ); /*312,329*/
    }); /*303,330*/
    var _t2 /*345,399*/ = document.createElement('button'); /*345,399*/ /*345,399*/
    _t2.addEventListener(/*354,359*/ 'click', ($event /*T:EP*/): any => {
      this.a /*387,388*/ /*387,388*/
        ?.b /*390,391*/ /*387,391*/
        ?.() /*387,393*/?.c /*395,396*/ /*387,396*/; /*362,397*/
    }); /*353,398*/
    for (const _t3 /*419,423*/ of this.items /*427,432*/ /*427,432*/! /*427,432*/) {
      '' + _t3 /*466,470*/;
      _t3 /*440,444*/
        ?.id /*446,448*/ /*440,448*/
        ?.() /*440,450*/?.x; /*452,453*/ /*440,453*/
    }
    this.fn(
      /*499,501*/ () =>
        this.a /*508,509*/ /*508,509*/
          ?.b /*511,512*/ /*508,512*/
          ?.() /*508,514*/?.c /*516,517*/ /*508,517*/,
    ); /*499,518*/
    '' +
      this.a /*535,536*/ /*535,536*/
        ?.b /*538,539*/ /*535,539*/
        ?.() /*535,541*/?.c /*543,544*/ /*535,544*/ +
      this.a /*551,552*/ /*551,552*/
        ?.d /*554,555*/ /*551,555*/
        ?.() /*551,557*/?.e /*559,560*/ /*551,560*/;
    for (const _t4 /*574,578*/ of this.items /*582,587*/ /*582,587*/! /*582,587*/) {
      '' +
        _t4 /*672,676*/
          ?.f /*678,679*/ /*672,679*/
          ?.() /*672,681*/?.g /*683,684*/ /*672,684*/ /*647,685*/;
      _t4 /*620,624*/
        ?.id /*626,628*/ /*620,628*/
        ?.() /*620,630*/?.x /*632,633*/ /*620,633*/; /*595,634*/
    }
    this.fn(
      /*714,716*/ () =>
        this.a /*748,749*/ /*748,749*/
          ?.b /*751,752*/ /*748,752*/
          ?.() /*748,754*/?.c /*756,757*/ /*748,757*/ /*723,758*/,
    ); /*714,759*/
    this.a /*812,813*/ /*812,813*/
      ?.b /*815,816*/ /*812,816*/
      ?.() /*812,818*/?.c /*820,821*/ /*812,821*/; /*787,822*/
    var _t5 /*773,907*/ = document.createElement('div'); /*773,907*/ /*773,907*/
    _t5.addEventListener(/*825,830*/ 'click', ($event /*T:EP*/): any => {
      (this.a /*858,859*/ /*858,859*/
        ?.d /*861,862*/ /*858,862*/
        ?.() /*858,864*/?.e /*866,867*/ /*858,867*/ /*833,868*/,
        this.a /*895,896*/ /*895,896*/
          ?.f /*898,899*/ /*895,899*/
          ?.() /*895,901*/?.g /*903,904*/ /*895,904*/); /*870,905*/ /*833,905*/
    }); /*824,906*/
  }
}

```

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
          i0.ɵɵdomElementStart(0, 'button', 0);
          i0.ɵɵdomListener('click', function TempsCmp_Template_button_click_0_listener(): any {
            return ctx.handle(ctx.a?.b()?.c);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(1, 'button', 0);
          i0.ɵɵdomListener('click', function TempsCmp_Template_button_click_1_listener(): any {
            let tmp_0_0;
            return ctx.a == null ? null : (tmp_0_0 = ctx.a.b()) == null ? null : tmp_0_0.c;
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵrepeaterCreate(2, TempsCmp_For_3_Template, 1, 1, null, null, _forTrack0);
          i0.ɵɵdomElement(4, 'span', 1);
          i0.ɵɵtext(5);
          i0.ɵɵrepeaterCreate(6, TempsCmp_For_7_Template, 1, 1, null, null, _forTrack1);
          i0.ɵɵdomElement(8, 'span', 1);
          i0.ɵɵdomElementStart(9, 'div', 2);
          i0.ɵɵdomListener('click', function TempsCmp_Template_div_click_9_listener(): any {
            let tmp_0_0;
            let tmp_1_0;
            ctx.a == null ? null : (tmp_0_0 = ctx.a.d()) == null ? null : tmp_0_0.e;
            return ctx.a == null ? null : (tmp_1_0 = ctx.a.f()) == null ? null : tmp_1_0.g;
          });
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          let tmp_5_0;
          i0.ɵɵadvance(2);
          i0.ɵɵrepeater(ctx.items);
          i0.ɵɵadvance(2);
          i0.ɵɵdomProperty('title', ctx.fn(i0.ɵɵarrowFunction(5, arrowFn0, ctx)));
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate2(' ', ctx.a?.b()?.c, ' ', ctx.a?.d()?.e, ' ');
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
          i0.ɵɵadvance(2);
          i0.ɵɵdomProperty('title', ctx.fn(i0.ɵɵarrowFunction(6, arrowFn1, ctx)));
          i0.ɵɵadvance();
          i0.ɵɵdomProperty(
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