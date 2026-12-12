# /out/ngsp.component.ngtypecheck.ts
```ts
/**
 * TCB for /ngsp.component.ts
 * @generated
 */

import * as i0 from './ngsp.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.NgspComponent) {
  if (true) {
    '' + this.v /*126,127*/ /*126,127*/;
  }
}

/*tcb2*/
function _tcb2(this: i0.NgspPreservedComponent) {
  if (true) {
  }
}

```

# /out/ngsp.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class NgspComponent {
  v = 1;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NgspComponent, never> = function NgspComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NgspComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NgspComponent,
    'app-ngsp',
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
      type: NgspComponent,
      selectors: [['app-ngsp']],
      decls: 7,
      vars: 1,
      template: function NgspComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'b');
          i0.ɵɵtext(1, 'a');
          i0.ɵɵdomElementEnd();
          i0.ɵɵtext(2, ' ');
          i0.ɵɵdomElementStart(3, 'b');
          i0.ɵɵtext(4, 'b');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(5, 'span');
          i0.ɵɵtext(6);
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance(6);
          i0.ɵɵtextInterpolate1('', ctx.v, ' x');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NgspComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-ngsp',
                template: `<b>a</b>&ngsp;<b>b</b> <span>{{ v }}&ngsp;&ngsp;x</span>`,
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
    i0.ɵsetClassDebugInfo(NgspComponent, {
      className: 'NgspComponent',
      filePath: 'ngsp.component.ts',
      lineNumber: 8,
    });
})();

export class NgspPreservedComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NgspPreservedComponent, never> =
    function NgspPreservedComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || NgspPreservedComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NgspPreservedComponent,
    'app-ngsp-preserved',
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
      type: NgspPreservedComponent,
      selectors: [['app-ngsp-preserved']],
      decls: 5,
      vars: 0,
      template: function NgspPreservedComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'b');
          i0.ɵɵtext(1, 'a');
          i0.ɵɵdomElementEnd();
          i0.ɵɵtext(2, ' ');
          i0.ɵɵdomElementStart(3, 'b');
          i0.ɵɵtext(4, 'b');
          i0.ɵɵdomElementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NgspPreservedComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-ngsp-preserved',
                template: `<b>a</b>&ngsp;<b>b</b>`,
                standalone: true,
                preserveWhitespaces: true,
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
    i0.ɵsetClassDebugInfo(NgspPreservedComponent, {
      className: 'NgspPreservedComponent',
      filePath: 'ngsp.component.ts',
      lineNumber: 18,
    });
})();

```