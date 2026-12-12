# /out/host_bindings_primitive_names.ngtypecheck.ts
```ts
/**
 * TCB for /host_bindings_primitive_names.ts
 * @generated
 */

import * as i0 from './host_bindings_primitive_names';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.HostBindingDir) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    true /*146,150*/;
    false /*175,180*/;
    this.true /*261,268*/ /*261,268*/;
    this.false /*298,305*/ /*298,305*/;
    this.other /*336,343*/ /*336,343*/;
  }
}

```

# /out/host_bindings_primitive_names.ts
```ts
import { Directive, HostBinding, NgModule } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class HostBindingDir {
  true: any;
  false: any;
  other: any;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<HostBindingDir, never> = function HostBindingDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || HostBindingDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    HostBindingDir,
    '[hostBindingDir]',
    never,
    {},
    {},
    never,
    never,
    false,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: HostBindingDir,
      selectors: [['', 'hostBindingDir', '']],
      hostVars: 10,
      hostBindings: function HostBindingDir_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵclassProp('a', true)('b', false)('c', ctx.true)('d', ctx.false)('e', ctx.other);
        }
      },
      standalone: false,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        HostBindingDir,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[hostBindingDir]',
                host: {
                  '[class.a]': 'true',
                  '[class.b]': 'false',
                },
                standalone: false,
              },
            ],
          },
        ],
        null,
        {
          true: [{ type: HostBinding, args: ['class.c'] }],
          false: [{ type: HostBinding, args: ['class.d'] }],
          other: [{ type: HostBinding, args: ['class.e'] }],
        },
      );
  }
}

export class MyModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyModule, never> = function MyModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<MyModule, [typeof HostBindingDir], never, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: MyModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<MyModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({});
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyModule,
        [{ type: NgModule, args: [{ declarations: [HostBindingDir] }] }],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(MyModule, { declarations: [HostBindingDir] });
})();

```