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
    var _t1 /*262,300*/ = document.createElement('div'); /*262,300*/ /*262,300*/
    _t1.addEventListener(/*274,285*/ 'valueChnage', ($event /*T:EP*/): any => {
      this
        .onChange /*288,296*/
        () /*288,298*/;
    }) /*273,299*/;
    var _t2 /*T:DIR:0*/ /*311,349*/ = null! as i0.MyDir; /*T:VAE*/
    _t2['valueChange'] /*323,334*/
      .subscribe(($event /*T:EP*/): any => {
        this
          .onChange /*337,345*/
          () /*337,347*/;
      }) /*322,348*/;
    var _t3 /*360,392*/ = document.createElement('div'); /*360,392*/ /*360,392*/
    _t3.addEventListener(/*372,377*/ 'click', ($event /*T:EP*/): any => {
      this
        .onChange /*380,388*/
        () /*380,390*/;
    }) /*371,391*/;
    var _t4 /*403,435*/ = document.createElement('div'); /*403,435*/ /*403,435*/
    _t4.addEventListener(/*409,420*/ 'valueChnage', ($event /*T:EP*/): any => {
      this
        .onChange /*423,431*/
        () /*423,433*/;
    }) /*408,434*/;
  }
}

/* Diagnostics:
 - (274, 285) Event 'valueChnage' is not emitted by any directive applied to 'div' and it isn't a known native DOM event.
1. If 'valueChnage' is an output of a directive, make sure the directive is applied to the element and check the output's name for typos.
2. If you're listening to a custom event dispatched by a descendant element, dash-separated event names (e.g. 'my-event') are exempt from this check.
3. To disable this check entirely, set 'strictUnclaimedEventNames' to false or remove it from the compiler options.
*/

```

# /out/app.component.ts
```ts
import { Component, Directive, EventEmitter, Output } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class MyDir {
  valueChange = new EventEmitter<string>();
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyDir, never> = function MyDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    MyDir,
    '[myDir]',
    never,
    {},
    { 'valueChange': 'valueChange' },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: MyDir,
      selectors: [['', 'myDir', '']],
      outputs: { valueChange: 'valueChange' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(MyDir, [{ type: Directive, args: [{ selector: '[myDir]' }] }], null, {
        valueChange: [{ type: Output }],
      });
  }
}

export class AppComponent {
  onChange() {}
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
      decls: 4,
      vars: 0,
      consts: [
        ['myDir', '', 3, 'valueChnage'],
        ['myDir', '', 3, 'valueChange'],
        ['myDir', '', 3, 'click'],
        [3, 'valueChnage'],
      ],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'div', 0);
          i0.ɵɵlistener(
            'valueChnage',
            function AppComponent_Template_div_valueChnage_0_listener(): any {
              return ctx.onChange();
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(1, 'div', 1);
          i0.ɵɵlistener(
            'valueChange',
            function AppComponent_Template_div_valueChange_1_listener(): any {
              return ctx.onChange();
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'div', 2);
          i0.ɵɵlistener('click', function AppComponent_Template_div_click_2_listener(): any {
            return ctx.onChange();
          });
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(3, 'div', 3);
          i0.ɵɵlistener(
            'valueChnage',
            function AppComponent_Template_div_valueChnage_3_listener(): any {
              return ctx.onChange();
            },
          );
          i0.ɵɵelementEnd();
        }
      },
      dependencies: [MyDir],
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
                imports: [MyDir],
                template: `
    <div myDir (valueChnage)="onChange()"></div>
    <div myDir (valueChange)="onChange()"></div>
    <div myDir (click)="onChange()"></div>
    <div (valueChnage)="onChange()"></div>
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
      "code": 8030,
      "messageText": "Event 'valueChnage' is not emitted by any directive applied to 'div' and it isn't a known native DOM event.\n1. If 'valueChnage' is an output of a directive, make sure the directive is applied to the element and check the output's name for typos.\n2. If you're listening to a custom event dispatched by a descendant element, dash-separated event names (e.g. 'my-event') are exempt from this check.\n3. To disable this check entirely, set 'strictUnclaimedEventNames' to false or remove it from the compiler options.",
      "span": {
        "start": 274,
        "end": 285
      }
    }
  ]
}

```