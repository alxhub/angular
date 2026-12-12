# /out/template_with_structural_directive.ngtypecheck.ts
```ts
/**
 * TCB for /template_with_structural_directive.ts
 * @generated
 */

import * as i0 from './template_with_structural_directive';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyComponent) {
  if (true) {
  }
}

/* Diagnostics:
 - (113, 117) The `*ngIf` directive was used in the template, but neither the `NgIf` directive nor the `CommonModule` was imported. Use Angular's built-in control flow @if or make sure that either the `NgIf` directive or the `CommonModule` is included in the `@Component.imports` array of this component. Find more at https://angular.dev/extended-diagnostics/NG8103
*/

```

# /out/template_with_structural_directive.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function MyComponent_0_ng_template_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'Content');
  }
}
function MyComponent_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomTemplate(0, MyComponent_0_ng_template_0_Template, 1, 0, 'ng-template');
  }
}

export class MyComponent {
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
      consts: [[4, 'ngIf']],
      template: function MyComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomTemplate(0, MyComponent_0_Template, 1, 0, null, 0);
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
  <ng-template *ngIf="true">Content</ng-template>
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
      filePath: 'template_with_structural_directive.ts',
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
      "filePath": "/template_with_structural_directive.ts",
      "category": "warning",
      "code": 8103,
      "messageText": "NG8103: The `*ngIf` directive was used in the template, but neither the `NgIf` directive nor the `CommonModule` was imported. Use Angular's built-in control flow @if or make sure that either the `NgIf` directive or the `CommonModule` is included in the `@Component.imports` array of this component. Find more at https://angular.dev/extended-diagnostics/NG8103",
      "span": {
        "start": 113,
        "end": 117
      }
    }
  ]
}

```