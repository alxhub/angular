# /out/unclosed.component.ngtypecheck.ts
```ts
/**
 * TCB for /unclosed.component.ts
 * @generated
 */

import * as i0 from './unclosed.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.UnclosedComponent) {
  if (true) {
    '' + this.a /*116,117*/ /*116,117*/;
    '' + this.a /*134,135*/ /*134,135*/;
    '' + this.a /*199,200*/ /*199,200*/ + 'x}}' /*207,212*/;
  }
}

```

# /out/unclosed.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class UnclosedComponent {
  a = 1;
  b = 2;
  c = 3;
  d = 4;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UnclosedComponent, never> =
    function UnclosedComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || UnclosedComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    UnclosedComponent,
    'app-unclosed',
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
      type: UnclosedComponent,
      selectors: [['app-unclosed']],
      decls: 6,
      vars: 5,
      consts: [
        [3, 'title'],
        [1, 'x', '{{', 'c'],
      ],
      template: function UnclosedComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'p', 0);
          i0.ɵɵtext(1);
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(2, 'span', 1);
          i0.ɵɵtext(3, '{{ c');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(4, 'i');
          i0.ɵɵtext(5);
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', i0.ɵɵinterpolate1('', ctx.a, ' and {{ b'));
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1('', ctx.a, ' and {{ b');
          i0.ɵɵadvance(4);
          i0.ɵɵtextInterpolate2('', ctx.a, ' ', 'x}}', ' {{ d');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UnclosedComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-unclosed',
                template: `
    <p title="{{ a }} and {{ b">{{ a }} and {{ b</p>
    <span class="x {{ c">{{ c</span>
    <i>{{ a }} {{ 'x}}' }} {{ d</i>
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
    i0.ɵsetClassDebugInfo(UnclosedComponent, {
      className: 'UnclosedComponent',
      filePath: 'unclosed.component.ts',
      lineNumber: 12,
    });
})();

```