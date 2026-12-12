# /out/variadic.ngtypecheck.ts
```ts
/**
 * TCB for /variadic.ts
 * @generated
 */

import * as i0 from './variadic';
import * as i1 from '@angular/core';

var _pipe1 = null! as i0.P;

/*tcb1*/
function _tcb1(this: i0.VariadicCmp) {
  if (true) {
    ({
      'x' /*404,405*/: _pipe1.transform(
        /*411,412*/ this.y /*407,408*/ /*407,408*/,
        1 /*414,415*/,
        2 /*418,419*/,
        3 /*422,423*/,
        4 /*426,427*/,
      ) /*407,427*/,
    }) /*402,429*/;
    [
      _pipe1.transform(
        /*461,462*/ this.y /*457,458*/ /*457,458*/,
        this.y /*464,465*/ /*464,465*/,
        2 /*468,469*/,
        3 /*472,473*/,
        4 /*476,477*/,
        5 /*480,481*/,
      ) /*457,481*/,
    ] /*456,482*/;
  }
}

```

# /out/variadic.ts
```ts
import { Component, Pipe } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (a0: any): any => [a0, 1, 2, 3, 4];
const _c1 = (a0: any): any => ({ x: a0 });
const _c2 = (a0: any, a1: any): any => [a0, a1, 2, 3, 4, 5];
const _c3 = (a0: any): any => [a0];

export class P {
  transform(...args: any[]) {
    return args;
  }
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<P, never> = function P_Factory(__ngFactoryType__: any): any {
    return new (__ngFactoryType__ || P)();
  };
  // @ts-ignore
  static ɵpipe: i0.ɵɵPipeDeclaration<P, 'p', true> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefinePipe({ name: 'p', type: P, pure: true });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(P, [{ type: Pipe, args: [{ name: 'p' }] }], null, null);
  }
}

// A variadic pipe (more than 4 args) nested inside a literal: pure_literal_structures and
// pipe_variadic run in upstream order so the pipe args become a pure function.
export class VariadicCmp {
  y = 1;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<VariadicCmp, never> = function VariadicCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || VariadicCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    VariadicCmp,
    'variadic-cmp',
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
      type: VariadicCmp,
      selectors: [['variadic-cmp']],
      decls: 4,
      vars: 24,
      consts: [[3, 'title']],
      template: function VariadicCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'div', 0);
          i0.ɵɵpipe(1, 'p');
          i0.ɵɵdomElement(2, 'div', 0);
          i0.ɵɵpipe(3, 'p');
        }
        if (rf & 2) {
          i0.ɵɵdomProperty(
            'title',
            i0.ɵɵpureFunction1(17, _c1, i0.ɵɵpipeBindV(1, 2, i0.ɵɵpureFunction1(15, _c0, ctx.y))),
          );
          i0.ɵɵadvance(2);
          i0.ɵɵdomProperty(
            'title',
            i0.ɵɵpureFunction1(
              22,
              _c3,
              i0.ɵɵpipeBindV(3, 8, i0.ɵɵpureFunction2(19, _c2, ctx.y, ctx.y)),
            ),
          );
        }
      },
      dependencies: [P],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        VariadicCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'variadic-cmp',
                imports: [P],
                template: `
    <div [title]="{ x: y | p: 1 : 2 : 3 : 4 }"></div>
    <div [title]="[y | p: y : 2 : 3 : 4 : 5]"></div>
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
    i0.ɵsetClassDebugInfo(VariadicCmp, {
      className: 'VariadicCmp',
      filePath: 'variadic.ts',
      lineNumber: 20,
    });
})();

```