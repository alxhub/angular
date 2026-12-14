# /out/operators_use_null.ngtypecheck.ts
```ts
/**
 * TCB for /operators_use_null.ts
 * @generated
 */

import * as i0 from './operators_use_null';
import * as i1 from '@angular/core';

var _pipe1 = null! as i0.IdentityPipe;

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
    '' +
      (1 /*210,211*/ + 2 /*214,215*/) /*210,215*/ +
      ((1 /*227,228*/ % 2 /*231,232*/) /*227,232*/ +
        (3 /*236,237*/ / 4 /*240,241*/) /*236,241*/ *
          5 /*244,245*/ ** 6 /*249,250*/ /*244,250*/ /*236,250*/) /*226,250*/ +
      +1 /*262,263*/ /*261,263*/ +
      (typeof ({} /*281,283*/) /*274,283*/ === 'object' /*288,296*/) /*274,296*/ +
      !((typeof ({} /*316,318*/) /*309,318*/ === 'object' /*323,331*/) /*309,331*/) /*307,332*/ +
      (typeof this.foo /*350,353*/ /*350,353*/?.bar /*355,358*/ /*350,358*/ /*343,358*/ ===
        'string' /*363,371*/) /*343,371*/ +
      _pipe1.transform(
        /*400,408*/ typeof this.foo /*389,392*/ /*389,392*/
          ?.bar /*394,397*/ /*389,397*/ /*382,397*/,
      ) /*382,408*/ +
      void ('test' /*424,430*/) /*419,430*/ +
      (-1) /*443,444*/ /*442,444*/ ** 3 /*449,450*/ /*441,450*/ +
      ('bar' /*461,466*/ in this.foo /*470,473*/ /*470,473*/) /*461,473*/ +
      (this.bar /*484,487*/ /*484,487*/ instanceof this.Bar /*499,502*/ /*499,502*/) /*484,502*/;
    var _t1 /*510,540*/ = document.createElement('button'); /*510,540*/ /*510,540*/
    _t1.addEventListener(/*519,524*/ 'click', ($event /*T:EP*/): any => {
      this.number /*527,533*/ /*527,533*/ += 1 /*537,538*/ /*527,538*/;
    }) /*518,539*/;
    var _t2 /*554,584*/ = document.createElement('button'); /*554,584*/ /*554,584*/
    _t2.addEventListener(/*563,568*/ 'click', ($event /*T:EP*/): any => {
      this.number /*571,577*/ /*571,577*/ -= 1 /*581,582*/ /*571,582*/;
    }) /*562,583*/;
    var _t3 /*598,628*/ = document.createElement('button'); /*598,628*/ /*598,628*/
    _t3.addEventListener(/*607,612*/ 'click', ($event /*T:EP*/): any => {
      this.number /*615,621*/ /*615,621*/ *= 1 /*625,626*/ /*615,626*/;
    }) /*606,627*/;
    var _t4 /*642,672*/ = document.createElement('button'); /*642,672*/ /*642,672*/
    _t4.addEventListener(/*651,656*/ 'click', ($event /*T:EP*/): any => {
      this.number /*659,665*/ /*659,665*/ /= 1 /*669,670*/ /*659,670*/;
    }) /*650,671*/;
    var _t5 /*686,716*/ = document.createElement('button'); /*686,716*/ /*686,716*/
    _t5.addEventListener(/*695,700*/ 'click', ($event /*T:EP*/): any => {
      this.number /*703,709*/ /*703,709*/ %= 1 /*713,714*/ /*703,714*/;
    }) /*694,715*/;
    var _t6 /*730,761*/ = document.createElement('button'); /*730,761*/ /*730,761*/
    _t6.addEventListener(/*739,744*/ 'click', ($event /*T:EP*/): any => {
      this.number /*747,753*/ /*747,753*/ **= 1 /*758,759*/ /*747,759*/;
    }) /*738,760*/;
    var _t7 /*775,806*/ = document.createElement('button'); /*775,806*/ /*775,806*/
    _t7.addEventListener(/*784,789*/ 'click', ($event /*T:EP*/): any => {
      this.number /*792,798*/ /*792,798*/ &&= 1 /*803,804*/ /*792,804*/;
    }) /*783,805*/;
    var _t8 /*820,851*/ = document.createElement('button'); /*820,851*/ /*820,851*/
    _t8.addEventListener(/*829,834*/ 'click', ($event /*T:EP*/): any => {
      this.number /*837,843*/ /*837,843*/ ||= 1 /*848,849*/ /*837,849*/;
    }) /*828,850*/;
    var _t9 /*865,896*/ = document.createElement('button'); /*865,896*/ /*865,896*/
    _t9.addEventListener(/*874,879*/ 'click', ($event /*T:EP*/): any => {
      this.number /*882,888*/ /*882,888*/ ??= 1 /*893,894*/ /*882,894*/;
    }) /*873,895*/;
    var _t10 /*910,937*/ = document.createElement('button'); /*910,937*/ /*910,937*/
    _t10.addEventListener(/*919,924*/ 'click', ($event /*T:EP*/): any => {
      this.number /*927,933*/ /*927,933*/++ /*927,935*/;
    }) /*918,936*/;
    var _t11 /*951,978*/ = document.createElement('button'); /*951,978*/ /*951,978*/
    _t11.addEventListener(/*960,965*/ 'click', ($event /*T:EP*/): any => {
      this.number /*968,974*/ /*968,974*/-- /*968,976*/;
    }) /*959,977*/;
    var _t12 /*992,1019*/ = document.createElement('button'); /*992,1019*/ /*992,1019*/
    _t12.addEventListener(/*1001,1006*/ 'click', ($event /*T:EP*/): any => {
      ++this.number /*1011,1017*/ /*1011,1017*/ /*1009,1017*/;
    }) /*1000,1018*/;
    var _t13 /*1033,1060*/ = document.createElement('button'); /*1033,1060*/ /*1033,1060*/
    _t13.addEventListener(/*1042,1047*/ 'click', ($event /*T:EP*/): any => {
      --this.number /*1052,1058*/ /*1052,1058*/ /*1050,1058*/;
    }) /*1041,1059*/;
  }
}

```

# /out/operators_use_null.ts
```ts
import { Component, Pipe } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (): any => ({});

export class IdentityPipe {
  transform(value: any) {
    return value;
  }
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<IdentityPipe, never> = function IdentityPipe_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || IdentityPipe)();
  };
  // @ts-ignore
  static ɵpipe: i0.ɵɵPipeDeclaration<IdentityPipe, 'identity', true> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefinePipe({ name: 'identity', type: IdentityPipe, pure: true });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        IdentityPipe,
        [{ type: Pipe, args: [{ name: 'identity' }] }],
        null,
        null,
      );
  }
}

export class Bar {}

export class MyApp {
  foo: { bar?: string } = { bar: 'baz' };
  number = 1;
  bar = new Bar();
  Bar = Bar;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyApp, never> = function MyApp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyApp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MyApp,
    'ng-component',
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
      type: MyApp,
      selectors: [['ng-component']],
      decls: 15,
      vars: 15,
      consts: [[3, 'click']],
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtext(0);
          i0.ɵɵpipe(1, 'identity');
          i0.ɵɵdomElementStart(2, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_2_listener(): any {
            return (ctx.number += 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(3, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_3_listener(): any {
            return (ctx.number -= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(4, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_4_listener(): any {
            return (ctx.number *= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(5, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_5_listener(): any {
            return (ctx.number /= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(6, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_6_listener(): any {
            return (ctx.number %= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(7, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_7_listener(): any {
            return (ctx.number **= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(8, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_8_listener(): any {
            return (ctx.number &&= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(9, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_9_listener(): any {
            return (ctx.number ||= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(10, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_10_listener(): any {
            return (ctx.number ??= 1);
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(11, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_11_listener(): any {
            return ctx.number++;
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(12, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_12_listener(): any {
            return ctx.number--;
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(13, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_13_listener(): any {
            return ++ctx.number;
          });
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(14, 'button', 0);
          i0.ɵɵdomListener('click', function MyApp_Template_button_click_14_listener(): any {
            return --ctx.number;
          });
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵtextInterpolateV([
            ' ',
            1 + 2,
            ' ',
            (1 % 2) + (3 / 4) * 5 ** 6,
            ' ',
            +1,
            ' ',
            typeof i0.ɵɵpureFunction0(13, _c0) === 'object',
            ' ',
            !(typeof i0.ɵɵpureFunction0(14, _c0) === 'object'),
            ' ',
            typeof (ctx.foo == null ? null : ctx.foo.bar) === 'string',
            ' ',
            i0.ɵɵpipeBind1(1, 11, typeof (ctx.foo == null ? null : ctx.foo.bar)),
            ' ',
            void 'test',
            ' ',
            (-1) ** 3,
            ' ',
            'bar' in ctx.foo,
            ' ',
            ctx.bar instanceof ctx.Bar,
            ' ',
          ]);
        }
      },
      dependencies: [IdentityPipe],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyApp,
        [
          {
            type: Component,
            args: [
              {
                template: `
    {{ 1 + 2 }}
    {{ (1 % 2) + 3 / 4 * 5 ** 6 }}
    {{ +1 }}
    {{ typeof {} === 'object' }}
    {{ !(typeof {} === 'object') }}
    {{ typeof foo?.bar === 'string' }}
    {{ typeof foo?.bar | identity }}
    {{ void 'test' }}
    {{ (-1) ** 3 }}
    {{ 'bar' in foo }}
    {{ bar instanceof Bar }}
    <button (click)="number += 1"></button>
    <button (click)="number -= 1"></button>
    <button (click)="number *= 1"></button>
    <button (click)="number /= 1"></button>
    <button (click)="number %= 1"></button>
    <button (click)="number **= 1"></button>
    <button (click)="number &&= 1"></button>
    <button (click)="number ||= 1"></button>
    <button (click)="number ??= 1"></button>
    <button (click)="number++"></button>
    <button (click)="number--"></button>
    <button (click)="++number"></button>
    <button (click)="--number"></button>
  `,
                imports: [IdentityPipe],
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
    i0.ɵsetClassDebugInfo(MyApp, {
      className: 'MyApp',
      filePath: 'operators_use_null.ts',
      lineNumber: 41,
    });
})();

```