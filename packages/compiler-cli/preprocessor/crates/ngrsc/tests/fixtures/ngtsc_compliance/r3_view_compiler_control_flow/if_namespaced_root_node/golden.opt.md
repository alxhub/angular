# /out/if_namespaced_root_node.ngtypecheck.ts
```ts
/**
 * TCB for /if_namespaced_root_node.ts
 * @generated
 */

import * as i0 from './if_namespaced_root_node';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
    if (this.expr /*78,82*/ /*78,82*/) {
    } else {
    }
  }
}

```

# /out/if_namespaced_root_node.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function MyApp_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceSVG();
    i0.ɵɵdomElement(0, 'svg', 0);
  }
}
function MyApp_Conditional_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵnamespaceMathML();
    i0.ɵɵdomElement(0, 'math', 1);
  }
}

export class MyApp {
  expr = true;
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
      decls: 2,
      vars: 1,
      consts: [
        ['foo', '1'],
        ['foo', '2'],
      ],
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, MyApp_Conditional_0_Template, 1, 0, 'svg', 0)(
            1,
            MyApp_Conditional_1_Template,
            1,
            0,
            'math',
            1,
          );
        }
        if (rf & 2) {
          i0.ɵɵconditional(ctx.expr ? 0 : 1);
        }
      },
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
    @if (expr) {
      <svg foo="1"></svg>
    } @else {
      <math foo="2"></math>
    }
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
    i0.ɵsetClassDebugInfo(MyApp, {
      className: 'MyApp',
      filePath: 'if_namespaced_root_node.ts',
      lineNumber: 12,
    });
})();

```