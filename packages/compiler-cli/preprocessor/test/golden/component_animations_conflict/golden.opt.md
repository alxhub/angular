# /out/app.ngtypecheck.ts
```ts
/**
 * TCB for /app.ts
 * @generated
 */

import * as i0 from './app';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.Conflict) {
  if (true) {
    if (this.show /*208,212*/ /*208,212*/) {
    }
  }
}

/*tcb2*/
function _tcb2(this: i0.BoundConflict) {
  if (true) {
    this.cls /*455,458*/ /*455,458*/;
  }
}

/*tcb3*/
function _tcb3(this: i0.Legacy) {
  if (true) {
    this.state /*638,643*/ /*638,643*/;
  }
}

/*tcb4*/
function _tcb4(this: i0.Modern) {
  if (true) {
  }
}

```

# /out/app.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// NG2027: legacy `animations` together with `animate.enter`; the component is not compiled.
export class Conflict {
  show = true;
}

// NG2027: a bound `[animate.leave]` counts as well.
export class BoundConflict {
  cls = 'out';
}

// No error: legacy animations alone.
export class Legacy {
  state = 'in';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Legacy, never> = function Legacy_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Legacy)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    Legacy,
    'legacy',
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
      type: Legacy,
      selectors: [['legacy']],
      decls: 1,
      vars: 1,
      template: function Legacy_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'div');
        }
        if (rf & 2) {
          i0.ɵɵproperty('@fade', ctx.state);
        }
      },
      encapsulation: 2,
      data: { animation: [] },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Legacy,
        [
          {
            type: Component,
            args: [
              {
                selector: 'legacy',
                animations: [],
                template: '<div [@fade]="state"></div>',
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
    i0.ɵsetClassDebugInfo(Legacy, { className: 'Legacy', filePath: 'app.ts', lineNumber: 29 });
})();

// No error: `animate.enter` alone.
export class Modern {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Modern, never> = function Modern_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Modern)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    Modern,
    'modern',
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
      type: Modern,
      selectors: [['modern']],
      decls: 1,
      vars: 0,
      template: function Modern_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div');
          i0.ɵɵanimateEnter('fade');
          i0.ɵɵdomElementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Modern,
        [
          {
            type: Component,
            args: [
              {
                selector: 'modern',
                template: '<div animate.enter="fade"></div>',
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
    i0.ɵsetClassDebugInfo(Modern, { className: 'Modern', filePath: 'app.ts', lineNumber: 38 });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.ts",
      "category": "error",
      "code": 2027,
      "messageText": "A component cannot have both the '@Component.animations' property (legacy animations) and use 'animate.enter' or 'animate.leave' in the template.",
      "span": {
        "start": 186,
        "end": 188
      }
    },
    {
      "filePath": "/app.ts",
      "category": "error",
      "code": 2027,
      "messageText": "A component cannot have both the '@Component.animations' property (legacy animations) and use 'animate.enter' or 'animate.leave' in the template.",
      "span": {
        "start": 415,
        "end": 417
      }
    }
  ]
}

```