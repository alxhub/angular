# /out/app.ngtypecheck.ts
```ts
/**
 * TCB for /app.ts
 * @generated
 */

import * as i0 from './app';
import * as i1 from './panel';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.App) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*128,493*/ = null! as i1.Panel; /*T:VAE*/
    _t1.entry /*152,162*/ = this.text /*165,169*/ /*165,169*/ /*151,170*/;
    _t1.local /*178,188*/ = this.text /*191,195*/ /*191,195*/ /*177,196*/;
    _t1.spreadA /*204,211*/ = this.text /*214,218*/ /*214,218*/ /*203,219*/;
    _t1.spreadB /*227,239*/ = this.text /*242,246*/ /*242,246*/ /*226,247*/;
    _t1.label /*255,265*/ = this.text /*268,272*/ /*268,272*/ /*254,273*/;
    _t1.hint /*281,290*/ = this.text /*293,297*/ /*293,297*/ /*280,298*/;
    _t1.imported /*306,319*/ = this.text /*322,326*/ /*322,326*/ /*305,327*/;
    _t1['opened'] /*335,346*/
      .subscribe(($event /*T:EP*/): any => {
        this
          .onEvent /*349,356*/
          () /*349,358*/;
      }) /*334,359*/;
    _t1['moved'] /*367,377*/
      .subscribe(($event /*T:EP*/): any => {
        this
          .onEvent /*380,387*/
          () /*380,389*/;
      }) /*366,390*/;
    _t1['done'] /*398,407*/
      .subscribe(($event /*T:EP*/): any => {
        this
          .onEvent /*410,417*/
          () /*410,419*/;
      }) /*397,420*/;
    _t1['closed'] /*428,439*/
      .subscribe(($event /*T:EP*/): any => {
        this
          .onEvent /*442,449*/
          () /*442,451*/;
      }) /*427,452*/;
    _t1['importedChange'] /*460,474*/
      .subscribe(($event /*T:EP*/): any => {
        this
          .onEvent /*477,484*/
          () /*477,486*/;
      }) /*459,487*/;
  }
}

```

# /out/app.ts
```ts
import { Component } from '@angular/core';
import { Panel } from './panel';
// @ts-ignore
import * as i0 from '@angular/core';

export class App {
  text = 'x';
  onEvent() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<App, never> = function App_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || App)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    App,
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
      type: App,
      selectors: [['app-root']],
      decls: 1,
      vars: 7,
      consts: [
        [
          'panel',
          '',
          3,
          'openedAlias',
          'movedAlias',
          'doneAlias',
          'closedAlias',
          'importedChange',
          'entryAlias',
          'localAlias',
          'spreadA',
          'spreadBAlias',
          'labelAlias',
          'hintAlias',
          'importedAlias',
        ],
      ],
      template: function App_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'div', 0);
          i0.ɵɵlistener('openedAlias', function App_Template_div_openedAlias_0_listener(): any {
            return ctx.onEvent();
          })('movedAlias', function App_Template_div_movedAlias_0_listener(): any {
            return ctx.onEvent();
          })('doneAlias', function App_Template_div_doneAlias_0_listener(): any {
            return ctx.onEvent();
          })('closedAlias', function App_Template_div_closedAlias_0_listener(): any {
            return ctx.onEvent();
          })('importedChange', function App_Template_div_importedChange_0_listener(): any {
            return ctx.onEvent();
          });
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵproperty('entryAlias', ctx.text)('localAlias', ctx.text)('spreadA', ctx.text)(
            'spreadBAlias',
            ctx.text,
          )('labelAlias', ctx.text)('hintAlias', ctx.text)('importedAlias', ctx.text);
        }
      },
      dependencies: [Panel],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        App,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-root',
                template: `
    <div
      panel
      [entryAlias]="text"
      [localAlias]="text"
      [spreadA]="text"
      [spreadBAlias]="text"
      [labelAlias]="text"
      [hintAlias]="text"
      [importedAlias]="text"
      (openedAlias)="onEvent()"
      (movedAlias)="onEvent()"
      (doneAlias)="onEvent()"
      (closedAlias)="onEvent()"
      (importedChange)="onEvent()"
    ></div>
  `,
                imports: [Panel],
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
    i0.ɵsetClassDebugInfo(App, { className: 'App', filePath: 'app.ts', lineNumber: 25 });
})();

```

# /out/panel.ts
```ts
import { Directive, EventEmitter, Input, Output } from '@angular/core';
import {
  IMPORTED_INPUT_ALIAS,
  IMPORTED_OUTPUT_ALIAS,
  INPUT_ENTRY,
  NAMES,
  OUTPUT_ENTRY,
  SPREAD_INPUTS,
  SPREAD_OUTPUTS,
} from './names';
// @ts-ignore
import * as i0 from '@angular/core';

const LABEL_ALIAS = 'labelAlias';
const DONE_ALIAS = 'doneAlias';
const LOCAL_INPUT_ENTRY = 'local: localAlias';

export class Panel {
  entry = '';
  local = '';
  spreadA = '';
  spreadB = '';
  opened = new EventEmitter<void>();
  moved = new EventEmitter<number>();

  // `@Input(CONST)` with a constant from this file.
  label = '';
  // `@Input({alias: NAMES.x})` reading a property of an imported object constant.
  hint = '';
  // An alias imported from another file.
  imported = '';

  done = new EventEmitter<void>();
  closed = new EventEmitter<void>();
  importedChange = new EventEmitter<string>();
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Panel, never> = function Panel_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Panel)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Panel,
    '[panel]',
    never,
    {
      'entry': { 'alias': 'entryAlias'; 'required': false };
      'local': { 'alias': 'localAlias'; 'required': false };
      'spreadA': { 'alias': 'spreadA'; 'required': false };
      'spreadB': { 'alias': 'spreadBAlias'; 'required': false };
      'label': { 'alias': 'labelAlias'; 'required': false };
      'hint': { 'alias': 'hintAlias'; 'required': false };
      'imported': { 'alias': 'importedAlias'; 'required': false };
    },
    {
      'opened': 'openedAlias';
      'moved': 'movedAlias';
      'done': 'doneAlias';
      'closed': 'closedAlias';
      'importedChange': 'importedChange';
    },
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Panel,
      selectors: [['', 'panel', '']],
      inputs: {
        entry: [0, 'entryAlias', 'entry'],
        local: [0, 'localAlias', 'local'],
        spreadA: 'spreadA',
        spreadB: [0, 'spreadBAlias', 'spreadB'],
        label: [0, 'labelAlias', 'label'],
        hint: [0, 'hintAlias', 'hint'],
        imported: [0, 'importedAlias', 'imported'],
      },
      outputs: {
        opened: 'openedAlias',
        moved: 'movedAlias',
        done: 'doneAlias',
        closed: 'closedAlias',
        importedChange: 'importedChange',
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Panel,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[panel]',
                // Metadata array entries held in constants: imported and local entries, and spreads.
                inputs: [INPUT_ENTRY, LOCAL_INPUT_ENTRY, ...SPREAD_INPUTS],
                outputs: [OUTPUT_ENTRY, ...SPREAD_OUTPUTS],
              },
            ],
          },
        ],
        null,
        {
          label: [{ type: Input, args: [LABEL_ALIAS] }],
          hint: [{ type: Input, args: [{ alias: NAMES.hint }] }],
          imported: [{ type: Input, args: [IMPORTED_INPUT_ALIAS] }],
          done: [{ type: Output, args: [DONE_ALIAS] }],
          closed: [{ type: Output, args: [NAMES.closed] }],
          importedChange: [{ type: Output, args: [IMPORTED_OUTPUT_ALIAS] }],
        },
      );
  }
}

```