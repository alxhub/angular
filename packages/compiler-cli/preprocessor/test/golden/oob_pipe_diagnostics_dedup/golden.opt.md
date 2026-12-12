# /out/oob_pipe_diagnostics_dedup.ngtypecheck.ts
```ts
/**
 * TCB for /oob_pipe_diagnostics_dedup.ts
 * @generated
 */

import * as i0 from './oob_pipe_diagnostics_dedup';
import * as i1 from '@angular/core';

const _ctor1: <T = any>(init: Pick<i0.GenericDir<T>, 'dir'>) => i0.GenericDir<T> = null!;

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*222,248*/ = _ctor1({
      'dir': (0 as any).transform(
        /*242,246*/ this.value /*234,239*/ /*234,239*/,
      ) /*234,246*/ /*227,247*/,
    }); /*D:ignore*/
    _t1.dir /*228,231*/ = (0 as any).transform(
      /*242,246*/ this.value /*234,239*/ /*234,239*/,
    ) /*234,246*/ /*227,247*/;
    '' +
      (0 as any).transform(/*270,277*/ this.value /*262,267*/ /*262,267*/) /*262,277*/ +
      (0 as any).transform(/*296,301*/ this.value /*288,293*/ /*288,293*/) /*288,301*/;
  }
}

/* Diagnostics:
 - (242, 246) No pipe found with name 'nope'.
 - (270, 277) No pipe found with name 'missing'.
 - (296, 301) No pipe found with name 'async'.
To fix this, import the "AsyncPipe" class from "@angular/common" and add it to the "imports" array of the component.
*/

```

# /out/oob_pipe_diagnostics_dedup.ts
```ts
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class GenericDir<T> {
  dir!: T;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<GenericDir<any>, never> = function GenericDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || GenericDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    GenericDir<any>,
    '[dir]',
    never,
    { 'dir': { 'alias': 'dir'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: GenericDir,
      selectors: [['', 'dir', '']],
      inputs: { dir: 'dir' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(GenericDir, [{ type: Directive, args: [{ selector: '[dir]' }] }], null, {
        dir: [{ type: Input }],
      });
  }
}

export class MyApp {
  value = 1;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyApp, never> = function MyApp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyApp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MyApp,
    'my-app',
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
      selectors: [['my-app']],
      decls: 5,
      vars: 9,
      consts: [[3, 'dir']],
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'div', 0);
          i0.ɵɵpipe(1, 'nope');
          i0.ɵɵtext(2);
          i0.ɵɵpipe(3, 'missing');
          i0.ɵɵpipe(4, 'async');
        }
        if (rf & 2) {
          i0.ɵɵproperty('dir', i0.ɵɵpipeBind1(1, 3, ctx.value));
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate2(
            ' ',
            i0.ɵɵpipeBind1(3, 5, ctx.value),
            ' ',
            i0.ɵɵpipeBind1(4, 7, ctx.value),
            ' ',
          );
        }
      },
      dependencies: [GenericDir],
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
                selector: 'my-app',
                imports: [GenericDir],
                template: `
    <div [dir]="value | nope"></div>
    {{ value | missing }}
    {{ value | async }}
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
    i0.ɵsetClassDebugInfo(MyApp, {
      className: 'MyApp',
      filePath: 'oob_pipe_diagnostics_dedup.ts',
      lineNumber: 17,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/oob_pipe_diagnostics_dedup.ts",
      "category": "error",
      "code": 8004,
      "messageText": "No pipe found with name 'nope'.",
      "span": {
        "start": 242,
        "end": 246
      }
    },
    {
      "filePath": "/oob_pipe_diagnostics_dedup.ts",
      "category": "error",
      "code": 8004,
      "messageText": "No pipe found with name 'missing'.",
      "span": {
        "start": 270,
        "end": 277
      }
    },
    {
      "filePath": "/oob_pipe_diagnostics_dedup.ts",
      "category": "error",
      "code": 8004,
      "messageText": "No pipe found with name 'async'.\nTo fix this, import the \"AsyncPipe\" class from \"@angular/common\" and add it to the \"imports\" array of the component.",
      "span": {
        "start": 296,
        "end": 301
      }
    }
  ]
}

```