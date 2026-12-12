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
    var _t1 /*396,420*/ = document.createElement('input'); /*396,420*/ /*396,420*/
    _t1.addEventListener(/*404,411*/ '[value]', ($event /*T:EP*/): any => {
      i1.ɵassertType<typeof _t1>($event.target);
      this.name /*414,418*/ /*414,418*/;
    }) /*403,419*/;
    const _t2 /*430,436*/ = 1 /*439,440*/; /*425,441*/
    for (const _t3 /*452,456*/ of this.items /*460,465*/ /*460,465*/! /*460,465*/) {
      var _t4 /*487,524*/ = document.createElement('button'); /*487,524*/ /*487,524*/
      _t4.addEventListener(/*496,501*/ 'click', ($event /*T:EP*/): any => {
        () => this.select(/*510,516*/ _t3 /*517,521*/) /*510,522*/;
      }) /*495,523*/;
      '' + _t3 /*527,531*/;
      _t3 /*473,477*/;
    }
  }
}

```

# /out/app.component.ts
```ts
import { Component, Directive, input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function AppComponent_For_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵdomElementStart(0, 'button', 1);
    i0.ɵɵdomListener('click', function AppComponent_For_2_Template_button_click_0_listener(): any {
      const item_r2: any = i0.ɵɵrestoreView(_r1).$implicit;
      const ctx_r2: any = i0.ɵɵnextContext();
      return i0.ɵɵresetView((): any => ctx_r2.select(item_r2));
    });
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const item_r2: any = ctx.$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r2);
  }
}

// NG8110 (a `SourceFileValidator` diagnostic): left out, as are the extended template
// diagnostics, since the compiler options have diagnostics (NG4004, NG4005).
const stray = input(
  'x',
  ...((ngDevMode ? [{ debugName: 'stray' }] : /* istanbul ignore next */ []) as []),
);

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
  items: string[] = [];

  select(item: string) {}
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
      consts: [
        [3, '[value]'],
        [3, 'click'],
      ],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'input', 0);
          i0.ɵɵdomListener(
            '[value]',
            function AppComponent_Template_input__value__0_listener(): any {
              return ctx.name;
            },
          );
          i0.ɵɵdomElementEnd();
          i0.ɵɵrepeaterCreate(
            1,
            AppComponent_For_2_Template,
            2,
            1,
            'button',
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
        }
        if (rf & 2) {
          1;
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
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
                imports: [UnusedDir],
                template: `
    <input ([value])="name">
    @let unused = 1;
    @for (item of items; track item) {
      <button (click)="() => select(item)">{{ item }}</button>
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
    i0.ɵsetClassDebugInfo(AppComponent, {
      className: 'AppComponent',
      filePath: 'app.component.ts',
      lineNumber: 21,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "optionDiagnostics": [
    {
      "category": "error",
      "code": 4005,
      "messageText": "Angular compiler option \"extendedDiagnostics.checks\" has an unknown check: \"notARealCheck\".\n\nAllowed check names are:\ncontrolFlowPreventingContentProjection\nunusedStandaloneImports\ninvalidBananaInBox\nnullishCoalescingNotNullable\nnumericCssPropertyRequiresUnit\noptionalChainNotNullable\nmissingControlFlowDirective\ntextAttributeNotBinding\nmissingNgForOfLet\nmissingStructuralDirective\nsuffixNotSupported\ninterpolatedSignalNotInvoked\nuninvokedFunctionInEventBinding\nunusedLetDeclaration\nskipHydrationNotStatic\nunparenthesizedNullishCoalescing\nuninvokedTrackFunction\nuninvokedFunctionInTextInterpolation\ndeferTriggerMisconfiguration"
    },
    {
      "category": "error",
      "code": 4004,
      "messageText": "Angular compiler option \"extendedDiagnostics.checks['unusedLetDeclaration']\" has an unknown diagnostic category: \"info\".\n\nAllowed diagnostic categories are:\nwarning\nerror\nsuppress"
    }
  ],
  "diagnostics": []
}

```