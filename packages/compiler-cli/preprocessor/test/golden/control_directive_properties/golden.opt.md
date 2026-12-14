# /out/controls.component.ngtypecheck.ts
```ts
/**
 * TCB for /controls.component.ts
 * @generated
 */

import * as i0 from './controls.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ControlsComponent) {
  if (true) {
    this.f; /*124,125*/ /*124,125*/
    this.t; /*136,137*/ /*136,137*/
    this.name; /*217,221*/ /*217,221*/
    this.control; /*252,259*/ /*252,259*/
    this.t; /*283,284*/ /*283,284*/
    this.value; /*353,358*/ /*353,358*/
    var _t1 /*333,362*/ = document.createElement('input'); /*333,362*/ /*333,362*/
    _t1.addEventListener(/*342,349*/ 'ngModelChange', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t1>($event.target);
      this.value; /*353,358*/ /*353,358*/
    }); /*340,359*/
    this.value; /*386,391*/ /*386,391*/
    this.f; /*423,424*/ /*423,424*/
    this.f; /*460,461*/ /*460,461*/
    this.f; /*506,507*/ /*506,507*/
    this.value; /*520,525*/ /*520,525*/
    this.t; /*558,559*/ /*558,559*/
  }
}

/* Diagnostics:
 - (103, 139) 'my-ctl' is not a known element:
1. If 'my-ctl' is an Angular component, then verify that it is included in the '@Component.imports' of this component.
2. If 'my-ctl' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.
 - (111, 126) Can't bind to 'formField' since it isn't a known property of 'my-ctl'.
1. If 'my-ctl' is an Angular component and it has 'formField' input, then verify that it is included in the '@Component.imports' of this component.
2. If 'my-ctl' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.
3. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component.
 - (198, 222) Can't bind to 'formControlName' since it isn't a known property of 'input'.
 - (237, 260) Can't bind to 'formControl' since it isn't a known property of 'input'.
 - (340, 359) Can't bind to 'ngModel' since it isn't a known property of 'input'.
 - (375, 392) Can't bind to 'ngModel' since it isn't a known property of 'select'.
 - (414, 425) Can't bind to 'field' since it isn't a known property of 'input'.
 - (447, 462) Can't bind to 'formField' since it isn't a known property of 'ng-container'.
1. If 'formField' is an Angular directive, then add 'CommonModule' to the '@Component.imports' of this component.
2. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component.
 - (493, 508) Can't bind to 'formField' since it isn't a known property of 'textarea'.
 - (509, 526) Can't bind to 'ngModel' since it isn't a known property of 'textarea'.
*/

```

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
          i0.ɵɵdomElementStart(0, 'my-ctl', 0);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(1, 'input', 1);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(2, 'input', 2);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(3, 'input', 3);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElement(4, 'span', 4);
          i0.ɵɵdomElementStart(5, 'input', 5);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(6, 'input', 6);
          i0.ɵɵcontrolCreate();
          i0.ɵɵtwoWayListener(
            'ngModelChange',
            function ControlsComponent_Template_input_ngModelChange_6_listener($event: any): any {
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return $event;
            },
          );
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(7, 'select', 7);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElement(8, 'input', 8);
          i0.ɵɵdomElementContainerStart(9, 9);
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementContainerEnd();
          i0.ɵɵdomElementStart(10, 'textarea', 10);
          i0.ɵɵcontrolCreate();
          i0.ɵɵcontrolCreate();
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElement(11, 'span', 4);
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('formField', ctx.f)('title', ctx.t);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('formControlName', ctx.name);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('formControl', ctx.control);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.t);
          i0.ɵɵadvance();
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵtwoWayProperty('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('field', ctx.f);
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('formField', ctx.f);
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('formField', ctx.f)('ngModel', ctx.value);
          i0.ɵɵcontrol();
          i0.ɵɵcontrol();
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.t);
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

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8001,
      "messageText": "'my-ctl' is not a known element:\n1. If 'my-ctl' is an Angular component, then verify that it is included in the '@Component.imports' of this component.\n2. If 'my-ctl' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message. Find more at https://next.angular.dev/errors/NG8001",
      "span": {
        "start": 103,
        "end": 139
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'formField' since it isn't a known property of 'my-ctl'.\n1. If 'my-ctl' is an Angular component and it has 'formField' input, then verify that it is included in the '@Component.imports' of this component.\n2. If 'my-ctl' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.\n3. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 111,
        "end": 126
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'formControlName' since it isn't a known property of 'input'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 198,
        "end": 222
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'formControl' since it isn't a known property of 'input'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 237,
        "end": 260
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'ngModel' since it isn't a known property of 'input'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 340,
        "end": 359
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'ngModel' since it isn't a known property of 'select'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 375,
        "end": 392
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'field' since it isn't a known property of 'input'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 414,
        "end": 425
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'formField' since it isn't a known property of 'ng-container'.\n1. If 'formField' is an Angular directive, then add 'CommonModule' to the '@Component.imports' of this component.\n2. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 447,
        "end": 462
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'formField' since it isn't a known property of 'textarea'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 493,
        "end": 508
      }
    },
    {
      "filePath": "/controls.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'ngModel' since it isn't a known property of 'textarea'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 509,
        "end": 526
      }
    }
  ]
}

```