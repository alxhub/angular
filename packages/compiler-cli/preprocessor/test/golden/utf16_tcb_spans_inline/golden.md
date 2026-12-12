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
      dependencies: i0.ɵɵgetComponentDepsFactory(AppComponent, [BadgeDirective]),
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
          i0.ɵɵelementStart(0, 'b');
          i0.ɵɵtext(1);
          i0.ɵɵelementEnd();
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