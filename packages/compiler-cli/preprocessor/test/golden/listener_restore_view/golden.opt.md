# /out/restore.ngtypecheck.ts
```ts
/**
 * TCB for /restore.ts
 * @generated
 */

import * as i0 from './restore';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.RootRefCmp) {
  if (true) {
    this.value; /*435,440*/ /*435,440*/
    var _t1 /*384,478*/ = document.createElement('input'); /*384,478*/ /*384,478*/
    _t1.addEventListener(/*399,404*/ 'click', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t1>($event.target);
      this
        .onClick /*407,414*/
        (); /*407,416*/
    }); /*398,417*/
    _t1.addEventListener(/*420,431*/ 'ngModelLikeChange', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t1>($event.target);
      this.value; /*435,440*/ /*435,440*/
    }); /*418,441*/
    _t1.addEventListener(/*443,448*/ 'keyup', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t1>($event.target);
      (this.first(/*451,456*/ $event /*457,463*/) /*451,464*/,
        this
          .second /*466,472*/
          ()); /*466,474*/ /*451,474*/
    }); /*442,475*/
  }
}

/*tcb2*/
function _tcb2(this: i0.RootLetCmp) {
  if (true) {
    const _t1 /*644,649*/ = 1 /*652,653*/ + 2 /*656,657*/ /*652,657*/; /*639,658*/
    var _t2 /*663,728*/ = document.createElement('button'); /*663,728*/ /*663,728*/
    _t2.addEventListener(/*672,677*/ 'click', ($event /*T:EP*/): any => {
      this
        .onClick /*680,687*/
        (); /*680,689*/
    }); /*671,690*/
    _t2.addEventListener(/*692,700*/ 'dblclick', ($event /*T:EP*/): any => {
      (this.first(/*703,708*/ $event /*709,715*/) /*703,716*/,
        this
          .second /*718,724*/
          ()); /*718,726*/ /*703,726*/
    }); /*691,727*/
    '' + _t1 /*731,736*/;
  }
}

/*tcb3*/
function _tcb3(this: i0.NoScopeCmp) {
  if (true) {
    var _t1 /*890,932*/ = document.createElement('button'); /*890,932*/ /*890,932*/
    _t1.addEventListener(/*899,904*/ 'click', ($event /*T:EP*/): any => {
      (this.first(/*907,912*/ $event /*913,919*/) /*907,920*/,
        this
          .second /*922,928*/
          ()); /*922,930*/ /*907,930*/
    }); /*898,931*/
  }
}

/*tcb4*/
function _tcb4(this: i0.EmbeddedCmp) {
  if (true) {
    if (this.show /*1075,1079*/ /*1075,1079*/) {
      var _t1 /*1089,1194*/ = document.createElement('button'); /*1089,1194*/ /*1089,1194*/
      _t1.addEventListener(/*1098,1103*/ 'click', ($event /*T:EP*/): any => {
        if (this.show /*1075,1079*/ /*D:ignore*/ /*1075,1079*/) {
          $event /*1106,1112*/
            .preventDefault /*1113,1127*/
            (); /*1106,1129*/
        }
      }); /*1097,1130*/
      _t1.addEventListener(/*1132,1140*/ 'dblclick', ($event /*T:EP*/): any => {
        if (this.show /*1075,1079*/ /*D:ignore*/ /*1075,1079*/) {
          ($event /*1143,1149*/
            .preventDefault /*1150,1164*/
            () /*1143,1166*/,
            $event /*1168,1174*/
              .stopPropagation /*1175,1190*/
              ()); /*1168,1192*/ /*1143,1192*/
        }
      }); /*1131,1193*/
    }
  }
}

/* Diagnostics:
 - (418, 441) Can't bind to 'ngModelLike' since it isn't a known property of 'input'.
*/

```

# /out/restore.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function EmbeddedCmp_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'button', 0);
    i0.ɵɵdomListener(
      'click',
      function EmbeddedCmp_Conditional_0_Template_button_click_0_listener($event: any): any {
        return $event.preventDefault();
      },
    )(
      'dblclick',
      function EmbeddedCmp_Conditional_0_Template_button_dblclick_0_listener($event: any): any {
        i0.ɵɵrestoreView(_r1);
        $event.preventDefault();
        return i0.ɵɵresetView($event.stopPropagation());
      },
    );
    i0.ɵɵdomElementEnd();
  }
}

// Listeners restore their view (`ɵɵrestoreView`) when the view may need it: always in embedded
// views, and in the root view when it declares a local reference or `@let`. A handler that turns
// out to be just `restoreView(); return resetView(expr)` is reduced to `return expr`.
export class RootRefCmp {
  value = '';
  onClick() {}
  first(e: Event) {}
  second() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<RootRefCmp, never> = function RootRefCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || RootRefCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    RootRefCmp,
    'root-ref-cmp',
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
      type: RootRefCmp,
      selectors: [['root-ref-cmp']],
      decls: 2,
      vars: 1,
      consts: [
        ['field', ''],
        [3, 'click', 'ngModelLikeChange', 'keyup', 'ngModelLike'],
      ],
      template: function RootRefCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          const _r1: any = i0.ɵɵgetCurrentView();
          i0.ɵɵdomElementStart(0, 'input', 1, 0);
          i0.ɵɵdomListener('click', function RootRefCmp_Template_input_click_0_listener(): any {
            return ctx.onClick();
          });
          i0.ɵɵtwoWayListener(
            'ngModelLikeChange',
            function RootRefCmp_Template_input_ngModelLikeChange_0_listener($event: any): any {
              i0.ɵɵrestoreView(_r1);
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return i0.ɵɵresetView($event);
            },
          );
          i0.ɵɵdomListener(
            'keyup',
            function RootRefCmp_Template_input_keyup_0_listener($event: any): any {
              i0.ɵɵrestoreView(_r1);
              ctx.first($event);
              return i0.ɵɵresetView(ctx.second());
            },
          );
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵtwoWayProperty('ngModelLike', ctx.value);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        RootRefCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'root-ref-cmp',
                template: `
    <input #field (click)="onClick()" [(ngModelLike)]="value" (keyup)="first($event); second()" />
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
    i0.ɵsetClassDebugInfo(RootRefCmp, {
      className: 'RootRefCmp',
      filePath: 'restore.ts',
      lineNumber: 12,
    });
})();

export class RootLetCmp {
  onClick() {}
  first(e: Event) {}
  second() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<RootLetCmp, never> = function RootLetCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || RootLetCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    RootLetCmp,
    'root-let-cmp',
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
      type: RootLetCmp,
      selectors: [['root-let-cmp']],
      decls: 2,
      vars: 1,
      consts: [[3, 'click', 'dblclick']],
      template: function RootLetCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          const _r1: any = i0.ɵɵgetCurrentView();
          i0.ɵɵdomElementStart(0, 'button', 0);
          i0.ɵɵdomListener('click', function RootLetCmp_Template_button_click_0_listener(): any {
            return ctx.onClick();
          })('dblclick', function RootLetCmp_Template_button_dblclick_0_listener($event: any): any {
            i0.ɵɵrestoreView(_r1);
            ctx.first($event);
            return i0.ɵɵresetView(ctx.second());
          });
          i0.ɵɵtext(1);
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          const total_r2: any = 1 + 2;
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate(total_r2);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        RootLetCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'root-let-cmp',
                template: `
    @let total = 1 + 2;
    <button (click)="onClick()" (dblclick)="first($event); second()">{{ total }}</button>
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
    i0.ɵsetClassDebugInfo(RootLetCmp, {
      className: 'RootLetCmp',
      filePath: 'restore.ts',
      lineNumber: 26,
    });
})();

export class NoScopeCmp {
  first(e: Event) {}
  second() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NoScopeCmp, never> = function NoScopeCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NoScopeCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NoScopeCmp,
    'no-scope-cmp',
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
      type: NoScopeCmp,
      selectors: [['no-scope-cmp']],
      decls: 1,
      vars: 0,
      consts: [[3, 'click']],
      template: function NoScopeCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'button', 0);
          i0.ɵɵdomListener(
            'click',
            function NoScopeCmp_Template_button_click_0_listener($event: any): any {
              ctx.first($event);
              return ctx.second();
            },
          );
          i0.ɵɵdomElementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NoScopeCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'no-scope-cmp',
                template: `<button (click)="first($event); second()"></button>`,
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
    i0.ɵsetClassDebugInfo(NoScopeCmp, {
      className: 'NoScopeCmp',
      filePath: 'restore.ts',
      lineNumber: 36,
    });
})();

export class EmbeddedCmp {
  show = true;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<EmbeddedCmp, never> = function EmbeddedCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || EmbeddedCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    EmbeddedCmp,
    'embedded-cmp',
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
      type: EmbeddedCmp,
      selectors: [['embedded-cmp']],
      decls: 1,
      vars: 1,
      consts: [[3, 'click', 'dblclick']],
      template: function EmbeddedCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, EmbeddedCmp_Conditional_0_Template, 1, 0, 'button');
        }
        if (rf & 2) {
          i0.ɵɵconditional(ctx.show ? 0 : -1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        EmbeddedCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'embedded-cmp',
                template: `
    @if (show) {
      <button (click)="$event.preventDefault()" (dblclick)="$event.preventDefault(); $event.stopPropagation()"></button>
    }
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
    i0.ɵsetClassDebugInfo(EmbeddedCmp, {
      className: 'EmbeddedCmp',
      filePath: 'restore.ts',
      lineNumber: 49,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/restore.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'ngModelLike' since it isn't a known property of 'input'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 418,
        "end": 441
      }
    }
  ]
}

```