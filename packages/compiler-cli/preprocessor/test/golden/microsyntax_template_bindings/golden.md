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
      dependencies: i0.ɵɵgetComponentDepsFactory(MicrosyntaxComponent, [AsyncPipe, NgFor, NgIf]),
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