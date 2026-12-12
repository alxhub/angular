# /out/defer_extends_clause_deps.ts
```ts
import { Directive } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class DeferDep {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DeferDep, never> = function DeferDep_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DeferDep)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DeferDep,
    'defer-dep',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: DeferDep, selectors: [['defer-dep']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DeferDep,
        [{ type: Directive, args: [{ selector: 'defer-dep' }] }],
        null,
        null,
      );
  }
}

export class BaseCmp {}

```

# /out/defer_extends_clause.ngtypecheck.ts
```ts
/**
 * TCB for /defer_extends_clause.ts
 * @generated
 */

import * as i0 from './defer_extends_clause';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
  }
}

```

# /out/defer_extends_clause.ts
```ts
import { Component } from '@angular/core';
import { DeferDep, BaseCmp } from './defer_extends_clause_deps';
// @ts-ignore
import * as i0 from '@angular/core';

const MyApp_Defer_1_DepsFn = (): any => [DeferDep];
function MyApp_Defer_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelement(0, 'defer-dep');
  }
}

export class MyApp extends BaseCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyApp, never> =
    // @ts-ignore
    /*@__PURE__*/ ((): any => {
      let ɵMyApp_BaseFactory: any;
      return function MyApp_Factory(__ngFactoryType__: any): any {
        return (ɵMyApp_BaseFactory || (ɵMyApp_BaseFactory = i0.ɵɵgetInheritedFactory(MyApp)))(
          __ngFactoryType__ || MyApp,
        );
      };
    })();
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
      features: [i0.ɵɵInheritDefinitionFeature],
      decls: 3,
      vars: 0,
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomTemplate(0, MyApp_Defer_0_Template, 1, 0);
          i0.ɵɵdefer(1, 0, MyApp_Defer_1_DepsFn);
          i0.ɵɵdeferOnIdle();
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
    @defer {
      <defer-dep/>
    }
  `,
                imports: [DeferDep],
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
      filePath: 'defer_extends_clause.ts',
      lineNumber: 12,
    });
})();

```