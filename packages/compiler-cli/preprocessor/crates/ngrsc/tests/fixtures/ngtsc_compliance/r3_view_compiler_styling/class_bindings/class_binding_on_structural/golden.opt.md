# /out/class_binding_on_structural.ngtypecheck.ts
```ts
/**
 * TCB for /class_binding_on_structural.ts
 * @generated
 */

import * as i0 from './class_binding_on_structural';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyComponent) {
  if (true) {
    {
      this.field /*130,135*/ /*130,135*/;
    }
  }
}

/* Diagnostics:
 - (105, 109) The `*ngIf` directive was used in the template, but neither the `NgIf` directive nor the `CommonModule` was imported. Use Angular's built-in control flow @if or make sure that either the `NgIf` directive or the `CommonModule` is included in the `@Component.imports` array of this component. Find more at https://angular.dev/extended-diagnostics/NG8103
*/

```

# /out/class_binding_on_structural.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function MyComponent_div_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElement(0, 'div');
  }
  if (rf & 2) {
    const ctx_r0: any = i0.ɵɵnextContext();
    i0.ɵɵclassProp('bar', ctx_r0.field);
  }
}

export class MyComponent {
  field!: any;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyComponent, never> = function MyComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MyComponent,
    'my-component',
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
      type: MyComponent,
      selectors: [['my-component']],
      decls: 1,
      vars: 1,
      consts: [[3, 'bar', 4, 'ngIf']],
      template: function MyComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomTemplate(0, MyComponent_div_0_Template, 1, 2, 'div', 0);
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('ngIf', true);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'my-component',
                template: `
		<div *ngIf="true" [class.bar]="field"></div>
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
    i0.ɵsetClassDebugInfo(MyComponent, {
      className: 'MyComponent',
      filePath: 'class_binding_on_structural.ts',
      lineNumber: 9,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/class_binding_on_structural.ts",
      "category": "warning",
      "code": 8103,
      "messageText": "NG8103: The `*ngIf` directive was used in the template, but neither the `NgIf` directive nor the `CommonModule` was imported. Use Angular's built-in control flow @if or make sure that either the `NgIf` directive or the `CommonModule` is included in the `@Component.imports` array of this component. Find more at https://angular.dev/extended-diagnostics/NG8103",
      "span": {
        "start": 105,
        "end": 109
      }
    }
  ]
}

```