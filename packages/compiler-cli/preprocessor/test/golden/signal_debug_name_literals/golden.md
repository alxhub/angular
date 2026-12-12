# /out/app.ts
```ts
import { Component, computed, signal } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// The implicit `debugName` is a string literal of the member's name as written, so a quoted name
// keeps (and escapes) its quotes, and an empty options literal receives only the spread.
export class App {
  count = signal(
    0,
    ...((ngDevMode ? [{ debugName: 'count' }] : /* istanbul ignore next */ []) as []),
  );
  empty = computed(() => this.count() * 2, {
    ...(ngDevMode ? { debugName: 'empty' } : /* istanbul ignore next */ {}),
  });
  'quoted-name' = signal(
    '',
    ...((ngDevMode ? [{ debugName: "'quoted-name'" }] : /* istanbul ignore next */ []) as []),
  );
  "it's" = signal(
    1,
    ...((ngDevMode ? [{ debugName: '"it\'s"' }] : /* istanbul ignore next */ []) as []),
  );
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<App, never> = function App_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || App)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    App,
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
      type: App,
      selectors: [['app-root']],
      decls: 0,
      vars: 0,
      template: function App_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        App,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-root',
                template: '',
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
    i0.ɵsetClassDebugInfo(App, { className: 'App', filePath: 'app.ts', lineNumber: 9 });
})();

```