# /out/microsyntax.component.ngtypecheck.ts
```ts
/**
 * TCB for /microsyntax.component.ts
 * @generated
 */

import * as i0 from './microsyntax.component';
import * as i1 from '@angular/common';
import * as i2 from '@angular/core';

var _pipe1 = null! as i1.AsyncPipe;
const _ctor1: <T = any, U extends i2.NgIterable<T> = i2.NgIterable<T>>(
  init: Pick<i1.NgFor<T, U>, 'ngForOf' | 'ngForTrackBy' | 'ngForTemplate'>,
) => i1.NgFor<T, U> = null!;
const _ctor2: <T = unknown>(
  init: Pick<i1.NgIf<T>, 'ngIf' | 'ngIfThen' | 'ngIfElse'>,
) => i1.NgIf<T> = null!;

/*tcb1*/
function _tcb1(this: i0.MicrosyntaxComponent) {
  if (true) {
    var _t1 = null! as any; /*T:VAE*/
    {
      var _t2 /*317,318*/ = _t1.$implicit; /*313,318*/
      '' + _t2 /*322,323*/;
    }
    var _t3 /*T:DIR:0*/ /*345,420*/ = _ctor1({
      'ngForOf': _pipe1.transform(
        /*375,380*/ this.items$ /*366,372*/ /*366,372*/,
      ) /*366,380*/ /*363,381*/,
      'ngForTrackBy': this.track /*413,418*/ /*413,418*/ /*404,418*/,
      'ngForTemplate': 0 as any,
    }); /*D:ignore*/
    _t3.ngForOf /*363,365*/ = _pipe1.transform(
      /*375,380*/ this.items$ /*366,372*/ /*366,372*/,
    ) /*366,380*/; /*363,381*/
    _t3.ngForTrackBy /*404,411*/ = this.track /*413,418*/ /*413,418*/; /*404,418*/
    var _t4 = null! as any; /*T:VAE*/
    if (i1.NgFor.ngTemplateContextGuard(_t3, _t4) /*D:ignore*/ /*345,460*/) {
      var _t5 /*361,362*/ = _t4.$implicit; /*357,363*/
      var _t6 /*384,388*/ = _t4.ngForOf /*363,365*/; /*363,390*/
      var _t7 /*399,402*/ = _t4.index /*390,395*/; /*390,404*/
      '' + _t5 /*423,424*/ + _t7 /*431,434*/ + _t6 /*441,445*/.length /*446,452*/ /*441,452*/;
    }
    var _t10 = null! as any; /*T:VAE*/
    var _t9 /*217,226*/ = _t10 as any as i2.TemplateRef<any>; /*216,226*/
    var _t8 /*T:DIR:0*/ /*465,498*/ = _ctor2({
      'ngIf': this.cond /*477,481*/ /*477,481*/ /*471,482*/,
      'ngIfElse': _t9 /*487,496*/ /*482,496*/,
      'ngIfThen': 0 as any,
    }); /*D:ignore*/
    _t8.ngIf /*471,475*/ = this.cond /*477,481*/ /*477,481*/; /*471,482*/
    _t8.ngIfElse /*482,486*/ = _t9 /*487,496*/ /*487,496*/; /*482,496*/
    var _t11 = null! as any; /*T:VAE*/
    var _t14 = null! as any; /*T:VAE*/
    var _t13 /*262,271*/ = _t14 as any as i2.TemplateRef<any>; /*261,271*/
    var _t12 /*T:DIR:0*/ /*512,562*/ = _ctor2({
      'ngIf': this.cond /*524,528*/ /*524,528*/ /*518,530*/,
      'ngIfThen': _t13 /*535,544*/ /*530,546*/,
      'ngIfElse': _t9 /*487,496*/ /*551,560*/ /*546,560*/,
    }); /*D:ignore*/
    _t12.ngIf /*518,522*/ = this.cond /*524,528*/ /*524,528*/; /*518,530*/
    _t12.ngIfThen /*530,534*/ = _t13 /*535,544*/ /*535,544*/; /*530,546*/
    _t12.ngIfElse /*546,550*/ = _t9 /*487,496*/ /*551,560*/; /*546,560*/
    var _t15 = null! as any; /*T:VAE*/
    var _t16 /*T:DIR:0*/ /*573,604*/ = _ctor2({
      'ngIf': _pipe1.transform(
        /*592,597*/ this.user /*585,589*/ /*585,589*/,
      ) /*585,597*/ /*579,598*/,
      'ngIfThen': 0 as any,
      'ngIfElse': 0 as any,
    }); /*D:ignore*/
    _t16.ngIf /*579,583*/ = _pipe1.transform(
      /*592,597*/ this.user /*585,589*/ /*585,589*/,
    ) /*585,597*/; /*579,598*/
    var _t17 = null! as any; /*T:VAE*/
    if (
      i1.NgIf.ngTemplateContextGuard(_t16, _t17) /*D:ignore*/ /*573,617*/ &&
      _pipe1.transform(/*592,597*/ this.user /*585,589*/ /*585,589*/) /*D:ignore*/ /*585,597*/
    ) {
      var _t18 /*601,602*/ = _t17.ngIf /*579,583*/; /*579,602*/
      '' + _t18 /*607,608*/;
    }
    var _t19 /*T:DIR:0*/ /*622,684*/ = _ctor1({
      'ngForOf': this.items /*645,650*/ /*645,650*/ /*642,652*/,
      'ngForTrackBy': 0 as any,
      'ngForTemplate': 0 as any,
    }); /*D:ignore*/
    _t19.ngForOf /*642,644*/ = this.items /*645,650*/ /*645,650*/; /*642,652*/
    var _t20 = null! as any; /*T:VAE*/
    if (i1.NgFor.ngTemplateContextGuard(_t19, _t20) /*D:ignore*/ /*622,717*/) {
      var _t21 /*637,641*/ = _t20.$implicit; /*633,642*/
      var _t22 /*656,657*/ = _t20.index /*660,665*/; /*652,667*/
      var _t23 /*671,675*/ = _t20.last /*678,682*/; /*667,682*/
      '' + _t21 /*687,691*/ + _t22 /*698,699*/ + _t23 /*706,710*/;
    }
    var _t24 /*T:DIR:0*/ /*722,772*/ = _ctor1({
      'ngForOf': [1 /*746,747*/, 2 /*749,750*/, 3 /*752,753*/] /*745,754*/ /*742,756*/,
      'ngForTrackBy': this.track /*765,770*/ /*765,770*/ /*756,770*/,
      'ngForTemplate': 0 as any,
    }); /*D:ignore*/
    _t24.ngForOf /*742,744*/ = [
      1 /*746,747*/, 2 /*749,750*/, 3 /*752,753*/,
    ] /*745,754*/; /*742,756*/
    _t24.ngForTrackBy /*756,763*/ = this.track /*765,770*/ /*765,770*/; /*756,770*/
    var _t25 = null! as any; /*T:VAE*/
    if (i1.NgFor.ngTemplateContextGuard(_t24, _t25) /*D:ignore*/ /*722,786*/) {
      var _t26 /*737,741*/ = _t25.$implicit; /*733,742*/
      '' + _t26 /*775,779*/;
    }
    var _t27 /*T:DIR:0*/ /*791,818*/ = _ctor2({
      'ngIf': this.a /*801,802*/ /*801,802*/
        ? 'x;y' /*805,810*/
        : 'z' /*813,816*/ /*801,816*/ /*795,816*/,
      'ngIfThen': 0 as any,
      'ngIfElse': 0 as any,
    }); /*D:ignore*/
    _t27.ngIf /*795,799*/ = this.a /*801,802*/ /*801,802*/
      ? 'x;y' /*805,810*/
      : 'z' /*813,816*/ /*801,816*/; /*795,816*/
    var _t28 = null! as any; /*T:VAE*/
  }
}

/* Diagnostics:
 - (855, 871) A structural directive `ngTemplateOutlet` was used in the template without a corresponding import in the component. Make sure that the directive is included in the `@Component.imports` array of this component. Find more at https://angular.dev/extended-diagnostics/NG8116
*/

```

# /out/microsyntax.component.ts
```ts
import { Component } from '@angular/core';
import { AsyncPipe, NgFor, NgIf } from '@angular/common';
import { Observable, of } from 'rxjs';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (): any => [1, 2, 3];
const _c1 = (): any => ({ $implicit: 1 });
function MicrosyntaxComponent_ng_template_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'no');
  }
}
function MicrosyntaxComponent_ng_template_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'then');
  }
}
function MicrosyntaxComponent_ng_template_4_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const v_r1: any = ctx.$implicit;
    i0.ɵɵtextInterpolate(v_r1);
  }
}
function MicrosyntaxComponent_ul_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'ul');
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const i_r2: any = ctx.$implicit;
    const list_r3: any = ctx.ngForOf;
    const idx_r4: any = ctx.index;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate3('', i_r2, ' ', idx_r4, ' ', list_r3.length);
  }
}
function MicrosyntaxComponent_div_8_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'div');
    i0.ɵɵtext(1, 'yes');
    i0.ɵɵelementEnd();
  }
}
function MicrosyntaxComponent_div_9_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelement(0, 'div');
  }
}
function MicrosyntaxComponent_div_10_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'div');
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const u_r5: any = ctx.ngIf;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(u_r5);
  }
}
function MicrosyntaxComponent_p_12_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'p');
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const item_r6: any = ctx.$implicit;
    const i_r7: any = ctx.index;
    const last_r8: any = ctx.last;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate3('', item_r6, ' ', i_r7, ' ', last_r8);
  }
}
function MicrosyntaxComponent_p_13_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'p');
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const item_r9: any = ctx.$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r9);
  }
}
function MicrosyntaxComponent_p_14_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'p');
    i0.ɵɵtext(1, 'semicolon in a string');
    i0.ɵɵelementEnd();
  }
}
function MicrosyntaxComponent_span_15_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelement(0, 'span');
  }
}

export class MicrosyntaxComponent {
  items$: Observable<number[]> = of([1, 2]);
  items = [1, 2];
  user: Observable<string> = of('u');
  cond = true;
  a = true;
  track(index: number) {
    return index;
  }
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MicrosyntaxComponent, never> =
    function MicrosyntaxComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || MicrosyntaxComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MicrosyntaxComponent,
    'app-microsyntax',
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
      type: MicrosyntaxComponent,
      selectors: [['app-microsyntax']],
      decls: 16,
      vars: 20,
      consts: [
        ['elseBlock', ''],
        ['thenBlock', ''],
        ['tpl', ''],
        [4, 'ngFor', 'ngForOf', 'ngForTrackBy'],
        [4, 'ngIf', 'ngIfElse'],
        [4, 'ngIf', 'ngIfThen', 'ngIfElse'],
        [4, 'ngIf'],
        [4, 'ngFor', 'ngForOf'],
        [4, 'ngTemplateOutlet', 'ngTemplateOutletContext'],
      ],
      template: function MicrosyntaxComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtemplate(
            0,
            MicrosyntaxComponent_ng_template_0_Template,
            1,
            0,
            'ng-template',
            null,
            0,
            i0.ɵɵtemplateRefExtractor,
          )(
            2,
            MicrosyntaxComponent_ng_template_2_Template,
            1,
            0,
            'ng-template',
            null,
            1,
            i0.ɵɵtemplateRefExtractor,
          )(
            4,
            MicrosyntaxComponent_ng_template_4_Template,
            1,
            1,
            'ng-template',
            null,
            2,
            i0.ɵɵtemplateRefExtractor,
          )(6, MicrosyntaxComponent_ul_6_Template, 2, 3, 'ul', 3);
          i0.ɵɵpipe(7, 'async');
          i0.ɵɵtemplate(8, MicrosyntaxComponent_div_8_Template, 2, 0, 'div', 4)(
            9,
            MicrosyntaxComponent_div_9_Template,
            1,
            0,
            'div',
            5,
          )(10, MicrosyntaxComponent_div_10_Template, 2, 1, 'div', 6);
          i0.ɵɵpipe(11, 'async');
          i0.ɵɵtemplate(12, MicrosyntaxComponent_p_12_Template, 2, 3, 'p', 7)(
            13,
            MicrosyntaxComponent_p_13_Template,
            2,
            1,
            'p',
            3,
          )(14, MicrosyntaxComponent_p_14_Template, 2, 0, 'p', 6)(
            15,
            MicrosyntaxComponent_span_15_Template,
            1,
            0,
            'span',
            8,
          );
        }
        if (rf & 2) {
          const elseBlock_r10: any = i0.ɵɵreference(1);
          const thenBlock_r11: any = i0.ɵɵreference(3);
          const tpl_r12: any = i0.ɵɵreference(5);
          i0.ɵɵadvance(6);
          i0.ɵɵproperty('ngForOf', i0.ɵɵpipeBind1(7, 14, ctx.items$))('ngForTrackBy', ctx.track);
          i0.ɵɵadvance(2);
          i0.ɵɵproperty('ngIf', ctx.cond)('ngIfElse', elseBlock_r10);
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngIf', ctx.cond)('ngIfThen', thenBlock_r11)('ngIfElse', elseBlock_r10);
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngIf', i0.ɵɵpipeBind1(11, 16, ctx.user));
          i0.ɵɵadvance(2);
          i0.ɵɵproperty('ngForOf', ctx.items);
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngForOf', i0.ɵɵpureFunction0(18, _c0))('ngForTrackBy', ctx.track);
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngIf', ctx.a ? 'x;y' : 'z');
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngTemplateOutlet', tpl_r12)(
            'ngTemplateOutletContext',
            i0.ɵɵpureFunction0(19, _c1),
          );
        }
      },
      dependencies: [NgFor, NgIf, AsyncPipe],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MicrosyntaxComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-microsyntax',
                template: `
    <ng-template #elseBlock>no</ng-template>
    <ng-template #thenBlock>then</ng-template>
    <ng-template #tpl let-v>{{ v }}</ng-template>
    <ul *ngFor="let i of items$ | async as list; index as idx; trackBy: track">{{ i }} {{ idx }} {{ list.length }}</ul>
    <div *ngIf="cond else elseBlock">yes</div>
    <div *ngIf="cond; then thenBlock; else elseBlock"></div>
    <div *ngIf="user | async as u">{{ u }}</div>
    <p *ngFor="let item of items; let i = index, let last = last">{{ item }} {{ i }} {{ last }}</p>
    <p *ngFor="let item of [1, 2, 3]; trackBy: track">{{ item }}</p>
    <p *ngIf="a ? 'x;y' : 'z'">semicolon in a string</p>
    <span *ngTemplateOutlet="tpl; context: {$implicit: 1}"></span>
  `,
                standalone: true,
                imports: [AsyncPipe, NgFor, NgIf],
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
    i0.ɵsetClassDebugInfo(MicrosyntaxComponent, {
      className: 'MicrosyntaxComponent',
      filePath: 'microsyntax.component.ts',
      lineNumber: 23,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/microsyntax.component.ts",
      "category": "warning",
      "code": 8116,
      "messageText": "A structural directive `ngTemplateOutlet` was used in the template without a corresponding import in the component. Make sure that the directive is included in the `@Component.imports` array of this component. Find more at https://angular.dev/extended-diagnostics/NG8116",
      "span": {
        "start": 855,
        "end": 871
      }
    }
  ]
}

```