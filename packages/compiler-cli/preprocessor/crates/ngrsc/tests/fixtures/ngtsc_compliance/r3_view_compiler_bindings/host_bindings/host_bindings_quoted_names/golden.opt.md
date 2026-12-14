# /out/host_bindings_quoted_names.ngtypecheck.ts
```ts
/**
 * TCB for /host_bindings_quoted_names.ts
 * @generated
 */

import * as i0 from './host_bindings_quoted_names';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.HostBindingDir) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this['is-a' /*183,190*/] /*183,190*/;
    this['is-"b"' /*222,229*/] /*222,229*/;
    this['"is-c"' /*263,270*/] /*263,270*/;
  }
}

```

# /out/host_bindings_quoted_names.ts
```ts
import { Directive, HostBinding, NgModule } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class HostBindingDir {
  'is-a': any;
  'is-"b"': any;
  '"is-c"': any;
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
      hostVars: 6,
      hostBindings: function HostBindingDir_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵclassProp('a', ctx['is-a'])('b', ctx['is-"b"'])('c', ctx['"is-c"']);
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
                standalone: false,
              },
            ],
          },
        ],
        null,
        {
          'is-a': [{ type: HostBinding, args: ['class.a'] }],
          'is-"b"': [{ type: HostBinding, args: ['class.b'] }],
          '"is-c"': [{ type: HostBinding, args: ['class.c'] }],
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