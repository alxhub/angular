# /out/app.component.ngtypecheck.ts
```ts
/**
 * TCB for /app.component.ts
 * @generated
 */

import * as i0 from './app.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.AppComponent) {
  if (true) {
  }
}

/* Diagnostics:
 - (260, 277) 'foo-bar' is not a known element:
1. If 'foo-bar' is an Angular component, then verify that it is included in the '@Component.imports' of this component.
2. If 'foo-bar' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.
*/

```

# /out/app.component.ts
```ts
import { Component, Directive } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class DirAttr {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DirAttr, never> = function DirAttr_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DirAttr)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    DirAttr,
    '[dirAttr]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: DirAttr, selectors: [['', 'dirAttr', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DirAttr,
        [{ type: Directive, args: [{ selector: '[dirAttr]' }] }],
        null,
        null,
      );
  }
}

export class KnownEl {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<KnownEl, never> = function KnownEl_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || KnownEl)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    KnownEl,
    'known-el',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: KnownEl, selectors: [['known-el']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        KnownEl,
        [{ type: Directive, args: [{ selector: 'known-el' }] }],
        null,
        null,
      );
  }
}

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
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: AppComponent,
      selectors: [['app-root']],
      decls: 3,
      vars: 0,
      consts: [['dirAttr', '']],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'foo-bar', 0)(1, 'known-el', 0)(2, 'div', 0);
        }
      },
      dependencies: [DirAttr, KnownEl],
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
                imports: [DirAttr, KnownEl],
                template: `
    <foo-bar dirAttr></foo-bar>
    <known-el dirAttr></known-el>
    <div dirAttr></div>
  `,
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
      filePath: 'app.component.ts',
      lineNumber: 18,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8001,
      "messageText": "'foo-bar' is not a known element:\n1. If 'foo-bar' is an Angular component, then verify that it is included in the '@Component.imports' of this component.\n2. If 'foo-bar' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message. Find more at https://next.angular.dev/errors/NG8001",
      "span": {
        "start": 260,
        "end": 277
      }
    }
  ]
}

```