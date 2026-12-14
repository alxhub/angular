# /out/components.ngtypecheck.ts
```ts
/**
 * TCB for /components.ts
 * @generated
 */

import * as i0 from './components';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.FirstCmp) {
  if (true) {
    [this.a /*361,362*/ /*361,362*/, this.b /*364,365*/ /*364,365*/]; /*360,366*/
    ({ 'x' /*375,376*/: this.a /*378,379*/ /*378,379*/ }); /*374,380*/
    /ab+c/i.test(/*487,491*/ this.a /*492,493*/ /*492,493*/) /*479,494*/
      ? 'yes' /*497,502*/
      : 'no' /*505,509*/; /*479,509*/
  }
}

/*tcb2*/
function _tcb2(this: i0.SecondCmp) {
  if (true) {
    [this.a /*779,780*/ /*779,780*/, this.b /*782,783*/ /*782,783*/]; /*778,784*/
    [
      this.b /*795,796*/ /*795,796*/,
      this.a /*798,799*/ /*798,799*/,
      this.b /*801,802*/ /*801,802*/,
    ]; /*794,803*/
    /ab+c/i.test(/*907,911*/ this.b /*912,913*/ /*912,913*/) /*899,914*/
      ? 'yes' /*917,922*/
      : 'no' /*925,929*/; /*899,929*/
  }
}

/*tcb3*/
function _tcb3(this: i0.ThirdDir) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    [this.a /*1213,1214*/ /*1213,1214*/, this.b /*1216,1217*/ /*1216,1217*/]; /*1212,1218*/
    ({ 'x' /*1242,1243*/: this.a /*1245,1246*/ /*1245,1246*/ }); /*1241,1247*/
  }
}

```

# /out/components.ts
```ts
import {
  Component,
  Directive,
  ViewChild,
  ContentChildren,
  ElementRef,
  QueryList,
} from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = ['ref'];
const _c1 = /ab+c/i;
const _c2 = [[['header']], '*'];
const _c3 = ['header', '*'];
const _c4 = (a0: any, a1: any): any => [a0, a1];
const _c5 = (a0: any): any => ({ x: a0 });
const _c6 = (a0: any, a1: any, a2: any): any => [a0, a1, a2];
const _c7 =
  '.a-long-selector-that-is-shared-across-components[_ngcontent-%COMP%] { color: red; display: block; }';

// One constant pool serves the whole file: `_c0`, `_c1`, ... continue across components, and an
// equivalent constant (the same literal, pure function or query predicate) is shared.
export class FirstCmp {
  ref!: ElementRef;
  a = 1;
  b = 2;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<FirstCmp, never> = function FirstCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || FirstCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    FirstCmp,
    'first-cmp',
    never,
    {},
    {},
    never,
    ['header', '*'],
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: FirstCmp,
      selectors: [['first-cmp']],
      viewQuery: function FirstCmp_Query(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵviewQuery(_c0, 5);
        }
        if (rf & 2) {
          let _t: any;
          i0.ɵɵqueryRefresh((_t = i0.ɵɵloadQuery())) && (ctx.ref = _t.first);
        }
      },
      ngContentSelectors: _c3,
      decls: 4,
      vars: 9,
      consts: [[3, 'title', 'id']],
      template: function FirstCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵprojectionDef(_c2);
          i0.ɵɵdomElement(0, 'div', 0);
          i0.ɵɵprojection(1);
          i0.ɵɵprojection(2, 1);
          i0.ɵɵdomElement(3, 'span');
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', i0.ɵɵpureFunction2(4, _c4, ctx.a, ctx.b))(
            'id',
            i0.ɵɵpureFunction1(7, _c5, ctx.a),
          );
          i0.ɵɵadvance(3);
          i0.ɵɵclassMap(_c1.test(ctx.a) ? 'yes' : 'no');
        }
      },
      styles: [_c7],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        FirstCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'first-cmp',
                template: `
    <div [title]="[a, b]" [id]="{x: a}"></div>
    <ng-content select="header"></ng-content><ng-content></ng-content>
    <span [class]="/ab+c/i.test(a) ? 'yes' : 'no'"></span>
  `,
                styles: [
                  '.a-long-selector-that-is-shared-across-components { color: red; display: block; }',
                ],
              },
            ],
          },
        ],
        null,
        { ref: [{ type: ViewChild, args: ['ref'] }] },
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(FirstCmp, {
      className: 'FirstCmp',
      filePath: 'components.ts',
      lineNumber: 14,
    });
})();

export class SecondCmp {
  refs!: QueryList<ElementRef>;
  a = 1;
  b = 2;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SecondCmp, never> = function SecondCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || SecondCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    SecondCmp,
    'second-cmp',
    never,
    {},
    {},
    ['refs'],
    ['header', '*'],
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: SecondCmp,
      selectors: [['second-cmp']],
      contentQueries: function SecondCmp_ContentQueries(
        rf: number,
        ctx: any,
        dirIndex: number,
      ): any {
        if (rf & 1) {
          i0.ɵɵcontentQuery(dirIndex, _c0, 4);
        }
        if (rf & 2) {
          let _t: any;
          i0.ɵɵqueryRefresh((_t = i0.ɵɵloadQuery())) && (ctx.refs = _t);
        }
      },
      ngContentSelectors: _c3,
      decls: 4,
      vars: 11,
      consts: [[3, 'title', 'lang']],
      template: function SecondCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵprojectionDef(_c2);
          i0.ɵɵdomElement(0, 'div', 0);
          i0.ɵɵprojection(1);
          i0.ɵɵprojection(2, 1);
          i0.ɵɵdomElement(3, 'p');
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', i0.ɵɵpureFunction2(4, _c4, ctx.a, ctx.b))(
            'lang',
            i0.ɵɵpureFunction3(7, _c6, ctx.b, ctx.a, ctx.b),
          );
          i0.ɵɵadvance(3);
          i0.ɵɵclassMap(_c1.test(ctx.b) ? 'yes' : 'no');
        }
      },
      styles: [_c7],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SecondCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'second-cmp',
                template: `
    <div [title]="[a, b]" [lang]="[b, a, b]"></div>
    <ng-content select="header"></ng-content><ng-content></ng-content>
    <p [class]="/ab+c/i.test(b) ? 'yes' : 'no'"></p>
  `,
                styles: [
                  '.a-long-selector-that-is-shared-across-components { color: red; display: block; }',
                ],
              },
            ],
          },
        ],
        null,
        { refs: [{ type: ContentChildren, args: ['ref'] }] },
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(SecondCmp, {
      className: 'SecondCmp',
      filePath: 'components.ts',
      lineNumber: 29,
    });
})();

export class ThirdDir {
  ref!: ElementRef;
  a = 1;
  b = 2;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ThirdDir, never> = function ThirdDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ThirdDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    ThirdDir,
    '[thirdDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: ThirdDir,
      selectors: [['', 'thirdDir', '']],
      viewQuery: function ThirdDir_Query(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵviewQuery(_c0, 5);
        }
        if (rf & 2) {
          let _t: any;
          i0.ɵɵqueryRefresh((_t = i0.ɵɵloadQuery())) && (ctx.ref = _t.first);
        }
      },
      hostVars: 7,
      hostBindings: function ThirdDir_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵattribute('data-pair', i0.ɵɵpureFunction2(2, _c4, ctx.a, ctx.b))(
            'data-obj',
            i0.ɵɵpureFunction1(5, _c5, ctx.a),
          );
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ThirdDir,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[thirdDir]',
                host: { '[attr.data-pair]': '[a, b]', '[attr.data-obj]': '{x: a}' },
              },
            ],
          },
        ],
        null,
        { ref: [{ type: ViewChild, args: ['ref'] }] },
      );
  }
}

```