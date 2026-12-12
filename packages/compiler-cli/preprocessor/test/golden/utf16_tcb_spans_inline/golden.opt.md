# /out/app.component.ngtypecheck.ts
```ts
/**
 * TCB for /app.component.ts
 * @generated
 */

import * as i0 from './app.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.BadgeDirective) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    'Grüße 😊 ' /*225,236*/ + this.label /*239,244*/ /*239,244*/; /*225,244*/
  }
}

/*tcb2*/
function _tcb2(this: i0.AppComponent) {
  if (true) {
    '' + this.title /*481,486*/ /*481,486*/;
    var _t1 /*T:DIR:0*/ /*494,525*/ = null! as i0.BadgeDirective; /*T:VAE*/
    _t1.label /*510,515*/ = this.title /*518,523*/ /*518,523*/; /*509,524*/
    '' + (this.count /*532,537*/ /*532,537*/ + 1 /*540,541*/) /*532,541*/;
    this.count; /*608,613*/ /*608,613*/
  }
  if (true /*hostBindingsBlockGuard*/) {
    'Schließen ✓ ' /*426,440*/ + this.title /*443,448*/ /*443,448*/; /*426,448*/
  }
}

/*tcb3*/
function _tcb3(this: i0.BadStylesComponent) {
  if (true) {
    '' + this.name /*839,843*/ /*839,843*/;
  }
}

/* Diagnostics:
 - (552, 569) 'unknown-element' is not a known element:
1. If 'unknown-element' is an Angular component, then verify that it is included in the '@Component.imports' of this component.
2. If 'unknown-element' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.
 - (593, 614) Can't bind to 'unknownProp' since it isn't a known property of 'div'.
*/

```

# /out/app.component.ts
```ts
// Ünïcödé before the classes shifts every UTF-16 offset behind it: é 😊 日本語
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class BadgeDirective {
  label = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<BadgeDirective, never> = function BadgeDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || BadgeDirective)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    BadgeDirective,
    '[appBadge]',
    never,
    { 'label': { 'alias': 'label'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: BadgeDirective,
      selectors: [['', 'appBadge', '']],
      hostVars: 1,
      hostBindings: function BadgeDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵattribute('title', 'Gr\u00FC\u00DFe \uD83D\uDE0A ' + ctx.label);
        }
      },
      inputs: { label: 'label' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        BadgeDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[appBadge]',
                standalone: true,
                host: { '[attr.title]': "'Grüße 😊 ' + label" },
              },
            ],
          },
        ],
        null,
        { label: [{ type: Input }] },
      );
  }
}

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
          i0.ɵɵattribute('aria-label', 'Schlie\u00DFen \u2713 ' + ctx.title);
        }
      },
      decls: 6,
      vars: 4,
      consts: [
        ['appBadge', '', 3, 'label'],
        [3, 'unknownProp'],
      ],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'p');
          i0.ɵɵtext(1);
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'span', 0);
          i0.ɵɵtext(3);
          i0.ɵɵelementEnd();
          i0.ɵɵelement(4, 'unknown-element')(5, 'div', 1);
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1('Gr\u00FC\u00DFe \uD83D\uDE0A ', ctx.title);
          i0.ɵɵadvance();
          i0.ɵɵproperty('label', ctx.title);
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1('\u65E5\u672C\u8A9E ', ctx.count + 1);
          i0.ɵɵadvance(2);
          i0.ɵɵproperty('unknownProp', ctx.count);
        }
      },
      dependencies: [BadgeDirective],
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
                imports: [BadgeDirective],
                host: { '[attr.aria-label]': "'Schließen ✓ ' + title" },
                template: `<p>Grüße 😊 {{ title }}</p>
<span appBadge [label]="title">日本語 {{ count + 1 }}</span>
<unknown-element></unknown-element>
<div [unknownProp]="count"></div>`,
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
      lineNumber: 23,
    });
})();

// The analyzer's diagnostics are offsets after non-ASCII text too.
export class BadStylesComponent {
  name = 'ö';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<BadStylesComponent, never> =
    function BadStylesComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || BadStylesComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    BadStylesComponent,
    'app-bad-styles',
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
      type: BadStylesComponent,
      selectors: [['app-bad-styles']],
      decls: 2,
      vars: 1,
      template: function BadStylesComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'b');
          i0.ɵɵtext(1);
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1('\u00C4 ', ctx.name);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        BadStylesComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-bad-styles',
                standalone: true,
                template: `<b>Ä {{ name }}</b>`,
                styles: [42 as any],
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
    i0.ɵsetClassDebugInfo(BadStylesComponent, {
      className: 'BadStylesComponent',
      filePath: 'app.component.ts',
      lineNumber: 35,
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
      "code": 8001,
      "messageText": "'unknown-element' is not a known element:\n1. If 'unknown-element' is an Angular component, then verify that it is included in the '@Component.imports' of this component.\n2. If 'unknown-element' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message. Find more at https://next.angular.dev/errors/NG8001",
      "span": {
        "start": 552,
        "end": 569
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'unknownProp' since it isn't a known property of 'div'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 593,
        "end": 614
      }
    },
    {
      "filePath": "/app.component.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Failed to resolve styles at position 0 to a string",
      "span": {
        "start": 863,
        "end": 874
      }
    }
  ]
}

```