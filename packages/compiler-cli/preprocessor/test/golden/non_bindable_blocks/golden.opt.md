# /out/nonbindable.component.ngtypecheck.ts
```ts
/**
 * TCB for /nonbindable.component.ts
 * @generated
 */

import * as i0 from './nonbindable.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.NonBindableComponent) {
  if (true) {
  }
}

```

# /out/nonbindable.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class NonBindableComponent {
  a = 1;
  y = 2;
  t = 3;
  l = [1];
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NonBindableComponent, never> =
    function NonBindableComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || NonBindableComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NonBindableComponent,
    'app-non-bindable',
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
      type: NonBindableComponent,
      selectors: [['app-non-bindable']],
      decls: 19,
      vars: 0,
      consts: [['title', '{{ t }}']],
      template: function NonBindableComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div');
          i0.ɵɵdisableBindings();
          i0.ɵɵtext(1, '@if (a) {');
          i0.ɵɵtext(2, 'x {{ y }}');
          i0.ɵɵtext(3, '}');
          i0.ɵɵtext(4, '@else {');
          i0.ɵɵtext(5, 'z');
          i0.ɵɵtext(6, '}');
          i0.ɵɵdomElementStart(7, 'span', 0);
          i0.ɵɵdisableBindings();
          i0.ɵɵtext(8, 's');
          i0.ɵɵenableBindings();
          i0.ɵɵdomElementEnd();
          i0.ɵɵtext(9, '@let v = a + 1 ;');
          i0.ɵɵtext(10, '@for (i of l; track i) {');
          i0.ɵɵdomElementStart(11, 'b');
          i0.ɵɵtext(12, '{{ i }}');
          i0.ɵɵdomElementEnd();
          i0.ɵɵtext(13, '}');
          i0.ɵɵtext(14, '@switch (a) {');
          i0.ɵɵtext(15, '@case (1) {');
          i0.ɵɵtext(16, 'c');
          i0.ɵɵtext(17, '}');
          i0.ɵɵtext(18, '}');
          i0.ɵɵenableBindings();
          i0.ɵɵdomElementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NonBindableComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-non-bindable',
                template: `<div ngNonBindable>@if (a) {x {{ y }}} @else {z}<span ngNonBindable title="{{ t }}">s</span>@let v =  a + 1 ;@for (i of l; track i) {<b>{{ i }}</b>}@switch (a) { @case (1) {c} }{a, select, x {X} other {O}}<!-- c --><script>bad()</script><style>.x{}</style></div>`,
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
    i0.ɵsetClassDebugInfo(NonBindableComponent, {
      className: 'NonBindableComponent',
      filePath: 'nonbindable.component.ts',
      lineNumber: 8,
    });
})();

```