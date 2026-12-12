# /out/inline_object_literal_access.ngtypecheck.ts
```ts
/**
 * TCB for /inline_object_literal_access.ts
 * @generated
 */

import * as i0 from './inline_object_literal_access';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.Greeting) {
  if (true) {
    ({ 'one' /*91,94*/: 'Hello' /*96,103*/, 'two' /*105,108*/: 'Hola' /*110,116*/ }) /*90,117*/[
      this
        .type /*118,122*/
        () /*118,124*/
    ] /*90,125*/;
  }
}

```

# /out/inline_object_literal_access.ts
```ts
import { Component, input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (): any => ({ one: 'Hello', two: 'Hola' });

export class Greeting {
  readonly type = input<'one' | 'two'>(
    'one',
    ...((ngDevMode ? [{ debugName: 'type' }] : /* istanbul ignore next */ []) as []),
  );
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Greeting, never> = function Greeting_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Greeting)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    Greeting,
    'ng-component',
    never,
    { 'type': { 'alias': 'type'; 'required': false; 'isSignal': true } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: Greeting,
      selectors: [['ng-component']],
      inputs: { type: [1, 'type'] },
      decls: 1,
      vars: 2,
      consts: [[3, 'title']],
      template: function Greeting_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'span', 0);
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', i0.ɵɵpureFunction0(1, _c0)[ctx.type()]);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Greeting,
        [
          {
            type: Component,
            args: [
              {
                template: `<span [title]="{one: 'Hello', two: 'Hola'}[type()]"></span>`,
              },
            ],
          },
        ],
        null,
        { type: [{ type: i0.Input, args: [{ isSignal: true, alias: 'type', required: false }] }] },
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(Greeting, {
      className: 'Greeting',
      filePath: 'inline_object_literal_access.ts',
      lineNumber: 6,
    });
})();

```