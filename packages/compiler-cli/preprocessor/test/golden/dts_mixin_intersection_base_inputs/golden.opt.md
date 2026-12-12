# /out/app.component.ngtypecheck.ts
```ts
/**
 * TCB for /app.component.ts
 * @generated
 */

import * as i0 from './app.component';
import * as i1 from 'material-lib';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.AppComponent) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*178,223*/ = null! as i1.MatIntersection; /*T:VAE*/
    _t1.value /*197,202*/ = 1 /*205,206*/ /*196,207*/;
    _t1.extra /*209,214*/ = true /*217,221*/ /*208,222*/;
    var _t2 /*T:DIR:0*/ /*247,278*/ = null! as i1.MatParenthesized; /*T:VAE*/
    _t2.value /*267,272*/ = 2 /*275,276*/ /*266,277*/;
    var _t3 /*T:DIR:0*/ /*303,329*/ = null! as i1.MatVariable; /*T:VAE*/
    _t3.value /*318,323*/ = 3 /*326,327*/ /*317,328*/;
  }
}

```

# /out/app.component.ts
```ts
import { Component } from '@angular/core';
import { MatIntersection, MatParenthesized, MatVariable } from 'material-lib';
// @ts-ignore
import * as i0 from '@angular/core';

export class AppComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never> = function AppComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AppComponent,
    'app-root',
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
      type: AppComponent,
      selectors: [['app-root']],
      decls: 3,
      vars: 4,
      consts: [
        [3, 'value', 'extra'],
        [3, 'value'],
      ],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'mat-intersection', 0)(1, 'mat-parenthesized', 1)(2, 'mat-variable', 1);
        }
        if (rf & 2) {
          i0.ɵɵproperty('value', 1)('extra', true);
          i0.ɵɵadvance();
          i0.ɵɵproperty('value', 2);
          i0.ɵɵadvance();
          i0.ɵɵproperty('value', 3);
        }
      },
      dependencies: [MatIntersection, MatParenthesized, MatVariable],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AppComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-root',
                template: `
    <mat-intersection [value]="1" [extra]="true"></mat-intersection>
    <mat-parenthesized [value]="2"></mat-parenthesized>
    <mat-variable [value]="3"></mat-variable>
  `,
                imports: [MatIntersection, MatParenthesized, MatVariable],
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
    i0.ɵsetClassDebugInfo(AppComponent, {
      className: 'AppComponent',
      filePath: 'app.component.ts',
      lineNumber: 13,
    });
})();

```