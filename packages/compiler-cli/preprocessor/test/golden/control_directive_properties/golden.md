# /out/controls.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class ControlsComponent {
  f: any;
  t = '';
  name = 'n';
  control: any;
  value = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ControlsComponent, never> =
    function ControlsComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ControlsComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ControlsComponent,
    'app-controls',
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
      type: ControlsComponent,
      selectors: [['app-controls']],
      decls: 12,
      vars: 12,
      consts: [
        [3, 'formField', 'title'],
        ['formControlName', 'first'],
        [3, 'formControlName'],
        [3, 'formControl'],
        [3, 'title'],
        ['ngModel', '', 'name', 'plain'],
        [3, 'ngModelChange', 'ngModel'],
        [3, 'ngModel'],
        [3, 'field'],
        [3, 'formField'],
        [3, 'formField', 'ngModel'],
      ],
      template: function ControlsComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'my-ctl', 0);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(1, 'input', 1);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'input', 2);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(3, 'input', 3);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelement(4, 'span', 4);
          i0.ɵɵelementStart(5, 'input', 5);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(6, 'input', 6);
          i0.ɵɵcontrolCreate();
          i0.ɵɵtwoWayListener(
            'ngModelChange',
            function ControlsComponent_Template_input_ngModelChange_6_listener($event: any): any {
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return $event;
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(7, 'select', 7);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelement(8, 'input', 8);
          i0.ɵɵelementContainerStart(9, 9);
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementContainerEnd();
          i0.ɵɵelementStart(10, 'textarea', 10);
          i0.ɵɵcontrolCreate();
          i0.ɵɵcontrolCreate();
          i0.ɵɵelementEnd();
          i0.ɵɵelement(11, 'span', 4);
        }
        if (rf & 2) {
          i0.ɵɵproperty('formField', ctx.f)('title', ctx.t);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('formControlName', ctx.name);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('formControl', ctx.control);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.t);
          i0.ɵɵadvance();
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵtwoWayProperty('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('field', ctx.f);
          i0.ɵɵadvance();
          i0.ɵɵproperty('formField', ctx.f);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('formField', ctx.f)('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.t);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ControlsComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-controls',
                template: `
    <my-ctl [formField]="f" [title]="t"></my-ctl>
    <input formControlName="first" />
    <input [formControlName]="name" />
    <input [formControl]="control" />
    <span [title]="t"></span>
    <input ngModel name="plain" />
    <input [(ngModel)]="value" />
    <select [ngModel]="value"></select>
    <input [field]="f" />
    <ng-container [formField]="f"></ng-container>
    <textarea [formField]="f" [ngModel]="value"></textarea>
    <span [title]="t"></span>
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
    i0.ɵsetClassDebugInfo(ControlsComponent, {
      className: 'ControlsComponent',
      filePath: 'controls.component.ts',
      lineNumber: 21,
    });
})();

```