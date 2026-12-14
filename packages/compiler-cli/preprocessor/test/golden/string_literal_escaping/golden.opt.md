# /out/test.component.ngtypecheck.ts
```ts
/**
 * TCB for /test.component.ts
 * @generated
 */

import * as i0 from './test.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.InlineStylesComponent) {
  if (true) {
  }
}

/*tcb2*/
function _tcb2(this: i0.ExternalTemplateComponent) {
  if (true) {
  }
}

/*tcb3*/
function _tcb3(this: i0.SignalQueriesComponent) {
  if (true) {
  }
}

/*ngp-tcb-template-sources:{"tcb2":{"className":"ExternalTemplateComponent","templateFile":"/test.html","templateUrlExpression":{"start":641,"end":654}}}*/

```

# /out/test.component.ts
```ts
import { Component, ViewEncapsulation, contentChild, viewChild } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = ["it's"];
const _c1 = ['say "hi"'];
const _c2 = ['plain'];
const _c3 = ['*'];

// Style text with line breaks, quotes and backslashes is printed as one string literal per
// style, both in the definition's `styles` and in the `ɵsetClassMetadata` decorator arguments.
export class InlineStylesComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<InlineStylesComponent, never> =
    function InlineStylesComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || InlineStylesComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    InlineStylesComponent,
    'inline-styles',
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
      type: InlineStylesComponent,
      selectors: [['inline-styles']],
      decls: 2,
      vars: 0,
      template: function InlineStylesComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'p');
          i0.ɵɵtext(1, 'inline');
          i0.ɵɵdomElementEnd();
        }
      },
      styles: [
        "\n    .quote::before {\n      content: \"it's\";\n    }\n    .slash::after { content: '\\2014'; }\n    ",
        '.tab {\tcolor: red; }',
      ],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        InlineStylesComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'inline-styles',
                template: '<p>inline</p>',
                encapsulation: ViewEncapsulation.None,
                styles: [
                  "\n    .quote::before {\n      content: \"it's\";\n    }\n    .slash::after { content: '\\2014'; }\n    ",
                  '.tab {\tcolor: red; }',
                ],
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
    i0.ɵsetClassDebugInfo(InlineStylesComponent, {
      className: 'InlineStylesComponent',
      filePath: 'test.component.ts',
      lineNumber: 19,
    });
})();

export class ExternalTemplateComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ExternalTemplateComponent, never> =
    function ExternalTemplateComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ExternalTemplateComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ExternalTemplateComponent,
    'external-template',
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
      type: ExternalTemplateComponent,
      selectors: [['external-template']],
      decls: 2,
      vars: 0,
      template: function ExternalTemplateComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'p');
          i0.ɵɵtext(1, 'external');
          i0.ɵɵdomElementEnd();
        }
      },
      styles: ['\n    :host {\n      font-family: \'Open Sans\', "Helvetica";\n    }\n  '],
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ExternalTemplateComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'external-template',
                encapsulation: ViewEncapsulation.None,
                template: '<p>external</p>',
                styles: [
                  '\n    :host {\n      font-family: \'Open Sans\', "Helvetica";\n    }\n  ',
                ],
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
    i0.ɵsetClassDebugInfo(ExternalTemplateComponent, {
      className: 'ExternalTemplateComponent',
      filePath: 'test.component.ts',
      lineNumber: 31,
    });
})();

// A string locator is the query call's own argument, emitted as written.
export class SignalQueriesComponent {
  escaped = contentChild(
    "it's",
    ...((ngDevMode ? [{ debugName: 'escaped' }] : /* istanbul ignore next */ []) as []),
  );
  doubleQuoted = viewChild(
    'say "hi"',
    ...((ngDevMode ? [{ debugName: 'doubleQuoted' }] : /* istanbul ignore next */ []) as []),
  );
  noSubstitution = viewChild(
    `plain`,
    ...((ngDevMode ? [{ debugName: 'noSubstitution' }] : /* istanbul ignore next */ []) as []),
  );
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SignalQueriesComponent, never> =
    function SignalQueriesComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || SignalQueriesComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    SignalQueriesComponent,
    'signal-queries',
    never,
    {},
    {},
    ['escaped'],
    ['*'],
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: SignalQueriesComponent,
      selectors: [['signal-queries']],
      contentQueries: function SignalQueriesComponent_ContentQueries(
        rf: number,
        ctx: any,
        dirIndex: number,
      ): any {
        if (rf & 1) {
          i0.ɵɵcontentQuerySignal(dirIndex, ctx.escaped, _c0, 5);
        }
        if (rf & 2) {
          i0.ɵɵqueryAdvance();
        }
      },
      viewQuery: function SignalQueriesComponent_Query(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵviewQuerySignal(ctx.doubleQuoted, _c1, 5)(ctx.noSubstitution, _c2, 5);
        }
        if (rf & 2) {
          i0.ɵɵqueryAdvance(2);
        }
      },
      ngContentSelectors: _c3,
      decls: 1,
      vars: 0,
      template: function SignalQueriesComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵprojectionDef();
          i0.ɵɵprojection(0);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SignalQueriesComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'signal-queries',
                template: '<ng-content />',
              },
            ],
          },
        ],
        null,
        {
          escaped: [{ type: i0.ContentChild, args: ["it's", { isSignal: true }] }],
          doubleQuoted: [{ type: i0.ViewChild, args: ['say "hi"', { isSignal: true }] }],
          noSubstitution: [{ type: i0.ViewChild, args: [`plain`, { isSignal: true }] }],
        },
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(SignalQueriesComponent, {
      className: 'SignalQueriesComponent',
      filePath: 'test.component.ts',
      lineNumber: 38,
    });
})();

```