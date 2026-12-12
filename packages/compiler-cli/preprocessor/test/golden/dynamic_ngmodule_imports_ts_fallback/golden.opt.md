# /out/app.module.ts
```ts
import { Component, NgModule } from '@angular/core';
import { LocalModule, MyDirective } from './local.module';
import { conditionalFlag } from './config';
// @ts-ignore
import * as i0 from '@angular/core';

declare const DYNAMIC_MODULES: any[];

const moduleExports = conditionalFlag() ? [LocalModule] : [];
const directiveExports = conditionalFlag() ? [] : [MyDirective];

export class AppComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never> = function AppComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AppComponent,
    'app-root',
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
      type: AppComponent,
      selectors: [['app-root']],
      standalone: false,
      decls: 1,
      vars: 0,
      consts: [['myDir', '']],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'div', 0);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AppComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-root',
                template: '<div myDir></div>',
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
    i0.ɵsetClassDebugInfo(AppComponent, {
      className: 'AppComponent',
      filePath: 'app.module.ts',
      lineNumber: 15,
    });
})();

@NgModule({
  declarations: [AppComponent],
  imports: [LocalModule, ...DYNAMIC_MODULES],
})
export class AppModule {}

@NgModule({
  exports: [...directiveExports, ...moduleExports],
})
export class ConditionalExportsModule {}

```

# /out/local.module.ts
```ts
import { Directive, NgModule } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class MyDirective {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyDirective, never> = function MyDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyDirective)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    MyDirective,
    '[myDir]',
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
      type: MyDirective,
      selectors: [['', 'myDir', '']],
      standalone: false,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[myDir]',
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

export class LocalModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LocalModule, never> = function LocalModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LocalModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<
    LocalModule,
    [typeof MyDirective],
    never,
    [typeof MyDirective]
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: LocalModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<LocalModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({});
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LocalModule,
        [
          {
            type: NgModule,
            args: [
              {
                declarations: [MyDirective],
                exports: [MyDirective],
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
    i0.ɵɵsetNgModuleScope(LocalModule, { declarations: [MyDirective], exports: [MyDirective] });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Value at position 1 in the NgModule.imports of AppModule is not a reference\n  Value could not be determined statically.",
      "span": {
        "start": 503,
        "end": 536
      }
    },
    {
      "filePath": "/app.module.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Value at position 0 in the NgModule.exports of ConditionalExportsModule is not a reference\n  Value could not be determined statically.",
      "span": {
        "start": 591,
        "end": 630
      }
    }
  ]
}

```