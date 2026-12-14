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
    '' + this.title /*16,21*/ /*16,21*/;
    '' + (this.count /*40,45*/ /*40,45*/ + 1 /*48,49*/) /*40,49*/;
    this.count; /*113,118*/ /*113,118*/
  }
  if (true /*hostBindingsBlockGuard*/) {
    'Grüße 😊 ' /*348,359*/ + this.title /*362,367*/ /*362,367*/; /*348,367*/
  }
}

/*tcb2*/
function _tcb2(this: i0.BrokenComponent) {
  if (true) {
  }
}

/*ngp-tcb-template-sources:{"tcb1":{"className":"AppComponent","templateFile":"/app.component.html","templateUrlExpression":{"start":292,"end":314}},"tcb2":{"className":"BrokenComponent","templateFile":"/broken.component.html","templateUrlExpression":{"start":509,"end":534}}}*/

/* Diagnostics:
 - (57, 74) 'unknown-element' is not a known element:
1. If 'unknown-element' is an Angular component, then verify that it is included in the '@Component.imports' of this component.
2. If 'unknown-element' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.
 - (98, 119) Can't bind to 'unknownProp' since it isn't a known property of 'div'.
*/

```

# /out/app.component.ts
```ts
// Ünïcödé in the component file: é 😊 日本語. Its offsets differ from the templates', so the
// host binding's spans and the template's spans each need their own file's offsets.
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class AppComponent {
  title = 'çà';
  count = 0;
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
      hostVars: 1,
      hostBindings: function AppComponent_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵattribute('aria-label', 'Gr\u00FC\u00DFe \uD83D\uDE0A ' + ctx.title);
        }
      },
      decls: 6,
      vars: 3,
      consts: [[3, 'unknownProp']],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'h1');
          i0.ɵɵtext(1);
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(2, 'p');
          i0.ɵɵtext(3);
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElement(4, 'unknown-element')(5, 'div', 0);
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1('Gr\u00FC\u00DFe \uD83D\uDE0A ', ctx.title);
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate1('\u65E5\u672C\u8A9E ', ctx.count + 1);
          i0.ɵɵadvance(2);
          i0.ɵɵdomProperty('unknownProp', ctx.count);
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
                standalone: true,
                host: { '[attr.aria-label]': "'Grüße 😊 ' + title" },
                template:
                  '<h1>Gr\u00FC\u00DFe \uD83D\uDE0A {{ title }}</h1>\n<p>\u65E5\u672C\u8A9E {{ count + 1 }}</p>\n<unknown-element></unknown-element>\n<div [unknownProp]="count"></div>',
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
      lineNumber: 11,
    });
})();

export class BrokenComponent {}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/app.component.html",
      "category": "error",
      "code": 8001,
      "messageText": "'unknown-element' is not a known element:\n1. If 'unknown-element' is an Angular component, then verify that it is included in the '@Component.imports' of this component.\n2. If 'unknown-element' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message. Find more at https://next.angular.dev/errors/NG8001",
      "span": {
        "start": 57,
        "end": 74
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 292,
            "end": 314
          },
          "messageText": "Error occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/app.component.html",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'unknownProp' since it isn't a known property of 'div'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 98,
        "end": 119
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 292,
            "end": 314
          },
          "messageText": "Error occurs in the template of component AppComponent."
        }
      ]
    },
    {
      "filePath": "/broken.component.html",
      "category": "error",
      "code": 5002,
      "messageText": "Unexpected closing tag \"span\". It may happen when the tag has already been closed by another tag. For more info see https://www.w3.org/TR/html5/syntax.html#closing-elements-that-have-implied-end-tags",
      "span": {
        "start": 31,
        "end": 38
      },
      "relatedInformation": [
        {
          "filePath": "/app.component.ts",
          "span": {
            "start": 509,
            "end": 534
          },
          "messageText": "Error occurs in the template of component BrokenComponent."
        }
      ]
    }
  ]
}

```