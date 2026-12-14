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
    var _t1 /*16,48*/ = document.createElement('input'); /*16,48*/ /*16,48*/
    _t1.addEventListener(/*24,31*/ '[value]', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t1>($event.target);
      this.name; /*34,38*/ /*34,38*/
    }); /*23,39*/
    const _t2 /*54,60*/ = 1 /*63,64*/; /*49,65*/
    '' +
      this.count /*69,74*/ /*69,74*/ +
      ((this.a /*81,82*/ /*81,82*/ ?? this.b /*86,87*/ /*86,87*/) /*81,87*/ ||
        this.name /*91,95*/ /*91,95*/) /*81,95*/;
    for (const _t3 /*105,109*/ of this.items /*113,118*/ /*113,118*/! /*113,118*/) {
      var _t4 /*136,165*/ = document.createElement('button'); /*136,165*/ /*136,165*/
      var _t5 /*133,133*/ = null! as number; /*T:VAE*/ /*133,133*/
      _t4.addEventListener(/*145,150*/ 'click', ($event /*T:EP*/): any => {
        _t5 /*153,159*/ = 1; /*162,163*/ /*153,159*/
      }); /*144,164*/
      '' + _t3 /*168,172*/;
      _t3; /*126,130*/
    }
  }
}

/*tcb2*/
function _tcb2(this: i0.InlineComponent) {
  if (true) {
    100; /*590,593*/
    1; /*612,613*/
    var _t1 /*703,732*/ = document.createElement('button'); /*703,732*/ /*703,732*/
    _t1.addEventListener(/*712,717*/ 'click', ($event /*T:EP*/): any => {
      () =>
        this
          .go /*726,728*/
          (); /*726,730*/
    }); /*711,731*/
  }
}

/*ngp-tcb-template-sources:{"tcb1":{"className":"AppComponent","templateFile":"/app.component.html","templateUrlExpression":{"start":352,"end":374}}}*/

/* Diagnostics:
 - (153, 163) Cannot use variable '$index' as the left-hand side of an assignment expression. Template variables are read-only.
 - (325, 334) UnusedDir is not used within the template of AppComponent
 - (23, 39) In the two-way binding syntax the parentheses should be inside the brackets, ex. '[(value)]="name"'. Find more at https://angular.dev/extended-diagnostics/NG8101
 - (69, 74) count is a function and should be invoked: count()}. Find more at https://angular.dev/extended-diagnostics/NG8109
 - (192, 215) ngSkipHydration only accepts "true" or "" as value or no value at all. For example 'ngSkipHydration="true"' or 'ngSkipHydration'. Find more at https://angular.dev/extended-diagnostics/NG8108
 - (81, 95) Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114
 - (615, 634) Attribute, style, and class bindings should be enclosed with square braces. For example, '[class.active]="true"'. Find more at https://angular.dev/extended-diagnostics/NG8104
 - (596, 609) The '.px', '.%', '.em' suffixes are only supported on style bindings. Find more at https://angular.dev/extended-diagnostics/NG8106
 - (711, 731) Arrow function will not be invoked in this event listener. Did you intend to call a method?
 - (646, 698) Prefetch triggers have no effect because 'immediate' executes earlier. Find more at https://angular.dev/extended-diagnostics/NG8021
 - (576, 587) Binding a number to the CSS property 'width' will have no effect. CSS requires units for length values. For example, use [style.width.px]="100" or [style.width]="'100px'" instead. Find more at https://angular.dev/extended-diagnostics/NG8119
*/

```

# /out/app.component.ts
```ts
// Ünïcödé before the component: its file's offsets differ from the template's.
import { Component, Directive, signal } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function AppComponent_For_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵelementStart(0, 'button', 2);
    i0.ɵɵlistener('click', function AppComponent_For_5_Template_button_click_0_listener(): any {
      const $index_r2: any = i0.ɵɵrestoreView(_r1).$index;
      // @ts-ignore
      return i0.ɵɵresetView(($index_r2 = 1));
    });
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const item_r3: any = ctx.$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r3);
  }
}
function InlineComponent_Defer_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' deferred ');
  }
}

export class UsedDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UsedDir, never> = function UsedDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || UsedDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    UsedDir,
    '[usedDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: UsedDir, selectors: [['', 'usedDir', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UsedDir,
        [{ type: Directive, args: [{ selector: '[usedDir]' }] }],
        null,
        null,
      );
  }
}

export class UnusedDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UnusedDir, never> = function UnusedDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || UnusedDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    UnusedDir,
    '[unusedDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: UnusedDir, selectors: [['', 'unusedDir', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UnusedDir,
        [{ type: Directive, args: [{ selector: '[unusedDir]' }] }],
        null,
        null,
      );
  }
}

export class AppComponent {
  name = '';
  count = signal(
    0,
    ...((ngDevMode ? [{ debugName: 'count' }] : /* istanbul ignore next */ []) as []),
  );
  items: string[] = [];
  a: string | null = null;
  b = '';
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
      decls: 7,
      vars: 2,
      consts: [
        ['usedDir', '', 3, '[value]'],
        ['ngSkipHydration', 'false'],
        [3, 'click'],
      ],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'p');
          i0.ɵɵtext(1, 'Gr\u00FC\u00DFe \uD83D\uDE0A');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'input', 0);
          i0.ɵɵlistener('[value]', function AppComponent_Template_input__value__2_listener(): any {
            return ctx.name;
          });
          i0.ɵɵelementEnd();
          i0.ɵɵtext(3);
          i0.ɵɵrepeaterCreate(
            4,
            AppComponent_For_5_Template,
            2,
            1,
            'button',
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
          i0.ɵɵelement(6, 'div', 1);
        }
        if (rf & 2) {
          1;
          i0.ɵɵadvance(3);
          i0.ɵɵtextInterpolate2('\n', ctx.count, ' ', (ctx.a ?? ctx.b) || ctx.name, '\n');
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
        }
      },
      dependencies: [UsedDir],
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
                imports: [UsedDir, UnusedDir],
                template:
                  '<p>Gr\u00FC\u00DFe \uD83D\uDE0A</p>\n<input ([value])="name" usedDir>\n@let unused = 1;\n{{ count }} {{ a ?? b || name }}\n@for (item of items; track item) {\n  <button (click)="$index = 1">{{ item }}</button>\n}\n<div ngSkipHydration="false"></div>',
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
      lineNumber: 15,
    });
})();

export class InlineComponent {
  go() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<InlineComponent, never> = function InlineComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || InlineComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    InlineComponent,
    'app-inline',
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
      type: InlineComponent,
      selectors: [['app-inline']],
      decls: 6,
      vars: 3,
      consts: [
        ['usedDir', '', 'class.active', 'true'],
        [3, 'click'],
      ],
      template: function InlineComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'div', 0);
          i0.ɵɵdomTemplate(1, InlineComponent_Defer_1_Template, 1, 0);
          i0.ɵɵdefer(2, 1);
          i0.ɵɵdeferOnImmediate();
          i0.ɵɵdeferPrefetchOnIdle();
          i0.ɵɵdomElementStart(4, 'button', 1);
          i0.ɵɵdomListener(
            'click',
            function InlineComponent_Template_button_click_4_listener(): any {
              return (): any => ctx.go();
            },
          );
          i0.ɵɵtext(5, 'go');
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵstyleProp('width', 100);
          i0.ɵɵattribute('width.px', 1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        InlineComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-inline',
                template: `
    <div usedDir [style.width]="100" [attr.width.px]="1" class.active="true"></div>
    @defer (on immediate; prefetch on idle) { deferred }
    <button (click)="() => go()">go</button>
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
    i0.ɵsetClassDebugInfo(InlineComponent, {
      className: 'InlineComponent',
      filePath: 'app.component.ts',
      lineNumber: 31,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.component.html",
      "category": "warning",
      "code": 8101,
      "messageText": "In the two-way binding syntax the parentheses should be inside the brackets, ex. '[(value)]=\"name\"'. Find more at https://angular.dev/extended-diagnostics/NG8101",
      "span": {
        "start": 23,
        "end": 39
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 352,
            "end": 374
          },
          "messageText": "Warning occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/app.component.html",
      "category": "error",
      "code": 8109,
      "messageText": "count is a function and should be invoked: count()}. Find more at https://angular.dev/extended-diagnostics/NG8109",
      "span": {
        "start": 69,
        "end": 74
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 352,
            "end": 374
          },
          "messageText": "Error occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/app.component.html",
      "category": "error",
      "code": 8114,
      "messageText": "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'. Find more at https://angular.dev/extended-diagnostics/NG8114",
      "span": {
        "start": 81,
        "end": 95
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 352,
            "end": 374
          },
          "messageText": "Error occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/app.component.html",
      "category": "error",
      "code": 8005,
      "messageText": "Cannot use variable '$index' as the left-hand side of an assignment expression. Template variables are read-only.",
      "span": {
        "start": 153,
        "end": 163
      },
      "relatedInformation": [
        {
          "messageText": "'$index' is declared here.",
          "filePath": "/app.component.html",
          "span": {
            "start": 133,
            "end": 133
          }
        },
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 352,
            "end": 374
          },
          "messageText": "Error occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/app.component.html",
      "category": "error",
      "code": 8108,
      "messageText": "ngSkipHydration only accepts \"true\" or \"\" as value or no value at all. For example 'ngSkipHydration=\"true\"' or 'ngSkipHydration'. Find more at https://angular.dev/extended-diagnostics/NG8108",
      "span": {
        "start": 192,
        "end": 215
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 352,
            "end": 374
          },
          "messageText": "Error occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8113,
      "messageText": "UnusedDir is not used within the template of AppComponent",
      "span": {
        "start": 325,
        "end": 334
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8119,
      "messageText": "Binding a number to the CSS property 'width' will have no effect. CSS requires units for length values. For example, use [style.width.px]=\"100\" or [style.width]=\"'100px'\" instead. Find more at https://angular.dev/extended-diagnostics/NG8119",
      "span": {
        "start": 576,
        "end": 587
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8106,
      "messageText": "The '.px', '.%', '.em' suffixes are only supported on style bindings. Find more at https://angular.dev/extended-diagnostics/NG8106",
      "span": {
        "start": 596,
        "end": 609
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8104,
      "messageText": "Attribute, style, and class bindings should be enclosed with square braces. For example, '[class.active]=\"true\"'. Find more at https://angular.dev/extended-diagnostics/NG8104",
      "span": {
        "start": 615,
        "end": 634
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8021,
      "messageText": "Prefetch triggers have no effect because 'immediate' executes earlier. Find more at https://angular.dev/extended-diagnostics/NG8021",
      "span": {
        "start": 646,
        "end": 698
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8111,
      "messageText": "Arrow function will not be invoked in this event listener. Did you intend to call a method?",
      "span": {
        "start": 711,
        "end": 731
      }
    }
  ]
}

```