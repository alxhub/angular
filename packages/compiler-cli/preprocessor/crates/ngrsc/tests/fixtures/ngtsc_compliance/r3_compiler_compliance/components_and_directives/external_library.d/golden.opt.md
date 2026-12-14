# /out/library_exports.ngtypecheck.ts
```ts
/**
 * TCB for /library_exports.ts
 * @generated
 */

import * as i0 from './library_exports';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TestComponent) {
  if (true) {
  }
}

```

# /out/library_exports.ts
```ts
// This test verifies that a directive from an external library is emitted using its declared name,
// even in the presence of alias exports that could have been chosen.
// See https://github.com/angular/angular/issues/41277.
import { Component, NgModule } from '@angular/core';
import { LibModule } from 'external_library';
// @ts-ignore
import * as i0 from '@angular/core';
// @ts-ignore
import * as i1 from 'external_library';

export class TestComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TestComponent, never> = function TestComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TestComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TestComponent,
    'ng-component',
    never,
    {},
    {},
    never,
    never,
    false,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: TestComponent,
      selectors: [['ng-component']],
      standalone: false,
      decls: 1,
      vars: 0,
      template: function TestComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'lib-dir');
        }
      },
      dependencies: [i1.LibDirective],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TestComponent,
        [
          {
            type: Component,
            args: [
              {
                template: `
    <lib-dir></lib-dir>
  `,
                standalone: false,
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
    i0.ɵsetClassDebugInfo(TestComponent, {
      className: 'TestComponent',
      filePath: 'library_exports.ts',
      lineNumber: 13,
    });
})();

export class TestModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TestModule, never> = function TestModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TestModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<
    TestModule,
    [typeof TestComponent],
    [typeof LibModule],
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: TestModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<TestModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({ imports: [LibModule] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TestModule,
        [
          {
            type: NgModule,
            args: [
              {
                declarations: [TestComponent],
                imports: [LibModule],
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(TestModule, { declarations: [TestComponent], imports: [LibModule] });
})();

```