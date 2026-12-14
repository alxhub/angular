# /out/implicit.component.ngtypecheck.ts
```ts
/**
 * TCB for /implicit.component.ts
 * @generated
 */

import * as i0 from './implicit.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ImplicitComponent) {
  if (true) {
  }
}

```

# /out/implicit.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class ImplicitComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ImplicitComponent, never> =
    function ImplicitComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ImplicitComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ImplicitComponent,
    'app-implicit',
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
      type: ImplicitComponent,
      selectors: [['app-implicit']],
      decls: 32,
      vars: 0,
      consts: [
        ['label', 'a'],
        ['label', 'b'],
      ],
      template: function ImplicitComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'dl')(1, 'dt');
          i0.ɵɵtext(2, 'term');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(3, 'dd');
          i0.ɵɵtext(4, 'def');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(5, 'dt');
          i0.ɵɵtext(6, 'term2');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(7, 'dd');
          i0.ɵɵtext(8, 'def2');
          i0.ɵɵdomElementEnd()();
          i0.ɵɵdomElementStart(9, 'ruby');
          i0.ɵɵtext(10, 'a');
          i0.ɵɵdomElementStart(11, 'rb');
          i0.ɵɵtext(12, 'b');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(13, 'rt');
          i0.ɵɵtext(14, 'c');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(15, 'rtc');
          i0.ɵɵtext(16, 'd');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(17, 'rp');
          i0.ɵɵtext(18, '(');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(19, 'rt');
          i0.ɵɵtext(20, 'e');
          i0.ɵɵdomElementEnd()();
          i0.ɵɵdomElementStart(21, 'select')(22, 'optgroup', 0)(23, 'option');
          i0.ɵɵtext(24, '1');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(25, 'optgroup', 1)(26, 'option');
          i0.ɵɵtext(27, '2');
          i0.ɵɵdomElementEnd()()()();
          i0.ɵɵdomElementStart(28, 'p');
          i0.ɵɵtext(29, 'para');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(30, 'div');
          i0.ɵɵtext(31, 'block');
          i0.ɵɵdomElementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ImplicitComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-implicit',
                template: `
    <dl><dt>term<dd>def<dt>term2<dd>def2</dl>
    <ruby>a<rb>b<rt>c<rtc>d<rp>(<rt>e</ruby>
    <select><optgroup label="a"><option>1<optgroup label="b"><option>2</select>
    <p>para<div>block</div>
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
    i0.ɵsetClassDebugInfo(ImplicitComponent, {
      className: 'ImplicitComponent',
      filePath: 'implicit.component.ts',
      lineNumber: 13,
    });
})();

```