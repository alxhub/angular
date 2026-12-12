# /out/extraction.ngtypecheck.ts
```ts
/**
 * TCB for /extraction.ts
 * @generated
 */

import * as i0 from './extraction';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ExtractionCmp) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*685,859*/ = null! as i0.Dir; /*T:VAE*/
    _t1.value /*793,798*/ = i1.ɵunwrapWritableSignal(
      this.value /*802,807*/ /*802,807*/,
    ) /*791,808*/;
    _t1.dir /*809,812*/ = 'x' /*809,816*/;
    this.title /*755,760*/ /*755,760*/;
    this.on /*833,835*/ /*833,835*/;
    this.color /*852,857*/ /*852,857*/;
    _t1['valueChange'] /*793,798*/
      .subscribe(($event /*T:EP*/): any => {
        this.value /*802,807*/ /*802,807*/;
      }) /*791,808*/;
    var _t2 /*685,859*/ = document.createElement('div'); /*685,859*/ /*685,859*/
    _t2.addEventListener(/*772,777*/ 'click', ($event /*T:EP*/): any => {
      this
        .onClick /*780,787*/
        () /*780,789*/;
    }) /*771,790*/;
    var _t3 /*T:DIR:0*/ /*1080,1212*/ = null! as i0.AppFor; /*T:VAE*/
    _t3.appForOf /*1102,1104*/ = this.items /*1105,1110*/ /*1105,1110*/ /*1102,1112*/;
    var _t4 = null! as any; /*T:VAE*/
    {
      var _t5 /*1097,1101*/ = _t4.$implicit; /*1093,1102*/
      var _t6 /*1116,1117*/ = _t4.index /*1120,1125*/; /*1112,1125*/
      var _t7 /*T:DIR:0*/ /*1080,1212*/ = null! as i0.Dir; /*T:VAE*/
      _t7.dir /*1208,1211*/ = '' /*1208,1211*/;
      _t5 /*1148,1152*/;
      this.title /*1201,1206*/ /*1201,1206*/;
      var _t8 /*1080,1212*/ = document.createElement('li'); /*1080,1212*/ /*1080,1212*/
      _t8.addEventListener(/*1155,1160*/ 'click', ($event /*T:EP*/): any => {
        this
          .onClick /*1163,1170*/
          () /*1163,1172*/;
      }) /*1154,1173*/;
      '' + _t5 /*1215,1219*/;
    }
    var _t9 /*T:DIR:0*/ /*1232,1360*/ = null! as i0.Dir; /*T:VAE*/
    _t9.value /*1250,1255*/ = this.value /*1258,1263*/ /*1258,1263*/ /*1249,1264*/;
    _t9.dir /*1245,1248*/ = '' /*1245,1248*/;
    _t9['valueChange'] /*1266,1277*/
      .subscribe(($event /*T:EP*/): any => {
        this.onChange(/*1280,1288*/ $event /*1289,1295*/) /*1280,1296*/;
      }) /*1265,1297*/;
    '' + this.raw /*1412,1415*/ /*1412,1415*/;
    undefined /*1533,1533*/;
    undefined /*1550,1550*/;
    this.title /*1573,1578*/ /*1573,1578*/;
    if (this.on /*1622,1624*/ /*1622,1624*/) {
      var _t10 /*T:DIR:0*/ /*1634,1719*/ = null! as i0.Dir; /*T:VAE*/
      _t10.value /*1667,1672*/ = this.value /*1675,1680*/ /*1675,1680*/ /*1666,1681*/;
      _t10.dir /*1662,1665*/ = '' /*1662,1665*/;
      this.title /*1712,1717*/ /*1712,1717*/;
      var _t11 /*1634,1719*/ = document.createElement('div'); /*1634,1719*/ /*1634,1719*/
      _t11.addEventListener(/*1683,1688*/ 'click', ($event /*T:EP*/): any => {
        if (this.on /*1622,1624*/ /*D:ignore*/ /*1622,1624*/) {
          this
            .onClick /*1691,1698*/
            () /*1691,1700*/;
        }
      }) /*1682,1701*/;
    } else if (this.title /*1742,1747*/ /*1742,1747*/) {
      var _t12 /*T:DIR:0*/ /*1757,1774*/ = null! as i0.Dir; /*T:VAE*/
      _t12.dir /*1770,1773*/ = '' /*1770,1773*/;
    }
    for (const _t13 /*1805,1809*/ of this.items /*1813,1818*/ /*1813,1818*/! /*1813,1818*/) {
      _t13 /*1866,1870*/;
      _t13 /*1826,1830*/;
    }
  }
}

/*tcb2*/
function _tcb2(this: i0.HostDir) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this.label /*2545,2550*/ /*2545,2550*/;
    this.on /*2572,2574*/ /*2572,2574*/;
    var _t1 = document.createElement('ng-directive'); /*2626,2633*/
    _t1.addEventListener(/*2582,2589*/ 'click', ($event /*T:EP*/): any => {
      this
        .onClick /*2593,2600*/
        () /*2593,2602*/;
    }) /*2582,2602*/;
  }
}

```

# /out/extraction.ts
```ts
import { Component, Directive, EventEmitter, Input, Output } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = [[['header']], '*'];
const _c1 = ['header', '*'];
const _c2 = ['ngProjectAs', '.projected', 'title', 'slot', 5, ['', 8, 'projected']];
function ExtractionCmp_li_4_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵelementStart(0, 'li', 12);
    i0.ɵɵlistener('click', function ExtractionCmp_li_4_Template_li_click_0_listener(): any {
      i0.ɵɵrestoreView(_r1);
      const ctx_r1: any = i0.ɵɵnextContext();
      return i0.ɵɵresetView(ctx_r1.onClick());
    });
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const item_r3: any = ctx.$implicit;
    const ctx_r1: any = i0.ɵɵnextContext();
    i0.ɵɵproperty('title', item_r3);
    i0.ɵɵattribute('aria-label', ctx_r1.title);
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r3);
  }
}
function ExtractionCmp_ng_template_5_Template(rf: number, ctx: any): any {}
function ExtractionCmp_Conditional_15_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r4: any = i0.ɵɵgetCurrentView();
    i0.ɵɵelementStart(0, 'div', 13);
    i0.ɵɵlistener(
      'click',
      function ExtractionCmp_Conditional_15_Template_div_click_0_listener(): any {
        i0.ɵɵrestoreView(_r4);
        const ctx_r1: any = i0.ɵɵnextContext();
        return i0.ɵɵresetView(ctx_r1.onClick());
      },
    );
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const ctx_r1: any = i0.ɵɵnextContext();
    i0.ɵɵproperty('value', ctx_r1.value);
    i0.ɵɵattribute('x', ctx_r1.title);
  }
}
function ExtractionCmp_Conditional_16_ng_template_0_Template(rf: number, ctx: any): any {}
function ExtractionCmp_Conditional_16_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtemplate(0, ExtractionCmp_Conditional_16_ng_template_0_Template, 0, 0, 'ng-template', 9);
  }
}
function ExtractionCmp_For_18_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelement(0, 'li', 10);
  }
  if (rf & 2) {
    const item_r5: any = ctx.$implicit;
    i0.ɵɵproperty('value', item_r5);
  }
}
function ExtractionCmp_ForEmpty_19_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelement(0, 'p', 11);
  }
}

export class Dir {
  dir: unknown;
  value: unknown;
  valueChange = new EventEmitter<unknown>();
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Dir, never> = function Dir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Dir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Dir,
    '[dir]',
    never,
    {
      'dir': { 'alias': 'dir'; 'required': false };
      'value': { 'alias': 'value'; 'required': false };
    },
    { 'valueChange': 'valueChange' },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Dir,
      selectors: [['', 'dir', '']],
      inputs: { dir: 'dir', value: 'value' },
      outputs: { valueChange: 'valueChange' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(Dir, [{ type: Directive, args: [{ selector: '[dir]' }] }], null, {
        dir: [{ type: Input }],
        value: [{ type: Input }],
        valueChange: [{ type: Output }],
      });
  }
}

export class AppFor {
  appForOf: unknown;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppFor, never> = function AppFor_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppFor)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    AppFor,
    '[appFor]',
    never,
    { 'appForOf': { 'alias': 'appForOf'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: AppFor,
      selectors: [['', 'appFor', '']],
      inputs: { appForOf: 'appForOf' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(AppFor, [{ type: Directive, args: [{ selector: '[appFor]' }] }], null, {
        appForOf: [{ type: Input }],
      });
  }
}

// The consts of each element-like op, in upstream's order: attributes (with namespaces and
// trusted values), `ngProjectAs`, classes, styles, bindings (listeners, then properties), the
// structural directive attributes of a template, then i18n attributes.
export class ExtractionCmp {
  title = 'title';
  color = 'red';
  on = true;
  value: unknown = 1;
  raw = 'raw';
  items = [1, 2, 3];
  onClick() {}
  onChange(value: unknown) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ExtractionCmp, never> = function ExtractionCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ExtractionCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ExtractionCmp,
    'extraction-cmp',
    never,
    {},
    {},
    never,
    ['header', '*'],
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: ExtractionCmp,
      selectors: [['extraction-cmp']],
      ngContentSelectors: _c1,
      decls: 22,
      vars: 15,
      consts: [
        [
          'id',
          'a',
          'dir',
          'x',
          1,
          'one',
          'two',
          2,
          'width',
          '1px',
          'height',
          '2px',
          3,
          'click',
          'valueChange',
          'title',
          'value',
        ],
        [1, 'second', 2, 'color', 'blue'],
        ['ngProjectAs', '[slot=one]', 'data-x', 'y', 5, ['', 'slot', 'one']],
        [
          'src',
          i0.ɵɵtrustConstantResourceUrl`https://angular.dev/embed`,
          'srcdoc',
          i0.ɵɵtrustConstantHtml`<b>x</b>`,
        ],
        ['class', 'row', 'dir', '', 3, 'title', 'click', 4, 'appFor', 'appForOf'],
        ['dir', '', 'title', 't', 3, 'valueChange', 'value', 'x', 'role'],
        [3, 'title'],
        [3, 'width', 'empty'],
        ['data-flag', '', 'dir', '', 1, 'cond', 3, 'value'],
        ['dir', ''],
        [1, 'item', 3, 'value'],
        [1, 'empty', 2, 'color', 'gray'],
        ['dir', '', 1, 'row', 3, 'click', 'title'],
        ['data-flag', '', 'dir', '', 1, 'cond', 3, 'click', 'value'],
      ],
      template: function ExtractionCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵprojectionDef(_c0);
          i0.ɵɵelementStart(0, 'div', 0);
          i0.ɵɵlistener('click', function ExtractionCmp_Template_div_click_0_listener(): any {
            return ctx.onClick();
          });
          i0.ɵɵtwoWayListener(
            'valueChange',
            function ExtractionCmp_Template_div_valueChange_0_listener($event: any): any {
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return $event;
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵelement(1, 'div', 1)(2, 'span', 2)(3, 'iframe', 3);
          i0.ɵɵtemplate(4, ExtractionCmp_li_4_Template, 2, 3, 'li', 4)(
            5,
            ExtractionCmp_ng_template_5_Template,
            0,
            0,
            'ng-template',
            5,
          );
          i0.ɵɵlistener(
            'valueChange',
            function ExtractionCmp_Template_ng_template_valueChange_5_listener($event: any): any {
              return ctx.onChange($event);
            },
          );
          i0.ɵɵelementStart(6, 'section', 6);
          i0.ɵɵdisableBindings();
          i0.ɵɵelementStart(7, 'b');
          i0.ɵɵtext(8, '{{ raw }}');
          i0.ɵɵelementEnd();
          i0.ɵɵenableBindings();
          i0.ɵɵelementEnd();
          i0.ɵɵelementContainerStart(9);
          i0.ɵɵdisableBindings();
          i0.ɵɵelementStart(10, 'i');
          i0.ɵɵtext(11, '{{ raw }}');
          i0.ɵɵelementEnd();
          i0.ɵɵenableBindings();
          i0.ɵɵelementContainerEnd();
          i0.ɵɵelement(12, 'p', 7);
          i0.ɵɵelementStart(13, 'p', 6);
          i0.ɵɵtext(14, 'localized binding');
          i0.ɵɵelementEnd();
          i0.ɵɵconditionalCreate(15, ExtractionCmp_Conditional_15_Template, 1, 2, 'div', 8)(
            16,
            ExtractionCmp_Conditional_16_Template,
            1,
            0,
            null,
            9,
          );
          i0.ɵɵrepeaterCreate(
            17,
            ExtractionCmp_For_18_Template,
            1,
            1,
            'li',
            10,
            i0.ɵɵrepeaterTrackByIdentity,
            false,
            ExtractionCmp_ForEmpty_19_Template,
            1,
            0,
            'p',
            11,
          );
          i0.ɵɵprojection(20, 0, _c2);
          i0.ɵɵprojection(21, 1);
        }
        if (rf & 2) {
          i0.ɵɵstyleProp('color', ctx.color);
          i0.ɵɵclassProp('active', ctx.on);
          i0.ɵɵproperty('title', ctx.title);
          i0.ɵɵtwoWayProperty('value', ctx.value);
          i0.ɵɵadvance(4);
          i0.ɵɵproperty('appForOf', ctx.items);
          i0.ɵɵadvance();
          i0.ɵɵproperty('value', ctx.value)('x', ctx.on)('role', ctx.title);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', i0.ɵɵinterpolate(ctx.raw));
          i0.ɵɵadvance(7);
          i0.ɵɵproperty('title', ctx.title);
          i0.ɵɵadvance(2);
          i0.ɵɵconditional(ctx.on ? 15 : ctx.title ? 16 : -1);
          i0.ɵɵadvance(2);
          i0.ɵɵrepeater(ctx.items);
        }
      },
      dependencies: [Dir, AppFor],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ExtractionCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'extraction-cmp',
                imports: [Dir, AppFor],
                template: `
    <div id="a" class="one  two" style="width: 1px; height: 2px" [title]="title"
         (click)="onClick()" [(value)]="value" dir="x" [class.active]="on" [style.color]="color"></div>
    <div class="first" class="second" style="color: red" style="color: blue"></div>
    <span ngProjectAs="[slot=one]" data-x="y"></span>
    <iframe src="https://angular.dev/embed" srcdoc="<b>x</b>"></iframe>
    <li *appFor="let item of items; let i = index" class="row" [title]="item" (click)="onClick()"
        [attr.aria-label]="title" dir>{{ item }}</li>
    <ng-template dir [value]="value" (valueChange)="onChange($event)" [class.x]="on" title="t"
                 [attr.role]="title"></ng-template>
    <section ngNonBindable title="{{ raw }}"><b>{{ raw }}</b></section>
    <ng-container ngNonBindable><i>{{ raw }}</i></ng-container>
    <p [style.width]="" [class.empty]=""></p>
    <p [title]="title" i18n-title>localized binding</p>
    @if (on) {
      <div class="cond" data-flag dir [value]="value" (click)="onClick()" [attr.x]="title"></div>
    } @else if (title) {
      <ng-template dir></ng-template>
    }
    @for (item of items; track item) {
      <li class="item" [value]="item"></li>
    } @empty {
      <p class="empty" style="color: gray"></p>
    }
    <ng-content select="header" ngProjectAs=".projected" title="slot"></ng-content>
    <ng-content></ng-content>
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
    i0.ɵsetClassDebugInfo(ExtractionCmp, {
      className: 'ExtractionCmp',
      filePath: 'extraction.ts',
      lineNumber: 49,
    });
})();

// Host attributes are collected into `hostAttrs` (classes and styles after their markers);
// host listeners are not const-collected.
export class HostDir {
  label = 'label';
  on = true;
  onClick() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<HostDir, never> = function HostDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || HostDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    HostDir,
    '[hostDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: HostDir,
      selectors: [['', 'hostDir', '']],
      hostAttrs: ['role', 'button', 1, 'host-a', 'host-b', 2, 'display', 'block'],
      hostVars: 3,
      hostBindings: function HostDir_HostBindings(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵlistener('click', function HostDir_click_HostBindingHandler(): any {
            return ctx.onClick();
          });
        }
        if (rf & 2) {
          i0.ɵɵattribute('aria-label', ctx.label);
          i0.ɵɵclassProp('on', ctx.on);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        HostDir,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[hostDir]',
                host: {
                  'role': 'button',
                  'class': 'host-a host-b',
                  'style': 'display: block',
                  '[attr.aria-label]': 'label',
                  '[class.on]': 'on',
                  '(click)': 'onClick()',
                },
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

```